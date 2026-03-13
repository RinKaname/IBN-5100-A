pub struct Bus {
    pub rom: Vec<u8>,           // 0x0000 - 0x0FFF (4KB)
    pub io_registers: Vec<u8>,  // 0x1000 - 0x1FFF (4KB)
    pub vram: Vec<u8>,          // 0x2000 - 0x27FF (2KB)
    pub fixed_ram: Vec<u8>,     // 0x2800 - 0x7FFF (22KB)
    pub swappable_ram: Vec<u8>, // 0x8000 - 0xFFFF (32KB)

    pub current_bank: u8,
    pub audio: crate::audio::AudioDevice,
}

// Memory-Mapped I/O Register Addresses
// We align these to 16-bit boundaries so that 16-bit LD instructions don't cross-read
pub const IO_BANK_CONTROL: u16    = 0x1000;
pub const IO_KBD_STATUS: u16      = 0x1002; // 0 = No Key, 1 = Key Pressed (Uses 1002 and 1003)
pub const IO_KBD_DATA: u16        = 0x1004; // ASCII character code (Uses 1004 and 1005)
pub const IO_DISPLAY_CMD: u16     = 0x1006; // E.g., 0x01 = Clear Screen, 0x02 = Refresh
pub const IO_TIMER_CONTROL: u16   = 0x1008; // 0 = Timer Off, 1 = Timer On
pub const IO_TIMER_DIVIDER: u16   = 0x100A; // How many CPU cycles = 1 Timer Tick
pub const IO_SPEAKER: u16         = 0x100C; // Write 1 to beep

impl Bus {
    pub fn new() -> Self {
        Self {
            rom: vec![0; 4096],
            io_registers: vec![0; 4096],
            vram: vec![0; 2048],
            fixed_ram: vec![0; 22528], // 22KB
            swappable_ram: vec![0; 32768], // 32KB
            current_bank: 0,
            audio: crate::audio::AudioDevice::new(),
        }
    }

    pub fn read_byte(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.rom[addr as usize],
            0x1000..=0x1FFF => {
                let val = self.io_registers[(addr - 0x1000) as usize];
                // Reading the keyboard data clears the status flag automatically
                // We check IO_KBD_DATA + 1 because Big-Endian 16-bit LD reads High Byte (1004) then Low Byte (1005).
                // We only want to clear the flag after the Low Byte (the actual char) is read.
                if addr == IO_KBD_DATA + 1 {
                    self.io_registers[(IO_KBD_STATUS - 0x1000 + 1) as usize] = 0; // Clear "Key Pressed"
                }
                val
            }
            0x2000..=0x27FF => self.vram[(addr - 0x2000) as usize],
            0x2800..=0x7FFF => self.fixed_ram[(addr - 0x2800) as usize],
            0x8000..=0xFFFF => self.swappable_ram[(addr - 0x8000) as usize],
        }
    }

    pub fn write_byte(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => {
                // ROM is read-only, do nothing or panic in strict mode
            }
            0x1000..=0x1FFF => {
                // Prevent CPU from overwriting read-only keyboard registers
                if addr >= IO_KBD_STATUS && addr <= IO_KBD_DATA + 1 {
                    return;
                }

                self.io_registers[(addr - 0x1000) as usize] = val;

                // Address 0x1000 is the bank switch register
                if addr == IO_BANK_CONTROL {
                    self.current_bank = val;
                }

                // Address 0x1006 is the Display Command Register
                if addr == IO_DISPLAY_CMD {
                    match val {
                        0x01 => self.clear_vram(), // Command: Clear Screen
                        _ => {}
                    }
                }

                // Address 0x100C is the Speaker
                // The CPU does a 16-bit store (Big-Endian). If OS does `LDI R0, 1` then `ST 0x100C, R0`,
                // it writes 0x00 to 0x100C and 0x01 to 0x100D.
                // We listen on the low byte (IO_SPEAKER + 1) to trigger the beep.
                if addr == IO_SPEAKER + 1 && val == 0x01 {
                    self.audio.beep();
                    self.io_registers[(addr - 0x1000) as usize] = 0; // Auto-clear after beep
                }
            }
            0x2000..=0x27FF => {
                self.vram[(addr - 0x2000) as usize] = val;
            }
            0x2800..=0x7FFF => {
                self.fixed_ram[(addr - 0x2800) as usize] = val;
            }
            0x8000..=0xFFFF => {
                self.swappable_ram[(addr - 0x8000) as usize] = val;
            }
        }
    }

    /// Helper to clear the Video RAM
    pub fn clear_vram(&mut self) {
        for byte in self.vram.iter_mut() {
            *byte = 0;
        }
    }

    /// External Interface: Push a keycode into the keyboard controller
    /// Simulates hardware setting the Data and Status registers
    pub fn poll_keyboard(&mut self, keycode: u8) {
        // println!("DEBUG: Hardware received keycode: {} ({})", keycode, keycode as char);
        // Write to Low Byte of the 16-bit register
        self.io_registers[(IO_KBD_DATA - 0x1000 + 1) as usize] = keycode;
        self.io_registers[(IO_KBD_STATUS - 0x1000 + 1) as usize] = 1; // Key is ready
    }
}
