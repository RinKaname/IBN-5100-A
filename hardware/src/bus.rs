pub struct Bus {
    pub rom: Vec<u8>,           // 0x0000 - 0x0FFF (4KB)
    pub io_registers: Vec<u8>,  // 0x1000 - 0x1FFF (4KB)
    pub vram: Vec<u8>,          // 0x2000 - 0x27FF (2KB)
    pub fixed_ram: Vec<u8>,     // 0x2800 - 0x7FFF (22KB)
    pub swappable_ram: Vec<u8>, // 0x8000 - 0xFFFF (32KB)
    
    pub current_bank: u8,
    
    // Tape Drive State
    pub tape_motor_on: bool,
    pub tape_present: bool,
    pub tape_error: bool,
    pub tape_data_buffer: u8,
    pub tape_delay_counter: u16,
    pub tape_file_data: Vec<u8>, // Simulated tape content
    pub tape_position: usize,    // Current read/write position
}

// Memory-Mapped I/O Register Addresses
// We align these to 16-bit boundaries so that 16-bit LD instructions don't cross-read
pub const IO_BANK_CONTROL: u16    = 0x1000;
pub const IO_KBD_STATUS: u16      = 0x1002; // 0 = No Key, 1 = Key Pressed (Uses 1002 and 1003)
pub const IO_KBD_DATA: u16        = 0x1004; // ASCII character code (Uses 1004 and 1005)
pub const IO_DISPLAY_CMD: u16     = 0x1006; // E.g., 0x01 = Clear Screen, 0x02 = Refresh
pub const IO_TIMER_CONTROL: u16   = 0x1008; // 0 = Timer Off, 1 = Timer On
pub const IO_TIMER_DIVIDER: u16   = 0x100A; // How many CPU cycles = 1 Timer Tick
pub const IO_BUZZER_CTRL: u16     = 0x100C; // Buzzer Control

// Tape Drive Registers
pub const IO_TAPE_STATUS: u16     = 0x1010; // Bit 0: Motor, Bit 1: Ready, Bit 2: Error
pub const IO_TAPE_DATA: u16       = 0x1011; // Data Buffer
pub const IO_TAPE_CMD: u16        = 0x1012; // Command Register
pub const IO_TAPE_DELAY: u16      = 0x1013; // Timing/Delay Counter

// Tape Commands
pub const TAPE_CMD_MOTOR_ON: u8   = 0x01;
pub const TAPE_CMD_MOTOR_OFF: u8  = 0x02;
pub const TAPE_CMD_READ: u8       = 0x10;
pub const TAPE_CMD_WRITE: u8      = 0x20;
pub const TAPE_CMD_REWIND: u8     = 0x40;

impl Bus {
    pub fn new() -> Self {
        Self {
            rom: vec![0; 4096],
            io_registers: vec![0; 4096],
            vram: vec![0; 2048],
            fixed_ram: vec![0; 22528], // 22KB
            swappable_ram: vec![0; 32768], // 32KB
            current_bank: 0,
            
            // Tape Drive State
            tape_motor_on: false,
            tape_present: true, // Assume tape is always present for now
            tape_error: false,
            tape_data_buffer: 0,
            tape_delay_counter: 0,
            tape_file_data: Vec::new(),
            tape_position: 0,
        }
    }

    pub fn read_byte(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.rom[addr as usize],
            0x1000..=0x1FFF => {
                // Handle tape register reads
                if addr == IO_TAPE_STATUS {
                    let mut status: u8 = 0;
                    if self.tape_motor_on { status |= 0x01; }
                    if self.tape_present { status |= 0x02; }
                    if self.tape_error { status |= 0x04; }
                    return status;
                }
                if addr == IO_TAPE_DATA {
                    return self.tape_data_buffer;
                }
                if addr == IO_TAPE_DELAY {
                    return (self.tape_delay_counter & 0xFF) as u8;
                }
                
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
                // Handle tape register writes
                if addr == IO_TAPE_CMD {
                    self.handle_tape_command(val);
                    return;
                }
                if addr == IO_TAPE_DATA {
                    self.tape_data_buffer = val;
                    return;
                }
                if addr == IO_TAPE_DELAY {
                    self.tape_delay_counter = val as u16;
                    return;
                }
                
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

    /// Handle tape drive commands
    fn handle_tape_command(&mut self, cmd: u8) {
        match cmd {
            TAPE_CMD_MOTOR_ON => {
                self.tape_motor_on = true;
                self.tape_error = false;
                // Simulate motor warm-up delay
                self.tape_delay_counter = 2000; // ~2 seconds at 1ms per tick
            }
            TAPE_CMD_MOTOR_OFF => {
                self.tape_motor_on = false;
            }
            TAPE_CMD_REWIND => {
                if self.tape_motor_on {
                    self.tape_position = 0;
                    self.tape_delay_counter = 1000; // Rewind delay
                } else {
                    self.tape_error = true;
                }
            }
            TAPE_CMD_READ => {
                if self.tape_motor_on && self.tape_position < self.tape_file_data.len() {
                    self.tape_data_buffer = self.tape_file_data[self.tape_position];
                    self.tape_position += 1;
                    self.tape_delay_counter = 10; // Read delay per byte
                } else if self.tape_motor_on && self.tape_position >= self.tape_file_data.len() {
                    self.tape_error = true; // End of tape
                } else {
                    self.tape_error = true;
                }
            }
            TAPE_CMD_WRITE => {
                if self.tape_motor_on {
                    self.tape_file_data.push(self.tape_data_buffer);
                    self.tape_position += 1;
                    self.tape_delay_counter = 20; // Write delay per byte
                } else {
                    self.tape_error = true;
                }
            }
            _ => {
                self.tape_error = true;
            }
        }
    }
    
    /// Load a file into the tape buffer (simulates inserting a tape)
    pub fn load_tape_file(&mut self, data: Vec<u8>) {
        self.tape_file_data = data;
        self.tape_position = 0;
        self.tape_error = false;
    }
    
    /// Save the current tape buffer to a file (simulates ejecting and saving)
    pub fn save_tape_file(&mut self) -> Vec<u8> {
        self.tape_file_data.clone()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_rom() {
        let mut bus = Bus::new();
        bus.rom[0x0000] = 0xAA;
        bus.rom[0x0FFF] = 0xBB;
        assert_eq!(bus.read_byte(0x0000), 0xAA);
        assert_eq!(bus.read_byte(0x0FFF), 0xBB);
    }

    #[test]
    fn test_read_vram() {
        let mut bus = Bus::new();
        bus.vram[0x0000] = 0xCC; // 0x2000 mapped to 0x0000
        bus.vram[0x07FF] = 0xDD; // 0x27FF mapped to 0x07FF
        assert_eq!(bus.read_byte(0x2000), 0xCC);
        assert_eq!(bus.read_byte(0x27FF), 0xDD);
    }

    #[test]
    fn test_read_fixed_ram() {
        let mut bus = Bus::new();
        bus.fixed_ram[0x0000] = 0xEE; // 0x2800 mapped to 0x0000
        bus.fixed_ram[0x57FF] = 0xFF; // 0x7FFF mapped to 0x57FF
        assert_eq!(bus.read_byte(0x2800), 0xEE);
        assert_eq!(bus.read_byte(0x7FFF), 0xFF);
    }

    #[test]
    fn test_read_swappable_ram() {
        let mut bus = Bus::new();
        bus.swappable_ram[0x0000] = 0x11; // 0x8000 mapped to 0x0000
        bus.swappable_ram[0x7FFF] = 0x22; // 0xFFFF mapped to 0x7FFF
        assert_eq!(bus.read_byte(0x8000), 0x11);
        assert_eq!(bus.read_byte(0xFFFF), 0x22);
    }

    #[test]
    fn test_read_io_registers() {
        let mut bus = Bus::new();
        bus.io_registers[0x0000] = 0x55; // 0x1000 mapped to 0x0000
        bus.io_registers[0x0FFF] = 0x66; // 0x1FFF mapped to 0x0FFF
        assert_eq!(bus.read_byte(0x1000), 0x55);
        assert_eq!(bus.read_byte(0x1FFF), 0x66);
    }

    #[test]
    fn test_read_keyboard_data_clears_status() {
        let mut bus = Bus::new();

        // Simulate a keypress via poll_keyboard
        // It sets IO_KBD_DATA + 1 to the keycode and IO_KBD_STATUS + 1 to 1
        bus.poll_keyboard(0x41); // 'A'

        // Verify status is 1 (Key Pressed)
        assert_eq!(bus.read_byte(IO_KBD_STATUS + 1), 1);

        // Read the high byte of IO_KBD_DATA (should not clear status)
        assert_eq!(bus.read_byte(IO_KBD_DATA), 0);
        assert_eq!(bus.read_byte(IO_KBD_STATUS + 1), 1);

        // Read the low byte of IO_KBD_DATA (should clear status)
        assert_eq!(bus.read_byte(IO_KBD_DATA + 1), 0x41);

        // Verify status is cleared (0)
        assert_eq!(bus.read_byte(IO_KBD_STATUS + 1), 0);
    }
}
