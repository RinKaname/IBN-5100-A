use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

pub const EXEC_ROM_SIZE: usize = 4_096;   // 0x0000 - 0x0FFF (4 KB Executive ROS)
pub const IO_REG_SIZE: usize = 4_096;     // 0x1000 - 0x1FFF (4 KB I/O Space)
pub const VRAM_SIZE: usize = 2_048;       // 0x2000 - 0x27FF (2 KB VRAM)
pub const FIXED_RAM_SIZE: usize = 22_528; // 0x2800 - 0x7FFF (22 KB Fixed RAM)
pub const BANK_SIZE: usize = 32_768;      // 0x8000 - 0xFFFF (32 KB Swappable Bank)

pub const NUM_ROM_BANKS: usize = 2;  // Bank 0x00 = A-BASIC ROS, Bank 0x01 = Cartridge/Monitor ROS
pub const NUM_RAM_BANKS: usize = 14; // Banks 0x02..=0x0F = 448 KB Expanded Swappable RAM
pub const TOTAL_BANKS: usize = NUM_ROM_BANKS + NUM_RAM_BANKS; // 16 banks total

const MAX_KBD_QUEUE: usize = 64;

// Memory-Mapped I/O Register Addresses (Rev 2.0: all 16-bit Big-Endian aligned on even addresses)
// For 8-bit logical registers, the value lives in the low byte (addr + 1).
pub const IO_BANK_CONTROL: u16  = 0x1000; // R/W: Active 32 KB bank ID (0x00..0x0F in 0x1001)
pub const IO_KBD_STATUS: u16    = 0x1002; // R:   0 = Queue Empty, 1 = Key Ready (in 0x1003)
pub const IO_KBD_DATA: u16      = 0x1004; // R:   ASCII char (reading 0x1005 pops queue)
pub const IO_DISPLAY_CMD: u16   = 0x1006; // W:   0x01 = Clear Screen (in 0x1007)
pub const IO_TIMER_CONTROL: u16 = 0x1008; // R/W: 0 = Timer Off, 1 = Timer On (in 0x1009)
pub const IO_TIMER_DIVIDER: u16 = 0x100A; // R/W: 16-bit Big-Endian cycles per timer tick
pub const IO_BUZZER_CTRL: u16   = 0x100C; // R/W: Buzzer control (0 = off, non-zero = tone)

// Tape Drive Registers (16-bit Big-Endian aligned)
pub const IO_TAPE_STATUS: u16   = 0x1010; // R:   Bit 0: Motor, Bit 1: Present, Bit 2: Error, Bit 3: Busy
pub const IO_TAPE_DATA: u16     = 0x1012; // R/W: 8-bit tape data buffer (in 0x1013)
pub const IO_TAPE_CMD: u16      = 0x1014; // W:   Tape command (in 0x1015)
pub const IO_TAPE_DELAY: u16    = 0x1016; // R:   16-bit remaining simulated delay cycles

// Tape Commands
pub const TAPE_CMD_MOTOR_ON: u8  = 0x01;
pub const TAPE_CMD_MOTOR_OFF: u8 = 0x02;
pub const TAPE_CMD_READ: u8      = 0x10;
pub const TAPE_CMD_WRITE: u8     = 0x20;
pub const TAPE_CMD_REWIND: u8    = 0x40;

pub struct Bus {
    pub rom: Vec<u8>,            // 0x0000 - 0x0FFF (4 KB Executive ROS)
    pub io_registers: Vec<u8>,   // 0x1000 - 0x1FFF (4 KB)
    pub vram: Vec<u8>,           // 0x2000 - 0x27FF (2 KB)
    pub fixed_ram: Vec<u8>,      // 0x2800 - 0x7FFF (22 KB)
    pub rom_banks: Vec<Vec<u8>>, // Banks 0x00..0x01 (2 x 32 KB Read-Only)
    pub ram_banks: Vec<Vec<u8>>, // Banks 0x02..0x0F (14 x 32 KB Read/Write)

    pub current_bank: u8,

    // Keyboard FIFO Queue
    kbd_queue: VecDeque<u8>,

    // Pending one-shot buzzer trigger (written to IO_BUZZER_CTRL)
    buzzer_trigger: Option<u16>,

    // Tape Drive State
    pub tape_motor_on: bool,
    pub tape_present: bool,
    pub tape_error: bool,
    pub tape_data_buffer: u8,
    pub tape_delay_counter: u16,
    pub tape_file_data: Vec<u8>,
    pub tape_position: usize,
    pub tape_path: Option<PathBuf>,
    tape_dirty: bool,
}

impl Bus {
    pub fn new() -> Self {
        Self {
            rom: vec![0; EXEC_ROM_SIZE],
            io_registers: vec![0; IO_REG_SIZE],
            vram: vec![0; VRAM_SIZE],
            fixed_ram: vec![0; FIXED_RAM_SIZE],
            rom_banks: vec![vec![0; BANK_SIZE]; NUM_ROM_BANKS],
            ram_banks: vec![vec![0; BANK_SIZE]; NUM_RAM_BANKS],
            current_bank: 0,

            kbd_queue: VecDeque::new(),
            buzzer_trigger: None,

            tape_motor_on: false,
            tape_present: true,
            tape_error: false,
            tape_data_buffer: 0,
            tape_delay_counter: 0,
            tape_file_data: Vec::new(),
            tape_position: 0,
            tape_path: None,
            tape_dirty: false,
        }
    }

    /// Attach a host `.tape` file to the simulated tape drive.
    /// Loads existing bytes if the file exists, or inserts a blank tape ready for `CSAVE`.
    /// Returns `Ok(true)` if an existing file was loaded, `Ok(false)` if starting blank.
    pub fn attach_tape_path<P: Into<PathBuf>>(&mut self, path: P) -> Result<bool, String> {
        let path = path.into();
        let existed = if path.exists() {
            let data = fs::read(&path)
                .map_err(|e| format!("Failed to read tape file '{}': {}", path.display(), e))?;
            self.tape_file_data = data;
            true
        } else {
            self.tape_file_data.clear();
            false
        };
        self.tape_position = 0;
        self.tape_error = false;
        self.tape_present = true;
        self.tape_dirty = false;
        self.tape_path = Some(path);
        Ok(existed)
    }

    /// Flush modified tape contents to the attached host `.tape` file, if any.
    pub fn flush_tape(&mut self) -> Result<bool, String> {
        if !self.tape_dirty {
            return Ok(false);
        }
        if let Some(ref path) = self.tape_path {
            fs::write(path, &self.tape_file_data)
                .map_err(|e| format!("Failed to write tape file '{}': {}", path.display(), e))?;
            self.tape_dirty = false;
            return Ok(true);
        }
        Ok(false)
    }

    /// Load Executive ROS image into `0x0000..=0x0FFF`.
    pub fn load_executive_rom(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() > self.rom.len() {
            return Err(format!(
                "Executive ROM too large: {} bytes (max {} bytes)",
                data.len(),
                self.rom.len()
            ));
        }
        self.rom.fill(0);
        self.rom[..data.len()].copy_from_slice(data);
        Ok(())
    }

    /// Load a 32 KB Language ROS / Cartridge ROM into bank `0` or `1`.
    pub fn load_rom_bank(&mut self, bank_id: usize, data: &[u8]) -> Result<(), String> {
        if bank_id >= NUM_ROM_BANKS {
            return Err(format!(
                "Invalid ROM bank {}: only banks 0..{} are ROM banks",
                bank_id, NUM_ROM_BANKS
            ));
        }
        if data.len() > BANK_SIZE {
            return Err(format!(
                "ROM bank {} image too large: {} bytes (max {} bytes)",
                bank_id,
                data.len(),
                BANK_SIZE
            ));
        }
        self.rom_banks[bank_id].fill(0);
        self.rom_banks[bank_id][..data.len()].copy_from_slice(data);
        Ok(())
    }

    pub fn timer_enabled(&self) -> bool {
        self.io_registers[(IO_TIMER_CONTROL - 0x1000 + 1) as usize] == 1
    }

    pub fn timer_divider(&self) -> u16 {
        let hi = self.io_registers[(IO_TIMER_DIVIDER - 0x1000) as usize] as u16;
        let lo = self.io_registers[(IO_TIMER_DIVIDER - 0x1000 + 1) as usize] as u16;
        (hi << 8) | lo
    }

    pub fn tick_peripherals(&mut self, delta_cycles: u64) {
        if self.tape_delay_counter > 0 {
            let dec = delta_cycles.min(u16::MAX as u64) as u16;
            self.tape_delay_counter = self.tape_delay_counter.saturating_sub(dec);
        }
    }

    /// Side-effect-free read for debuggers / IBM 5100 DISPLAY REGISTERS view.
    pub fn peek_byte(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.rom[addr as usize],
            0x1000..=0x1FFF => match addr {
                IO_BANK_CONTROL => 0,
                a if a == IO_BANK_CONTROL + 1 => self.current_bank,
                IO_KBD_STATUS => 0,
                a if a == IO_KBD_STATUS + 1 => usize::from(!self.kbd_queue.is_empty()) as u8,
                IO_KBD_DATA => 0,
                a if a == IO_KBD_DATA + 1 => self.kbd_queue.front().copied().unwrap_or(0),
                IO_TAPE_DATA => 0,
                a if a == IO_TAPE_DATA + 1 => self.tape_data_buffer,
                IO_TAPE_DELAY => (self.tape_delay_counter >> 8) as u8,
                a if a == IO_TAPE_DELAY + 1 => (self.tape_delay_counter & 0xFF) as u8,
                _ => self.io_registers[(addr - 0x1000) as usize],
            },
            0x2000..=0x27FF => self.vram[(addr - 0x2000) as usize],
            0x2800..=0x7FFF => self.fixed_ram[(addr - 0x2800) as usize],
            0x8000..=0xFFFF => {
                let offset = (addr - 0x8000) as usize;
                let bank = (self.current_bank as usize) & 0x0F;
                if bank < NUM_ROM_BANKS {
                    self.rom_banks[bank][offset]
                } else {
                    self.ram_banks[bank - NUM_ROM_BANKS][offset]
                }
            }
        }
    }

    pub fn read_byte(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.rom[addr as usize],
            0x1000..=0x1FFF => self.read_io(addr),
            0x2000..=0x27FF => self.vram[(addr - 0x2000) as usize],
            0x2800..=0x7FFF => self.fixed_ram[(addr - 0x2800) as usize],
            0x8000..=0xFFFF => {
                let offset = (addr - 0x8000) as usize;
                let bank = (self.current_bank as usize) & 0x0F;
                if bank < NUM_ROM_BANKS {
                    self.rom_banks[bank][offset]
                } else {
                    self.ram_banks[bank - NUM_ROM_BANKS][offset]
                }
            }
        }
    }

    pub fn write_byte(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => {
                // Executive ROS is read-only
            }
            0x1000..=0x1FFF => self.write_io(addr, val),
            0x2000..=0x27FF => {
                self.vram[(addr - 0x2000) as usize] = val;
            }
            0x2800..=0x7FFF => {
                self.fixed_ram[(addr - 0x2800) as usize] = val;
            }
            0x8000..=0xFFFF => {
                let offset = (addr - 0x8000) as usize;
                let bank = (self.current_bank as usize) & 0x0F;
                if bank >= NUM_ROM_BANKS {
                    self.ram_banks[bank - NUM_ROM_BANKS][offset] = val;
                }
                // Writes to ROM banks (0x00, 0x01) are silently ignored
            }
        }
    }

    fn read_io(&mut self, addr: u16) -> u8 {
        match addr {
            // Bank Control (0x1000..0x1001)
            IO_BANK_CONTROL => 0,
            a if a == IO_BANK_CONTROL + 1 => self.current_bank,

            // Keyboard Status (0x1002..0x1003)
            IO_KBD_STATUS => 0,
            a if a == IO_KBD_STATUS + 1 => {
                if self.kbd_queue.is_empty() {
                    0
                } else {
                    1
                }
            }

            // Keyboard Data (0x1004..0x1005)
            IO_KBD_DATA => 0,
            a if a == IO_KBD_DATA + 1 => self.kbd_queue.pop_front().unwrap_or(0),

            // Tape Status (0x1010..0x1011)
            IO_TAPE_STATUS => 0,
            a if a == IO_TAPE_STATUS + 1 => {
                let mut status: u8 = 0;
                if self.tape_motor_on {
                    status |= 0x01;
                }
                if self.tape_present {
                    status |= 0x02;
                }
                if self.tape_error {
                    status |= 0x04;
                }
                if self.tape_delay_counter > 0 {
                    status |= 0x08;
                }
                status
            }

            // Tape Data (0x1012..0x1013)
            IO_TAPE_DATA => 0,
            a if a == IO_TAPE_DATA + 1 => self.tape_data_buffer,

            // Tape Delay (0x1016..0x1017, 16-bit Big-Endian)
            IO_TAPE_DELAY => (self.tape_delay_counter >> 8) as u8,
            a if a == IO_TAPE_DELAY + 1 => (self.tape_delay_counter & 0xFF) as u8,

            _ => self.io_registers[(addr - 0x1000) as usize],
        }
    }

    fn write_io(&mut self, addr: u16, val: u8) {
        match addr {
            // Read-only keyboard, tape status, and tape delay registers
            IO_KBD_STATUS..=0x1005
            | IO_TAPE_STATUS..=0x1011
            | IO_TAPE_DELAY..=0x1017 => {}

            // Bank Control (0x1000..0x1001)
            IO_BANK_CONTROL => {}
            a if a == IO_BANK_CONTROL + 1 => {
                self.current_bank = val & 0x0F;
                self.io_registers[(addr - 0x1000) as usize] = self.current_bank;
            }

            // Display Command (0x1006..0x1007)
            IO_DISPLAY_CMD => {}
            a if a == IO_DISPLAY_CMD + 1 => {
                self.io_registers[(addr - 0x1000) as usize] = val;
                if val == 0x01 {
                    self.clear_vram();
                }
            }

            // Tape Data (0x1012..0x1013)
            IO_TAPE_DATA => {}
            a if a == IO_TAPE_DATA + 1 => {
                self.tape_data_buffer = val;
            }

            // Tape Command (0x1014..0x1015)
            IO_TAPE_CMD => {}
            a if a == IO_TAPE_CMD + 1 => {
                self.handle_tape_command(val);
            }

            // Buzzer Control (0x100C..0x100D): writing low byte triggers tone if non-zero
            a if a == IO_BUZZER_CTRL + 1 => {
                self.io_registers[(addr - 0x1000) as usize] = val;
                let hi = self.io_registers[(IO_BUZZER_CTRL - 0x1000) as usize] as u16;
                let word = (hi << 8) | (val as u16);
                if word != 0 {
                    self.buzzer_trigger = Some(word);
                }
            }

            _ => {
                self.io_registers[(addr - 0x1000) as usize] = val;
            }
        }
    }

    fn handle_tape_command(&mut self, cmd: u8) {
        match cmd {
            TAPE_CMD_MOTOR_ON => {
                self.tape_motor_on = true;
                self.tape_error = false;
                self.tape_delay_counter = 2000;
            }
            TAPE_CMD_MOTOR_OFF => {
                self.tape_motor_on = false;
                self.tape_delay_counter = 0;
                if let Err(err) = self.flush_tape() {
                    eprintln!("{}", err);
                    self.tape_error = true;
                }
            }
            TAPE_CMD_REWIND => {
                if self.tape_motor_on {
                    self.tape_position = 0;
                    self.tape_error = false;
                    self.tape_delay_counter = 1000;
                } else {
                    self.tape_error = true;
                }
            }
            TAPE_CMD_READ => {
                if self.tape_motor_on && self.tape_position < self.tape_file_data.len() {
                    self.tape_data_buffer = self.tape_file_data[self.tape_position];
                    self.tape_position += 1;
                    self.tape_error = false;
                    self.tape_delay_counter = 10;
                } else {
                    self.tape_error = true;
                }
            }
            TAPE_CMD_WRITE => {
                if self.tape_motor_on {
                    // Starting a fresh write at position 0 replaces previous tape contents cleanly
                    if self.tape_position == 0 {
                        self.tape_file_data.clear();
                    }
                    if self.tape_position < self.tape_file_data.len() {
                        self.tape_file_data[self.tape_position] = self.tape_data_buffer;
                    } else {
                        self.tape_file_data.push(self.tape_data_buffer);
                    }
                    self.tape_position += 1;
                    self.tape_dirty = true;
                    self.tape_error = false;
                    self.tape_delay_counter = 20;
                } else {
                    self.tape_error = true;
                }
            }
            _ => {
                self.tape_error = true;
            }
        }
    }

    /// Load a file into the tape buffer (simulates inserting a tape).
    pub fn load_tape_file(&mut self, data: Vec<u8>) {
        self.tape_file_data = data;
        self.tape_position = 0;
        self.tape_error = false;
    }

    /// Save the current tape buffer (simulates ejecting/saving a tape).
    pub fn save_tape_file(&self) -> Vec<u8> {
        self.tape_file_data.clone()
    }

    /// Clear Video RAM.
    pub fn clear_vram(&mut self) {
        self.vram.fill(0);
    }

    /// Consume any pending buzzer tone triggered by a write to `IO_BUZZER_CTRL`.
    pub fn take_buzzer_trigger(&mut self) -> Option<u16> {
        self.buzzer_trigger.take()
    }

    /// Push an ASCII keycode into the hardware keyboard FIFO queue.
    pub fn poll_keyboard(&mut self, keycode: u8) {
        if self.kbd_queue.len() < MAX_KBD_QUEUE {
            self.kbd_queue.push_back(keycode);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_rom_and_fixed_ram() {
        let mut bus = Bus::new();
        bus.rom[0x0000] = 0xAA;
        bus.rom[0x0FFF] = 0xBB;
        assert_eq!(bus.read_byte(0x0000), 0xAA);
        assert_eq!(bus.read_byte(0x0FFF), 0xBB);

        // Writes to Executive ROM are ignored
        bus.write_byte(0x0000, 0x99);
        assert_eq!(bus.read_byte(0x0000), 0xAA);

        bus.write_byte(0x2800, 0xEE);
        bus.write_byte(0x7FFF, 0xFF);
        assert_eq!(bus.read_byte(0x2800), 0xEE);
        assert_eq!(bus.read_byte(0x7FFF), 0xFF);
    }

    #[test]
    fn test_rom_and_ram_bank_switching() {
        let mut bus = Bus::new();
        bus.load_rom_bank(0, &[0x11, 0x22]).unwrap();
        bus.load_rom_bank(1, &[0x33, 0x44]).unwrap();

        // Default bank is 0 (A-BASIC ROM, read-only)
        assert_eq!(bus.read_byte(0x8000), 0x11);
        bus.write_byte(0x8000, 0xFF);
        assert_eq!(bus.read_byte(0x8000), 0x11);

        // Switch to ROM Bank 1 via 16-bit write to IO_BANK_CONTROL
        bus.write_byte(IO_BANK_CONTROL, 0x00);
        bus.write_byte(IO_BANK_CONTROL + 1, 0x01);
        assert_eq!(bus.read_byte(0x8000), 0x33);

        // Switch to RAM Bank 2 (writable) and RAM Bank 3 (independent)
        bus.write_byte(IO_BANK_CONTROL + 1, 0x02);
        bus.write_byte(0x8000, 0xAB);
        assert_eq!(bus.read_byte(0x8000), 0xAB);

        bus.write_byte(IO_BANK_CONTROL + 1, 0x03);
        assert_eq!(bus.read_byte(0x8000), 0x00);
        bus.write_byte(0x8000, 0xCD);

        bus.write_byte(IO_BANK_CONTROL + 1, 0x02);
        assert_eq!(bus.read_byte(0x8000), 0xAB);
    }

    #[test]
    fn test_keyboard_fifo_queue() {
        let mut bus = Bus::new();
        assert_eq!(bus.read_byte(IO_KBD_STATUS + 1), 0);

        bus.poll_keyboard(b'A');
        bus.poll_keyboard(b'B');

        assert_eq!(bus.read_byte(IO_KBD_STATUS + 1), 1);
        // Reading high byte does not pop
        assert_eq!(bus.read_byte(IO_KBD_DATA), 0);
        assert_eq!(bus.read_byte(IO_KBD_DATA + 1), b'A');
        // Still one key left
        assert_eq!(bus.read_byte(IO_KBD_STATUS + 1), 1);
        assert_eq!(bus.read_byte(IO_KBD_DATA + 1), b'B');
        // Now empty
        assert_eq!(bus.read_byte(IO_KBD_STATUS + 1), 0);
    }

    #[test]
    fn test_tape_write_rewind_read_and_delay_tick() {
        let mut bus = Bus::new();

        // Motor on
        bus.write_byte(IO_TAPE_CMD + 1, TAPE_CMD_MOTOR_ON);
        assert_eq!(bus.read_byte(IO_TAPE_STATUS + 1) & 0x09, 0x09); // Motor + Busy
        bus.tick_peripherals(2000);
        assert_eq!(bus.read_byte(IO_TAPE_STATUS + 1) & 0x08, 0x00); // Not busy
        assert_eq!(bus.read_byte(IO_TAPE_DELAY), 0);
        assert_eq!(bus.read_byte(IO_TAPE_DELAY + 1), 0);

        // Write 2 bytes
        bus.write_byte(IO_TAPE_DATA + 1, 0x42);
        bus.write_byte(IO_TAPE_CMD + 1, TAPE_CMD_WRITE);
        bus.tick_peripherals(20);

        bus.write_byte(IO_TAPE_DATA + 1, 0x99);
        bus.write_byte(IO_TAPE_CMD + 1, TAPE_CMD_WRITE);
        bus.tick_peripherals(20);

        // Rewind and read back
        bus.write_byte(IO_TAPE_CMD + 1, TAPE_CMD_REWIND);
        bus.tick_peripherals(1000);

        bus.write_byte(IO_TAPE_CMD + 1, TAPE_CMD_READ);
        assert_eq!(bus.read_byte(IO_TAPE_DATA + 1), 0x42);

        bus.write_byte(IO_TAPE_CMD + 1, TAPE_CMD_READ);
        assert_eq!(bus.read_byte(IO_TAPE_DATA + 1), 0x99);
    }
}
