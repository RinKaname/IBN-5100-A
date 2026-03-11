// IBN-5100-A Core Architecture
// A fictional 16-bit processor inspired by the IBM PALM architecture

use bitflags::bitflags;
use crate::bus::Bus;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct StatusFlags: u8 {
        const ZERO     = 0b0000_0001; // Z Flag: Result is zero
        const CARRY    = 0b0000_0010; // C Flag: Arithmetic carry/borrow
        const SIGN     = 0b0000_0100; // S Flag: Result is negative
        const OVERFLOW = 0b0000_1000; // O Flag: Arithmetic overflow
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

pub struct CPU {
    pub registers: [u16; 16], // 16 General purpose registers (R0-R15)
    pub pc: u16,              // Program Counter
    pub sp: u16,              // Stack Pointer
    pub flags: StatusFlags,   // Status Flags (Carry, Zero, etc.)

    pub is_halted: bool,
    pub cycles: u64,          // Total clock cycles executed
}

impl CPU {
    pub fn new() -> Self {
        Self {
            registers: [0; 16],
            pc: 0x0000,
            sp: 0xFFFF, // Stack grows downwards, typical for this era
            flags: StatusFlags::empty(),
            is_halted: false,
            cycles: 0,
        }
    }

    // Fungsi fetch: mengambil instruksi dari memory berdasarkan PC (Big-Endian)
    pub fn fetch(&mut self, bus: &mut Bus) -> u16 {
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
        let cycles_taken = match instruction {
            Instruction::NOP => {
                // Do nothing
                2 // 2 cycles for fetch and decode
            }
            Instruction::HLT => {
                self.is_halted = true;
                2 // 2 cycles for fetch and decode
            }
            Instruction::LDI(reg, imm) => {
                self.registers[reg] = imm as u16;
                4 // 4 cycles: fetch, decode, memory write (internal register)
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

                4 // 4 cycles: fetch, decode, read registers, ALU op, write register
            }
            Instruction::UNKNOWN(op) => {
                println!("Unknown opcode: {:04X} at PC: {:04X}", op, self.pc - 2);
                2 // Minimum cycles for an unknown instruction (fetch + decode)
            }
        };

        self.cycles += cycles_taken;
    }
}
