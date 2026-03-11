// IBN-5100-A Core Architecture
// A fictional 16-bit processor inspired by the IBM PALM architecture

use bitflags::bitflags;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct StatusFlags: u8 {
        const ZERO     = 0b0000_0001; // Z Flag: Result is zero
        const CARRY    = 0b0000_0010; // C Flag: Arithmetic carry/borrow
        const SIGN     = 0b0000_0100; // S Flag: Result is negative
        const OVERFLOW = 0b0000_1000; // O Flag: Arithmetic overflow
    }
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    NOP,               // No Operation
    HLT,               // Halt Execution
    LDI(usize, u8),    // Load Immediate to Register (Reg, Imm8)
    ADD(usize, usize), // Add Register to Register (Rd, Rs)
    UNKNOWN(u16),      // Unknown Opcode
}

pub struct Motherboard {
    pub cpu: CPU,
    pub bus: Bus,
}

impl Motherboard {
    pub fn new() -> Self {
        Self {
            cpu: CPU::new(),
            bus: Bus::new(),
        }
    }

    pub fn step(&mut self) {
        self.cpu.step(&mut self.bus);
    }
}

pub struct CPU {
    pub registers: [u16; 16], // 16 General purpose registers (R0-R15)
    pub pc: u16,              // Program Counter
    pub sp: u16,              // Stack Pointer
    pub flags: StatusFlags,   // Status Flags (Carry, Zero, etc.)

    pub is_halted: bool,
}

impl CPU {
    pub fn new() -> Self {
        Self {
            registers: [0; 16],
            pc: 0x0000,
            sp: 0xFFFF, // Stack grows downwards, typical for this era
            flags: StatusFlags::empty(),
            is_halted: false,
        }
    }

    // Fungsi fetch: mengambil instruksi dari memory berdasarkan PC (Big-Endian)
    pub fn fetch(&mut self, bus: &Bus) -> u16 {
        let hi = bus.read_byte(self.pc) as u16;
        let lo = bus.read_byte(self.pc + 1) as u16;
        let opcode = (hi << 8) | lo;
        self.pc += 2;
        opcode
    }

    // Basic instruction cycle loop
    pub fn step(&mut self, bus: &mut Bus) {
        if self.is_halted {
            return;
        }

        let opcode = self.fetch(bus);
        let instruction = self.decode(opcode);
        self.execute(instruction, bus);
    }

    // Decode 16-bit opcode into Instruction
    pub fn decode(&self, opcode: u16) -> Instruction {
        let op = (opcode & 0xF000) >> 12; // Top 4 bits

        match op {
            0x0 => {
                // Special or Control Instructions
                match opcode {
                    0x0000 => Instruction::NOP,
                    0x0FFF => Instruction::HLT,
                    _ => Instruction::UNKNOWN(opcode),
                }
            }
            0x1 => {
                // LOAD IMMEDIATE (LDI R, Imm8)
                // Format: 0001 RRRR IIII IIII
                let reg = ((opcode & 0x0F00) >> 8) as usize;
                let imm = (opcode & 0x00FF) as u8;
                Instruction::LDI(reg, imm)
            }
            0x2 => {
                // ADD (ADD Rd, Rs)
                // Format: 0010 DDDD SSSS 0000
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::ADD(rd, rs)
            }
            _ => Instruction::UNKNOWN(opcode),
        }
    }

    pub fn execute(&mut self, instruction: Instruction, _bus: &mut Bus) {
        match instruction {
            Instruction::NOP => {
                // Do nothing
            }
            Instruction::HLT => {
                self.is_halted = true;
            }
            Instruction::LDI(reg, imm) => {
                self.registers[reg] = imm as u16;
            }
            Instruction::ADD(rd, rs) => {
                let a = self.registers[rd];
                let b = self.registers[rs];
                let (result, carry) = a.overflowing_add(b);

                self.registers[rd] = result;

                // Update Flags
                self.flags.set(StatusFlags::ZERO, result == 0);
                self.flags.set(StatusFlags::CARRY, carry);
                self.flags.set(StatusFlags::SIGN, (result & 0x8000) != 0);

                // Overflow flag: true if both operands have the same sign and the result has a different sign
                let overflow = ((a ^ result) & (b ^ result) & 0x8000) != 0;
                self.flags.set(StatusFlags::OVERFLOW, overflow);
            }
            Instruction::UNKNOWN(op) => {
                println!("Unknown opcode: {:04X} at PC: {:04X}", op, self.pc - 2);
            }
        }
    }
}
