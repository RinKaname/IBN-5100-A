use minifb::{Window, WindowOptions};
use crate::bus::Bus;
use crate::font::FONT_8X8;

const COLS: usize = 64;
const ROWS: usize = 16;
const CHAR_WIDTH: usize = 8;
const CHAR_HEIGHT: usize = 8;

pub const WIDTH: usize = COLS * CHAR_WIDTH;   // 512
pub const HEIGHT: usize = ROWS * CHAR_HEIGHT; // 128

// Neon Green CRT Text
const COLOR_ON: u32 = 0x00_33_FF_33;
const COLOR_OFF: u32 = 0x00_05_11_05; // Very dark green background

pub struct Display {
    pub window: Window,
    pub buffer: Vec<u32>,
}

impl Display {
    pub fn new() -> Self {
        let mut window = Window::new(
            "IBN-5100-A Fantasy PC",
            WIDTH,
            HEIGHT,
            WindowOptions {
                scale: minifb::Scale::X2, // Scale up 2x so it's readable
                ..WindowOptions::default()
            },
        ).unwrap_or_else(|e| {
            panic!("{}", e);
        });

        // Limit to approx 60 FPS
        window.limit_update_rate(Some(std::time::Duration::from_micros(16600)));

        Self {
            window,
            buffer: vec![COLOR_OFF; WIDTH * HEIGHT],
        }
    }

    pub fn update_from_vram(&mut self, bus: &Bus) {
        // Read 1KB of VRAM (0x2000 to 0x23FF)
        for row in 0..ROWS {
            for col in 0..COLS {
                let vram_addr = 0x2000 + (row * COLS) + col;
                let char_code = bus.vram[vram_addr as usize - 0x2000];

                self.draw_char(col * CHAR_WIDTH, row * CHAR_HEIGHT, char_code);
            }
        }

        // We unwrap here to panic gracefully if the window is closed
        self.window.update_with_buffer(&self.buffer, WIDTH, HEIGHT).unwrap();
    }

    fn draw_char(&mut self, x: usize, y: usize, char_code: u8) {
        // Map ASCII to our font array (offset by 32, since Space is index 0)
        let font_idx = if char_code >= 32 && char_code <= 127 {
            (char_code - 32) as usize
        } else {
            0 // Default to space for unprintable/control characters
        };

        let glyph = FONT_8X8[font_idx];

        for row in 0..CHAR_HEIGHT {
            let row_pixels = glyph[row];
            for col in 0..CHAR_WIDTH {
                // Check if the bit is 1 (start from MSB)
                let is_on = (row_pixels >> (7 - col)) & 1 == 1;

                let px_x = x + col;
                let px_y = y + row;

                if px_x < WIDTH && px_y < HEIGHT {
                    self.buffer[px_y * WIDTH + px_x] = if is_on { COLOR_ON } else { COLOR_OFF };
                }
            }
        }
    }
}
