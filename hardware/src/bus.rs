pub struct Bus {
    pub rom: Vec<u8>,           // 0x0000 - 0x0FFF (4KB)
    pub io_registers: Vec<u8>,  // 0x1000 - 0x1FFF (4KB)
    pub vram: Vec<u8>,          // 0x2000 - 0x27FF (2KB)
    pub fixed_ram: Vec<u8>,     // 0x2800 - 0x7FFF (22KB)
    pub swappable_ram: Vec<u8>, // 0x8000 - 0xFFFF (32KB)

    pub current_bank: u8,
}

impl Bus {
    pub fn new() -> Self {
        Self {
            rom: vec![0; 4096],
            io_registers: vec![0; 4096],
            vram: vec![0; 2048],
            fixed_ram: vec![0; 22528], // 22KB
            swappable_ram: vec![0; 32768], // 32KB
            current_bank: 0,
        }
    }

    pub fn read_byte(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.rom[addr as usize],
            0x1000..=0x1FFF => self.io_registers[(addr - 0x1000) as usize],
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
                self.io_registers[(addr - 0x1000) as usize] = val;
                // Example: Address 0x1000 is the bank switch register
                if addr == 0x1000 {
                    self.current_bank = val;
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
}
