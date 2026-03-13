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

    // ALU Math/Logic (Register to Register: Rd, Rs)
    SUB(usize, usize), // Subtract (Rd = Rd - Rs)
    OR(usize, usize),  // Bitwise OR (Rd = Rd | Rs)
    XOR(usize, usize), // Bitwise XOR (Rd = Rd ^ Rs)
    SHL(usize, usize), // Shift Left (Rd = Rd << Rs)
    SHR(usize, usize), // Shift Right Logical (Rd = Rd >> Rs)
    CMP(usize, usize), // Compare (Like SUB, but only sets flags, doesn't store result)
    MUL(usize, usize), // Multiply (Rd = Rd * Rs)
    DIV(usize, usize), // Divide (Rd = Rd / Rs)

    // Memory Instructions (32-bit: Opcode + 16-bit Immediate Address)
    LD(usize, u16),    // Load from immediate 16-bit address to Register (Reg, Addr16)
    ST(u16, usize),    // Store Register to immediate 16-bit address (Addr16, Reg)

    // Register Indirect Memory Instructions (16-bit)
    LDR(usize, usize), // Load 8-bit byte from address in Rs to Rd (Rd = MEM[Rs])
    STR(usize, usize), // Store 8-bit byte from Rd to address in Rs (MEM[Rd] = Rs)

    // Control Flow (32-bit: Opcode + 16-bit Immediate Address)
    JMP(u16),          // Jump to immediate 16-bit address (Addr16)
    JZ(u16),           // Jump if Zero flag is set (Addr16)
    CALL(u16),         // Call Subroutine at immediate 16-bit address (Addr16)
    RET,               // Return from Subroutine (16-bit instruction)

    // Interrupts
    EI,                // Enable Interrupts
    DI,                // Disable Interrupts
    IRET,              // Interrupt Return (Restore PC and Flags from Stack)

    UNKNOWN(u16),      // Unknown Opcode
}

pub struct CPU {
    pub registers: [u16; 16], // 16 General purpose registers (R0-R15)
    pub pc: u16,              // Program Counter
    pub sp: u16,              // Stack Pointer
    pub flags: StatusFlags,   // Status Flags (Carry, Zero, etc.)

    pub is_halted: bool,
    pub cycles: u64,          // Total clock cycles executed

    pub interrupts_enabled: bool,
    pub pending_interrupt: Option<u16>, // Holds the address of the interrupt vector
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
            interrupts_enabled: false,
            pending_interrupt: None,
        }
    }

    // Fungsi fetch: mengambil instruksi dari memory berdasarkan PC (Big-Endian)
    pub fn fetch(&mut self, bus: &mut Bus) -> u16 {
        let hi = bus.read_byte(self.pc) as u16;
        let lo = bus.read_byte(self.pc.wrapping_add(1)) as u16;
        let opcode = (hi << 8) | lo;
        self.pc = self.pc.wrapping_add(2);
        opcode
    }

    // Basic instruction cycle loop
    pub fn step(&mut self, bus: &mut Bus) {
        if self.is_halted {
            return;
        }

        // Check for pending interrupts before fetching next instruction
        if self.interrupts_enabled {
            if let Some(vector_addr) = self.pending_interrupt {
                self.handle_interrupt(vector_addr, bus);
                self.pending_interrupt = None;
            }
        }

        let opcode = self.fetch(bus);
        let instruction = self.decode(opcode, bus);
        self.execute(instruction, bus);
    }

    fn handle_interrupt(&mut self, vector_addr: u16, bus: &mut Bus) {
        // 1. Disable interrupts to prevent nested interrupt loops
        self.interrupts_enabled = false;

        // 2. Push PC to Stack
        self.sp = self.sp.wrapping_sub(2);
        bus.write_byte(self.sp, (self.pc >> 8) as u8);
        bus.write_byte(self.sp.wrapping_add(1), (self.pc & 0xFF) as u8);

        // 3. Push Flags to Stack (aligned as 16-bit to keep stack aligned)
        self.sp = self.sp.wrapping_sub(2);
        bus.write_byte(self.sp, self.flags.bits());
        bus.write_byte(self.sp.wrapping_add(1), 0x00);

        // 4. Jump to Interrupt Handler (Vector Address)
        self.pc = vector_addr;

        // 5. Accumulate penalty cycles for context switch
        self.cycles += 14;
    }

    // Decode 16-bit opcode into Instruction
    pub fn decode(&mut self, opcode: u16, bus: &mut Bus) -> Instruction {
        let op = (opcode & 0xF000) >> 12; // Top 4 bits

        match op {
            0x0 => {
                // Special or Control Instructions
                // LDR format: 0000 1010 DDDD SSSS (0x0A__)
                // STR format: 0000 1011 DDDD SSSS (0x0B__)
                let sub_op = (opcode & 0x0F00) >> 8;
                if sub_op == 0xA {
                    let rd = ((opcode & 0x00F0) >> 4) as usize;
                    let rs = (opcode & 0x000F) as usize;
                    Instruction::LDR(rd, rs)
                } else if sub_op == 0xB {
                    let rd = ((opcode & 0x00F0) >> 4) as usize; // Dest Address Reg
                    let rs = (opcode & 0x000F) as usize;        // Source Data Reg
                    Instruction::STR(rd, rs)
                } else {
                    match opcode {
                        0x0000 => Instruction::NOP,
                        0x0FFF => Instruction::HLT,
                        0x0010 => Instruction::RET,  // Format: 0000 0000 0001 0000
                        0x0011 => Instruction::EI,   // Format: 0000 0000 0001 0001
                        0x0012 => Instruction::DI,   // Format: 0000 0000 0001 0010
                        0x0013 => Instruction::IRET, // Format: 0000 0000 0001 0011
                        _ => Instruction::UNKNOWN(opcode),
                    }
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
            0x3 => {
                // LOAD FROM ADDRESS (LD R, Addr16) - 32-bit instruction
                // Format word 1: 0011 RRRR 0000 0000
                // Format word 2: AAAA AAAA AAAA AAAA
                let reg = ((opcode & 0x0F00) >> 8) as usize;
                let addr = self.fetch(bus); // Fetch next 16-bit word as immediate address
                Instruction::LD(reg, addr)
            }
            0x4 => {
                // STORE TO ADDRESS (ST Addr16, R) - 32-bit instruction
                // Format word 1: 0100 RRRR 0000 0000
                // Format word 2: AAAA AAAA AAAA AAAA
                let reg = ((opcode & 0x0F00) >> 8) as usize;
                let addr = self.fetch(bus); // Fetch next 16-bit word as immediate address
                Instruction::ST(addr, reg)
            }
            0x5 => {
                // JUMP UNCONDITIONAL (JMP Addr16) - 32-bit instruction
                // Format word 1: 0101 0000 0000 0000
                // Format word 2: AAAA AAAA AAAA AAAA
                let addr = self.fetch(bus);
                Instruction::JMP(addr)
            }
            0x6 => {
                // JUMP IF ZERO (JZ Addr16) - 32-bit instruction
                // Format word 1: 0110 0000 0000 0000
                // Format word 2: AAAA AAAA AAAA AAAA
                let addr = self.fetch(bus);
                Instruction::JZ(addr)
            }
            0x7 => {
                // CALL SUBROUTINE (CALL Addr16) - 32-bit instruction
                // Format word 1: 0111 0000 0000 0000
                // Format word 2: AAAA AAAA AAAA AAAA
                let addr = self.fetch(bus);
                Instruction::CALL(addr)
            }
            0x8 => {
                // SUB (SUB Rd, Rs)
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::SUB(rd, rs)
            }
            0x9 => {
                // OR (OR Rd, Rs)
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::OR(rd, rs)
            }
            0xA => {
                // XOR (XOR Rd, Rs)
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::XOR(rd, rs)
            }
            0xB => {
                // SHL (SHL Rd, Rs)
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::SHL(rd, rs)
            }
            0xC => {
                // SHR (SHR Rd, Rs)
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::SHR(rd, rs)
            }
            0xD => {
                // CMP (CMP Rd, Rs)
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::CMP(rd, rs)
            }
            0xE => {
                // MUL (MUL Rd, Rs)
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::MUL(rd, rs)
            }
            0xF => {
                // DIV (DIV Rd, Rs)
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::DIV(rd, rs)
            }
            _ => Instruction::UNKNOWN(opcode),
        }
    }

    pub fn execute(&mut self, instruction: Instruction, bus: &mut Bus) {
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
            Instruction::SUB(rd, rs) => {
                let a = self.registers[rd];
                let b = self.registers[rs];
                let (result, borrow) = a.overflowing_sub(b);

                self.registers[rd] = result;

                self.flags.set(StatusFlags::ZERO, result == 0);
                self.flags.set(StatusFlags::CARRY, borrow);
                self.flags.set(StatusFlags::SIGN, (result & 0x8000) != 0);

                let overflow = ((a ^ b) & (a ^ result) & 0x8000) != 0;
                self.flags.set(StatusFlags::OVERFLOW, overflow);

                4
            }
            Instruction::OR(rd, rs) => {
                let result = self.registers[rd] | self.registers[rs];
                self.registers[rd] = result;
                self.flags.set(StatusFlags::ZERO, result == 0);
                self.flags.set(StatusFlags::SIGN, (result & 0x8000) != 0);
                self.flags.set(StatusFlags::CARRY, false);
                self.flags.set(StatusFlags::OVERFLOW, false);
                4
            }
            Instruction::XOR(rd, rs) => {
                let result = self.registers[rd] ^ self.registers[rs];
                self.registers[rd] = result;
                self.flags.set(StatusFlags::ZERO, result == 0);
                self.flags.set(StatusFlags::SIGN, (result & 0x8000) != 0);
                self.flags.set(StatusFlags::CARRY, false);
                self.flags.set(StatusFlags::OVERFLOW, false);
                4
            }
            Instruction::SHL(rd, rs) => {
                // Shift amount is usually taken from bottom bits
                let shift_amt = self.registers[rs] & 0x000F;
                let (result, _carry) = self.registers[rd].overflowing_shl(shift_amt as u32);
                self.registers[rd] = result;
                self.flags.set(StatusFlags::ZERO, result == 0);
                self.flags.set(StatusFlags::SIGN, (result & 0x8000) != 0);
                // Not perfectly accurate to real CPUs for CARRY/OVERFLOW on shifts, but functional
                self.flags.set(StatusFlags::CARRY, false);
                self.flags.set(StatusFlags::OVERFLOW, false);
                4
            }
            Instruction::SHR(rd, rs) => {
                let shift_amt = self.registers[rs] & 0x000F;
                let (result, _carry) = self.registers[rd].overflowing_shr(shift_amt as u32);
                self.registers[rd] = result;
                self.flags.set(StatusFlags::ZERO, result == 0);
                self.flags.set(StatusFlags::SIGN, (result & 0x8000) != 0);
                self.flags.set(StatusFlags::CARRY, false);
                self.flags.set(StatusFlags::OVERFLOW, false);
                4
            }
            Instruction::CMP(rd, rs) => {
                let a = self.registers[rd];
                let b = self.registers[rs];
                let (result, borrow) = a.overflowing_sub(b);

                // Does NOT store result in Rd
                self.flags.set(StatusFlags::ZERO, result == 0);
                self.flags.set(StatusFlags::CARRY, borrow);
                self.flags.set(StatusFlags::SIGN, (result & 0x8000) != 0);
                let overflow = ((a ^ b) & (a ^ result) & 0x8000) != 0;
                self.flags.set(StatusFlags::OVERFLOW, overflow);
                4
            }
            Instruction::MUL(rd, rs) => {
                let a = self.registers[rd] as u32;
                let b = self.registers[rs] as u32;
                let result = a * b; // 32-bit result

                // Store bottom 16 bits in Rd
                self.registers[rd] = (result & 0xFFFF) as u16;

                self.flags.set(StatusFlags::ZERO, self.registers[rd] == 0);
                self.flags.set(StatusFlags::SIGN, (self.registers[rd] & 0x8000) != 0);
                // Carry is often set if the result doesn't fit in 16 bits
                self.flags.set(StatusFlags::CARRY, result > 0xFFFF);
                self.flags.set(StatusFlags::OVERFLOW, false);

                12 // Multiplication is typically slower
            }
            Instruction::DIV(rd, rs) => {
                let divisor = self.registers[rs];
                if divisor == 0 {
                    // Divide by Zero exception (simplistic handling: just clear reg and set flags)
                    self.registers[rd] = 0;
                    self.flags.set(StatusFlags::ZERO, true);
                    self.flags.set(StatusFlags::CARRY, true); // Use carry as error indicator
                    self.flags.set(StatusFlags::OVERFLOW, true);
                } else {
                    let result = self.registers[rd] / divisor;
                    self.registers[rd] = result;
                    self.flags.set(StatusFlags::ZERO, result == 0);
                    self.flags.set(StatusFlags::SIGN, (result & 0x8000) != 0);
                    self.flags.set(StatusFlags::CARRY, false);
                    self.flags.set(StatusFlags::OVERFLOW, false);
                }
                16 // Division is very slow
            }
            Instruction::LD(reg, addr) => {
                // Load 16-bit value from memory (Big-Endian)
                let hi = bus.read_byte(addr) as u16;
                let lo = bus.read_byte(addr.wrapping_add(1)) as u16;
                self.registers[reg] = (hi << 8) | lo;
                6 // Memory access takes longer
            }
            Instruction::ST(addr, reg) => {
                // Store 16-bit value to memory (Big-Endian)
                let val = self.registers[reg];
                bus.write_byte(addr, (val >> 8) as u8);
                bus.write_byte(addr.wrapping_add(1), (val & 0xFF) as u8);
                6
            }
            Instruction::LDR(rd, rs) => {
                // Load 8-bit byte from memory using address in Rs
                let addr = self.registers[rs];
                self.registers[rd] = bus.read_byte(addr) as u16;
                4
            }
            Instruction::STR(rd, rs) => {
                // Store 8-bit byte from Rs to memory using address in Rd
                let addr = self.registers[rd];
                let val = (self.registers[rs] & 0xFF) as u8;
                bus.write_byte(addr, val);
                4
            }
            Instruction::JMP(addr) => {
                self.pc = addr;
                4
            }
            Instruction::JZ(addr) => {
                if self.flags.contains(StatusFlags::ZERO) {
                    self.pc = addr;
                    4 // Jump taken
                } else {
                    2 // Jump not taken
                }
            }
            Instruction::CALL(addr) => {
                // Push PC to Stack
                self.sp = self.sp.wrapping_sub(2);
                bus.write_byte(self.sp, (self.pc >> 8) as u8);
                bus.write_byte(self.sp.wrapping_add(1), (self.pc & 0xFF) as u8);

                self.pc = addr;
                8 // Stack manipulation is slow
            }
            Instruction::RET => {
                // Pop PC from Stack
                let hi = bus.read_byte(self.sp) as u16;
                let lo = bus.read_byte(self.sp.wrapping_add(1)) as u16;
                self.sp = self.sp.wrapping_add(2);

                self.pc = (hi << 8) | lo;
                6
            }
            Instruction::EI => {
                self.interrupts_enabled = true;
                2
            }
            Instruction::DI => {
                self.interrupts_enabled = false;
                2
            }
            Instruction::IRET => {
                // 1. Pop Flags from Stack
                let flags_byte = bus.read_byte(self.sp);
                self.flags = StatusFlags::from_bits_truncate(flags_byte);
                self.sp = self.sp.wrapping_add(2); // We push 16-bit values to keep stack aligned, so pop 2 bytes

                // 2. Pop PC from Stack
                let hi = bus.read_byte(self.sp) as u16;
                let lo = bus.read_byte(self.sp.wrapping_add(1)) as u16;
                self.sp = self.sp.wrapping_add(2);
                self.pc = (hi << 8) | lo;

                // 3. Re-enable interrupts
                self.interrupts_enabled = true;

                10 // Popping multiple things takes time
            }
            Instruction::UNKNOWN(op) => {
                println!("Unknown opcode: {:04X} at PC: {:04X}", op, self.pc - 2);
                2 // Minimum cycles for an unknown instruction (fetch + decode)
            }
        };

        self.cycles += cycles_taken;
    }
}
