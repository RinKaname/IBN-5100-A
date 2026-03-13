use std::time::Duration;

pub struct AudioDevice {
    _stream: Option<rodio::OutputStream>,
    stream_handle: Option<rodio::OutputStreamHandle>,
}

impl AudioDevice {
    pub fn new() -> Self {
        match rodio::OutputStream::try_default() {
            Ok((stream, stream_handle)) => {
                Self {
                    _stream: Some(stream),
                    stream_handle: Some(stream_handle),
                }
            }
            Err(e) => {
                println!("Failed to initialize audio stream: {}", e);
                Self { _stream: None, stream_handle: None }
            }
        }
    }

    pub fn beep(&self) {
        if let Some(stream_handle) = &self.stream_handle {
            if let Ok(sink) = rodio::Sink::try_new(stream_handle) {
                // Authentic, gritty 800 Hz, 150ms square wave buzzer.
                let freq = 800.0;
                let duration = Duration::from_millis(150);

                use rodio::source::Source;

                // Create a basic square wave by taking a sine wave and using signum
                // However, rodio's SineWave doesn't map directly to a signum transform easily.
                // We'll create a custom lightweight SquareWave source.
                let source = SquareWave::new(freq as u32)
                    .amplify(0.2) // Square waves are very loud
                    .take_duration(duration);

                sink.append(source);
                // Sink is detached here. It will play to completion and then drop itself.
                sink.detach();
            }
        }
    }
}

// Custom SquareWave source for authentic retro buzzers
pub struct SquareWave {
    freq: u32,
    num_sample: usize,
}

impl SquareWave {
    pub fn new(freq: u32) -> Self {
        Self { freq, num_sample: 0 }
    }
}

impl Iterator for SquareWave {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        self.num_sample = self.num_sample.wrapping_add(1);
        let sample_rate = 48000.0;
        let period = sample_rate / self.freq as f32;
        let phase = (self.num_sample as f32 % period) / period;

        let value = if phase < 0.5 { 1.0 } else { -1.0 };
        Some(value)
    }
}

impl rodio::source::Source for SquareWave {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { 1 }
    fn sample_rate(&self) -> u32 { 48000 }
    fn total_duration(&self) -> Option<Duration> { None }
}
