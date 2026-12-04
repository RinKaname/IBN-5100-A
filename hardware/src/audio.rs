//! Motherboard Square-Wave Buzzer Audio (zero external crate dependencies)
//!
//! Synthesizes an authentic 1975 retro square-wave PCM WAV in memory and plays it
//! asynchronously via Windows `winmm.dll` (`PlaySoundW` with `SND_MEMORY | SND_ASYNC`).

const SAMPLE_RATE: u32 = 44_100;

/// Map the 16-bit value written to `IO_BUZZER_CTRL` (`0x100C`) to `(freq_hz, duration_ms)`.
/// - `1`: classic 800 Hz IBM 5100 error / alert beep (130 ms)
/// - `>= 2`: exact tone frequency in Hz clamped to `80..=4000` Hz (180 ms)
pub fn decode_buzzer_tone(reg_val: u16) -> Option<(u16, u32)> {
    match reg_val {
        0 => None,
        1 => Some((800, 130)),
        hz => Some((hz.clamp(80, 4000), 180)),
    }
}

/// Generate a complete 16-bit mono PCM WAV buffer containing a square wave with
/// short fade-in/fade-out ramps to prevent speaker clicks.
pub fn build_square_wave_wav(freq_hz: u16, duration_ms: u32, volume: f32) -> Vec<u8> {
    let num_samples = ((SAMPLE_RATE as u64 * duration_ms as u64) / 1000) as usize;
    let data_bytes = (num_samples * 2) as u32;
    let riff_size = 36 + data_bytes;

    let mut wav = Vec::with_capacity(44 + data_bytes as usize);

    // RIFF header
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");

    // fmt chunk (PCM, 1 channel, 44100 Hz, 16-bit)
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // Chunk size
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    wav.extend_from_slice(&1u16.to_le_bytes()); // Mono
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // Byte rate
    wav.extend_from_slice(&2u16.to_le_bytes()); // Block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample

    // data chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());

    let period = SAMPLE_RATE as f32 / freq_hz.max(1) as f32;
    let fade_in = (SAMPLE_RATE / 300) as usize; // ~3 ms
    let fade_out = (SAMPLE_RATE / 120) as usize; // ~8 ms
    let max_amp = (i16::MAX as f32) * volume.clamp(0.0, 1.0);

    for i in 0..num_samples {
        let phase = (i as f32 % period) / period;
        let square = if phase < 0.5 { 1.0 } else { -1.0 };

        let env = if i < fade_in {
            i as f32 / fade_in.max(1) as f32
        } else if i + fade_out > num_samples {
            (num_samples - i) as f32 / fade_out.max(1) as f32
        } else {
            1.0
        };

        let sample = (square * env * max_amp) as i16;
        wav.extend_from_slice(&sample.to_le_bytes());
    }

    wav
}

#[cfg(target_os = "windows")]
mod winmm {
    use std::ffi::c_void;

    pub const SND_ASYNC: u32 = 0x0001;
    pub const SND_NODEFAULT: u32 = 0x0002;
    pub const SND_MEMORY: u32 = 0x0004;

    #[link(name = "winmm")]
    unsafe extern "system" {
        pub fn PlaySoundW(psz_sound: *const u8, hmod: *const c_void, fdw_sound: u32) -> i32;
    }
}

pub struct Buzzer {
    pub muted: bool,
    active_wav: Vec<u8>,
}

impl Buzzer {
    pub fn new() -> Self {
        Self {
            muted: false,
            active_wav: Vec::new(),
        }
    }

    pub fn play_tone(&mut self, reg_val: u16) {
        if self.muted {
            return;
        }
        let Some((freq_hz, duration_ms)) = decode_buzzer_tone(reg_val) else {
            return;
        };

        self.stop();
        self.active_wav = build_square_wave_wav(freq_hz, duration_ms, 0.22);

        #[cfg(target_os = "windows")]
        unsafe {
            winmm::PlaySoundW(
                self.active_wav.as_ptr(),
                std::ptr::null(),
                winmm::SND_MEMORY | winmm::SND_ASYNC | winmm::SND_NODEFAULT,
            );
        }

        #[cfg(not(target_os = "windows"))]
        {
            print!("\x07");
        }
    }

    pub fn stop(&mut self) {
        #[cfg(target_os = "windows")]
        unsafe {
            winmm::PlaySoundW(std::ptr::null(), std::ptr::null(), 0);
        }
    }
}

impl Drop for Buzzer {
    fn drop(&mut self) {
        // Ensure Windows stops reading `self.active_wav` before it is freed.
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_and_build_square_wave_wav() {
        assert_eq!(decode_buzzer_tone(0), None);
        assert_eq!(decode_buzzer_tone(1), Some((800, 130)));
        assert_eq!(decode_buzzer_tone(440), Some((440, 180)));

        let wav = build_square_wave_wav(800, 100, 0.25);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        assert!(wav.len() > 44);
    }
}
