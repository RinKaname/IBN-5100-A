use crate::alu::StatusFlags;
use crate::bus::{Bus, NUM_ROM_BANKS};
use crate::font::FONT_8X8;
use crate::motherboard::Motherboard;
use minifb::{Window, WindowOptions};

const COLS: usize = 64;
const ROWS: usize = 16;
const CHAR_WIDTH: usize = 8;
const CHAR_HEIGHT: usize = 8;

pub const WIDTH: usize = COLS * CHAR_WIDTH;   // 512
pub const HEIGHT: usize = ROWS * CHAR_HEIGHT; // 128

// Neon Green CRT Phosphor Palette
const COLOR_ON: u32 = 0x00_33_FF_33;
const COLOR_OFF: u32 = 0x00_05_11_05;

pub struct Display {
    pub window: Window,
    pub buffer: Vec<u32>,
    pub show_registers: bool,
    frame_count: u64,
}

impl Display {
    pub fn new() -> Self {
        let mut window = Window::new(
            "IBN-5100-A (Amadeus) Fantasy PC  [F12: REGISTERS]",
            WIDTH,
            HEIGHT,
            WindowOptions {
                scale: minifb::Scale::X2,
                ..WindowOptions::default()
            },
        )
        .unwrap_or_else(|e| panic!("{}", e));

        window.set_target_fps(60);

        Self {
            window,
            buffer: vec![COLOR_OFF; WIDTH * HEIGHT],
            show_registers: false,
            frame_count: 0,
        }
    }

    /// Render either the live 64x16 CRT (with blinking cursor) or the IBM 5100
    /// `DISPLAY REGISTERS` diagnostic screen when `self.show_registers` is active.
    pub fn render(&mut self, mb: &Motherboard, paused: bool) {
        self.frame_count = self.frame_count.wrapping_add(1);

        if self.show_registers {
            self.draw_register_monitor(mb, paused);
        } else {
            self.draw_vram_with_cursor(&mb.bus);
        }

        self.window
            .update_with_buffer(&self.buffer, WIDTH, HEIGHT)
            .unwrap();
    }

    /// Legacy helper kept for direct VRAM-only rendering.
    pub fn update_from_vram(&mut self, bus: &Bus) {
        self.frame_count = self.frame_count.wrapping_add(1);
        self.draw_vram_with_cursor(bus);
        self.window
            .update_with_buffer(&self.buffer, WIDTH, HEIGHT)
            .unwrap();
    }

    fn draw_vram_with_cursor(&mut self, bus: &Bus) {
        // Read BIOS cursor address from Fixed RAM 0x2800..0x2801 (Big-Endian)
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
                let char_code = bus.vram[idx];
                let invert = cursor_cell == Some(idx);
                self.draw_char(col * CHAR_WIDTH, row * CHAR_HEIGHT, char_code, invert);
            }
        }
    }

    /// IBM 5100-inspired `DISPLAY REGISTERS` diagnostic overlay (64x16 grid).
    fn draw_register_monitor(&mut self, mb: &Motherboard, paused: bool) {
        let cpu = &mb.cpu;
        let bus = &mb.bus;

        let status_tag = if cpu.is_halted {
            "HALTED"
        } else if paused {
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

        let op_hi = bus.peek_byte(cpu.pc) as u16;
        let op_lo = bus.peek_byte(cpu.pc.wrapping_add(1)) as u16;
        let next_op = (op_hi << 8) | op_lo;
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
            Self::format_hex_row("PC ", bus, cpu.pc),
            Self::format_hex_row("SP ", bus, cpu.sp),
            Self::format_hex_row("SYS", bus, 0x2800),
            Self::format_hex_row("SYS", bus, 0x2810),
            Self::format_hex_row("VAR", bus, 0x2B00),
            "-".repeat(COLS),
            " [F12] CRT VIEW    [F11] PAUSE/RUN    [F10] STEP (PAUSED)".to_string(),
        ];

        for (row, line) in lines.iter().enumerate() {
            let invert = row == 0 || row == 15;
            let bytes = line.as_bytes();
            for col in 0..COLS {
                let ch = if col < bytes.len() { bytes[col] } else { b' ' };
                self.draw_char(col * CHAR_WIDTH, row * CHAR_HEIGHT, ch, invert);
            }
        }
    }

    fn format_hex_row(label: &str, bus: &Bus, base: u16) -> String {
        let mut s = format!("{} {:04X}:", label, base);
        for i in 0..16u16 {
            let b = bus.peek_byte(base.wrapping_add(i));
            s.push_str(&format!(" {:02X}", b));
        }
        s
    }

    fn draw_char(&mut self, x: usize, y: usize, char_code: u8, invert: bool) {
        let font_idx = if (32..=127).contains(&char_code) {
            (char_code - 32) as usize
        } else {
            0
        };

        let glyph = FONT_8X8[font_idx];
        let fg = if invert { COLOR_OFF } else { COLOR_ON };
        let bg = if invert { COLOR_ON } else { COLOR_OFF };

        for row in 0..CHAR_HEIGHT {
            let row_pixels = glyph[row];
            for col in 0..CHAR_WIDTH {
                let is_on = (row_pixels >> (7 - col)) & 1 == 1;
                let px_x = x + col;
                let px_y = y + row;
                if px_x < WIDTH && px_y < HEIGHT {
                    self.buffer[px_y * WIDTH + px_x] = if is_on { fg } else { bg };
                }
            }
        }
    }
}
