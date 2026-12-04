use std::sync::Mutex;

use hardware::alu::StatusFlags;
use hardware::audio::decode_buzzer_tone;
use hardware::bus::{Bus, NUM_ROM_BANKS};
use hardware::font::FONT_8X8;
use hardware::motherboard::Motherboard;

const COLS: usize = 64;
const ROWS: usize = 16;
const CHAR_W: usize = 8;
const CHAR_H: usize = 8;
const WIDTH: usize = COLS * CHAR_W;   // 512
const HEIGHT: usize = ROWS * CHAR_H;  // 128
const FB_BYTES: usize = WIDTH * HEIGHT * 4;
const CYCLES_PER_FRAME: u64 = 16_600; // ~1 MHz @ 60 FPS

const RGBA_ON: [u8; 4] = [0x33, 0xFF, 0x33, 0xFF];
const RGBA_OFF: [u8; 4] = [0x05, 0x11, 0x05, 0xFF];

// Embedded ROM & Tape images (total ~15 KB)
const BIOS_ROM: &[u8] = include_bytes!("../../hardware/bios.bin");
const ABASIC_ROM: &[u8] = include_bytes!("../../hardware/abasic.bin");
const FOUNDER_ROM: &[u8] = include_bytes!("../../hardware/games/founder.bin");
const SNAKE_ROM: &[u8] = include_bytes!("../../hardware/games/snake.bin");
const MONITOR_ROM: &[u8] = include_bytes!("../../hardware/monitor.bin");
const HAMURABI_TAPE: &[u8] = include_bytes!("../../hardware/games/hamurabi.tape");

struct WebMachine {
    mb: Motherboard,
    paused: bool,
    show_registers: bool,
    frame_count: u64,
    upload_buf: Vec<u8>,
    last_buzzer: u32,
}

impl WebMachine {
    fn new(preset: u32) -> Self {
        let mut mb = Motherboard::new();
        let _ = mb.bus.load_executive_rom(BIOS_ROM);
        let _ = mb.bus.load_rom_bank(0, ABASIC_ROM);

        match preset {
            // 0: A-BASIC V1.0 + Hamurabi on virtual DC300 tape
            0 => {
                mb.bus.load_tape_file(HAMURABI_TAPE.to_vec());
            }
            // 1: Bank 1 Cartridge — Amadeus Founder (Startup Tycoon)
            1 => {
                let _ = mb.bus.load_rom_bank(1, FOUNDER_ROM);
                mb.bus.load_tape_file(HAMURABI_TAPE.to_vec());
            }
            // 2: Bank 1 Cartridge — 60 FPS Native Assembly Snake
            2 => {
                let _ = mb.bus.load_rom_bank(1, SNAKE_ROM);
                mb.bus.load_tape_file(HAMURABI_TAPE.to_vec());
            }
            // 3: Bank 1 ROM — 1975 Machine-Code Hex Monitor
            3 => {
                let _ = mb.bus.load_rom_bank(1, MONITOR_ROM);
                mb.bus.load_tape_file(HAMURABI_TAPE.to_vec());
            }
            // 4+: Clean A-BASIC with blank tape
            _ => {}
        }

        Self {
            mb,
            paused: false,
            show_registers: false,
            frame_count: 0,
            upload_buf: Vec::new(),
            last_buzzer: 0,
        }
    }

    fn render_framebuffer(&mut self, fb: &mut [u8; FB_BYTES]) {
        self.frame_count = self.frame_count.wrapping_add(1);
        if self.show_registers {
            self.draw_register_monitor(fb);
        } else {
            self.draw_vram_with_cursor(fb);
        }
    }

    fn draw_vram_with_cursor(&self, fb: &mut [u8; FB_BYTES]) {
        let bus = &self.mb.bus;
        let cursor_addr = ((bus.peek_byte(0x2800) as u16) << 8) | (bus.peek_byte(0x2801) as u16);
        let cursor_visible = (self.frame_count / 24) % 2 == 0;
        let cursor_cell = if cursor_visible && (0x2000..0x2400).contains(&cursor_addr) {
            Some((cursor_addr - 0x2000) as usize)
        } else {
            None
        };

        for row in 0..ROWS {
            for col in 0..COLS {
                let idx = row * COLS + col;
                let ch = bus.vram[idx];
                draw_char(fb, col * CHAR_W, row * CHAR_H, ch, cursor_cell == Some(idx));
            }
        }
    }

    fn draw_register_monitor(&self, fb: &mut [u8; FB_BYTES]) {
        let cpu = &self.mb.cpu;
        let bus = &self.mb.bus;

        let status_tag = if cpu.is_halted {
            "HALTED"
        } else if self.paused {
            "PAUSED"
        } else {
            "RUN   "
        };

        let z = if cpu.flags.contains(StatusFlags::ZERO) { 'Z' } else { '-' };
        let c = if cpu.flags.contains(StatusFlags::CARRY) { 'C' } else { '-' };
        let s = if cpu.flags.contains(StatusFlags::SIGN) { 'S' } else { '-' };
        let o = if cpu.flags.contains(StatusFlags::OVERFLOW) { 'O' } else { '-' };
        let ie = if cpu.interrupts_enabled { "ON " } else { "OFF" };
        let bank_kind = if (bus.current_bank as usize) < NUM_ROM_BANKS {
            "ROM"
        } else {
            "RAM"
        };

        let next_op = ((bus.peek_byte(cpu.pc) as u16) << 8)
            | (bus.peek_byte(cpu.pc.wrapping_add(1)) as u16);
        let tick = ((bus.peek_byte(0x2820) as u16) << 8) | (bus.peek_byte(0x2821) as u16);

        let lines: [String; ROWS] = [
            format!(
                " IBN-5100-A DISPLAY REGISTERS          [{}]  F12:CRT ",
                status_tag
            ),
            format!(
                "PC:{:04X} SP:{:04X} FL:{}{}{}{} BANK:{:02X}({}) IE:{} CYC:{:<10}",
                cpu.pc, cpu.sp, z, c, s, o, bus.current_bank, bank_kind, ie, cpu.cycles
            ),
            format!(
                "NEXT OP:{:04X}   TICK:{:04X}   TAPE:{:<6}B  MOTOR:{}",
                next_op,
                tick,
                bus.tape_file_data.len(),
                if bus.tape_motor_on { "ON " } else { "OFF" }
            ),
            "-".repeat(COLS),
            format!(
                "R0 :{:04X}   R1 :{:04X}   R2 :{:04X}   R3 :{:04X}",
                cpu.registers[0], cpu.registers[1], cpu.registers[2], cpu.registers[3]
            ),
            format!(
                "R4 :{:04X}   R5 :{:04X}   R6 :{:04X}   R7 :{:04X}",
                cpu.registers[4], cpu.registers[5], cpu.registers[6], cpu.registers[7]
            ),
            format!(
                "R8 :{:04X}   R9 :{:04X}   R10:{:04X}   R11:{:04X}",
                cpu.registers[8], cpu.registers[9], cpu.registers[10], cpu.registers[11]
            ),
            format!(
                "R12:{:04X}   R13:{:04X}   R14:{:04X}   R15:{:04X}",
                cpu.registers[12], cpu.registers[13], cpu.registers[14], cpu.registers[15]
            ),
            "-".repeat(COLS),
            format_hex_row("PC ", bus, cpu.pc),
            format_hex_row("SP ", bus, cpu.sp),
            format_hex_row("SYS", bus, 0x2800),
            format_hex_row("SYS", bus, 0x2810),
            format_hex_row("VAR", bus, 0x2B00),
            "-".repeat(COLS),
            " [F12] CRT VIEW    [F11] PAUSE/RUN    [F10] STEP (PAUSED)".to_string(),
        ];

        for (row, line) in lines.iter().enumerate() {
            let invert = row == 0 || row == 15;
            let bytes = line.as_bytes();
            for col in 0..COLS {
                let ch = if col < bytes.len() { bytes[col] } else { b' ' };
                draw_char(fb, col * CHAR_W, row * CHAR_H, ch, invert);
            }
        }
    }
}

fn format_hex_row(label: &str, bus: &Bus, base: u16) -> String {
    let mut s = format!("{} {:04X}:", label, base);
    for i in 0..16u16 {
        s.push_str(&format!(" {:02X}", bus.peek_byte(base.wrapping_add(i))));
    }
    s
}

fn draw_char(fb: &mut [u8; FB_BYTES], x: usize, y: usize, char_code: u8, invert: bool) {
    let font_idx = if (32..=127).contains(&char_code) {
        (char_code - 32) as usize
    } else {
        0
    };
    let glyph = FONT_8X8[font_idx];
    let fg = if invert { RGBA_OFF } else { RGBA_ON };
    let bg = if invert { RGBA_ON } else { RGBA_OFF };

    for row in 0..CHAR_H {
        let row_pixels = glyph[row];
        let py = y + row;
        for col in 0..CHAR_W {
            let is_on = (row_pixels >> (7 - col)) & 1 == 1;
            let px = x + col;
            let idx = (py * WIDTH + px) * 4;
            let color = if is_on { fg } else { bg };
            fb[idx..idx + 4].copy_from_slice(&color);
        }
    }
}

static MACHINE: Mutex<Option<WebMachine>> = Mutex::new(None);
static mut FRAMEBUFFER: [u8; FB_BYTES] = [0; FB_BYTES];

fn with_machine<R>(f: impl FnOnce(&mut WebMachine) -> R) -> R {
    let mut guard = MACHINE.lock().unwrap();
    let m = guard.get_or_insert_with(|| WebMachine::new(0));
    f(m)
}

/// Initialize / load preset:
/// 0 = A-BASIC + Hamurabi tape, 1 = Founder, 2 = Snake, 3 = Hex Monitor, 4 = Blank A-BASIC.
#[unsafe(no_mangle)]
pub extern "C" fn init(preset: u32) {
    let mut guard = MACHINE.lock().unwrap();
    let mut m = WebMachine::new(preset);
    unsafe {
        m.render_framebuffer(&mut *std::ptr::addr_of_mut!(FRAMEBUFFER));
    }
    *guard = Some(m);
}

#[unsafe(no_mangle)]
pub extern "C" fn soft_reset() {
    with_machine(|m| {
        m.mb.soft_reset();
        m.paused = false;
        m.last_buzzer = 0;
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn push_key(ascii: u8) {
    with_machine(|m| {
        if !m.show_registers && !m.paused {
            m.mb.bus.poll_keyboard(ascii);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn set_paused(v: u8) {
    with_machine(|m| m.paused = v != 0);
}

#[unsafe(no_mangle)]
pub extern "C" fn set_show_registers(v: u8) {
    with_machine(|m| m.show_registers = v != 0);
}

#[unsafe(no_mangle)]
pub extern "C" fn step_one() {
    with_machine(|m| {
        if !m.mb.cpu.is_halted {
            m.mb.step();
            if let Some(raw) = m.mb.bus.take_buzzer_trigger() {
                if let Some((hz, ms)) = decode_buzzer_tone(raw) {
                    m.last_buzzer = ((hz as u32) << 16) | (ms & 0xFFFF);
                }
            }
        }
        unsafe {
            m.render_framebuffer(&mut *std::ptr::addr_of_mut!(FRAMEBUFFER));
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn step_frame() {
    with_machine(|m| {
        if !m.paused && !m.mb.cpu.is_halted {
            let start = m.mb.cpu.cycles;
            while !m.mb.cpu.is_halted && (m.mb.cpu.cycles - start) < CYCLES_PER_FRAME {
                m.mb.step();
                if let Some(raw) = m.mb.bus.take_buzzer_trigger() {
                    if let Some((hz, ms)) = decode_buzzer_tone(raw) {
                        m.last_buzzer = ((hz as u32) << 16) | (ms & 0xFFFF);
                    }
                }
            }
        }
        unsafe {
            m.render_framebuffer(&mut *std::ptr::addr_of_mut!(FRAMEBUFFER));
        }
    });
}

/// Returns `(freq_hz << 16) | duration_ms` if a buzzer tone fired since last poll, or `0`.
#[unsafe(no_mangle)]
pub extern "C" fn take_buzzer_tone() -> u32 {
    with_machine(|m| {
        let v = m.last_buzzer;
        m.last_buzzer = 0;
        v
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn framebuffer_ptr() -> *const u8 {
    std::ptr::addr_of!(FRAMEBUFFER) as *const u8
}

#[unsafe(no_mangle)]
pub extern "C" fn tape_ptr() -> *const u8 {
    with_machine(|m| m.mb.bus.tape_file_data.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn tape_len() -> usize {
    with_machine(|m| m.mb.bus.tape_file_data.len())
}

#[unsafe(no_mangle)]
pub extern "C" fn tape_upload_alloc(len: usize) -> *mut u8 {
    with_machine(|m| {
        m.upload_buf.clear();
        m.upload_buf.resize(len, 0);
        m.upload_buf.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn tape_upload_commit() {
    with_machine(|m| {
        let data = std::mem::take(&mut m.upload_buf);
        m.mb.bus.load_tape_file(data);
    });
}

/// Bitmask for front-panel LEDs:
/// bit 0: halted, bit 1: paused, bit 2: show_registers, bit 3: tape_motor,
/// bits 8..11: current_bank
#[unsafe(no_mangle)]
pub extern "C" fn get_status_bits() -> u32 {
    with_machine(|m| {
        let mut bits = 0u32;
        if m.mb.cpu.is_halted { bits |= 1 << 0; }
        if m.paused { bits |= 1 << 1; }
        if m.show_registers { bits |= 1 << 2; }
        if m.mb.bus.tape_motor_on { bits |= 1 << 3; }
        bits |= ((m.mb.bus.current_bank as u32) & 0x0F) << 8;
        bits
    })
}
