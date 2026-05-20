// IBN-5100-A Core Architecture
// A fictional 16-bit processor inspired by the IBM PALM architecture

use crate::bus::Bus;
pub use crate::alu::StatusFlags;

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

        // Check for pending interrupts before fetching next instruction
        if self.interrupts_enabled {
            if let Some(vector_addr) = self.pending_interrupt {
                self.handle_interrupt(vector_addr, bus);
                self.pending_interrupt = None;
            }
        }

        let opcode = self.fetch(bus);
        let mut next_word_fn = || self.fetch(bus);
        let instruction = crate::instruction::Instruction::decode(opcode, &mut next_word_fn);
        self.execute(instruction, bus);
    }

    fn handle_interrupt(&mut self, vector_addr: u16, bus: &mut Bus) {
        // 1. Disable interrupts to prevent nested interrupt loops
        self.interrupts_enabled = false;

        // 2. Push PC to Stack
        self.sp -= 2;
        bus.write_byte(self.sp, (self.pc >> 8) as u8);
        bus.write_byte(self.sp + 1, (self.pc & 0xFF) as u8);

        // 3. Push Flags to Stack (aligned as 16-bit to keep stack aligned)
        self.sp -= 2;
        bus.write_byte(self.sp, self.flags.bits());
        bus.write_byte(self.sp + 1, 0x00);

        // 4. Jump to Interrupt Handler (Vector Address)
        self.pc = vector_addr;

        // 5. Accumulate penalty cycles for context switch
        self.cycles += 14;
    }

    pub fn execute(&mut self, instruction: crate::instruction::Instruction, bus: &mut Bus) {
        use crate::instruction::Instruction;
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
                self.registers[reg & 0xF] = imm as u16;
                4 // 4 cycles: fetch, decode, memory write (internal register)
            }
            Instruction::ADD(rd, rs) => {
                let (res, flags) = crate::alu::add(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                4
            }
            Instruction::SUB(rd, rs) => {
                let (res, flags) = crate::alu::sub(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                4
            }
            Instruction::OR(rd, rs) => {
                let (res, flags) = crate::alu::or(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                4
            }
            Instruction::XOR(rd, rs) => {
                let (res, flags) = crate::alu::xor(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                4
            }
            Instruction::SHL(rd, rs) => {
                // Shift amount is usually taken from bottom bits
                let shift_amt = self.registers[rs & 0xF] & 0x000F;
                let (res, flags) = crate::alu::shl(self.registers[rd & 0xF], shift_amt);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                4
            }
            Instruction::SHR(rd, rs) => {
                let shift_amt = self.registers[rs & 0xF] & 0x000F;
                let (res, flags) = crate::alu::shr(self.registers[rd & 0xF], shift_amt);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                4
            }
            Instruction::CMP(rd, rs) => {
                self.flags = crate::alu::cmp(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                4
            }
            Instruction::MUL(rd, rs) => {
                let (res, flags) = crate::alu::mul(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                12
            }
            Instruction::DIV(rd, rs) => {
                let (res, flags) = crate::alu::div(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                16
            }
            Instruction::LD(reg, addr) => {
                // Load 16-bit value from memory (Big-Endian)
                let hi = bus.read_byte(addr) as u16;
                let lo = bus.read_byte(addr + 1) as u16;
                self.registers[reg & 0xF] = (hi << 8) | lo;
                6 // Memory access takes longer
            }
            Instruction::ST(addr, reg) => {
                // Store 16-bit value to memory (Big-Endian)
                let val = self.registers[reg & 0xF];
                bus.write_byte(addr, (val >> 8) as u8);
                bus.write_byte(addr + 1, (val & 0xFF) as u8);
                6
            }
            Instruction::LDR(rd, rs) => {
                // Load 8-bit byte from memory using address in Rs
                let addr = self.registers[rs & 0xF];
                self.registers[rd & 0xF] = bus.read_byte(addr) as u16;
                4
            }
            Instruction::STR(rd, rs) => {
                // Store 8-bit byte from Rs to memory using address in Rd
                let addr = self.registers[rd & 0xF];
                let val = (self.registers[rs & 0xF] & 0xFF) as u8;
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
                self.sp -= 2;
                bus.write_byte(self.sp, (self.pc >> 8) as u8);
                bus.write_byte(self.sp + 1, (self.pc & 0xFF) as u8);

                self.pc = addr;
                8 // Stack manipulation is slow
            }
            Instruction::RET => {
                // Pop PC from Stack
                let hi = bus.read_byte(self.sp) as u16;
                let lo = bus.read_byte(self.sp + 1) as u16;
                self.sp += 2;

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
                self.sp += 2; // We push 16-bit values to keep stack aligned, so pop 2 bytes

                // 2. Pop PC from Stack
                let hi = bus.read_byte(self.sp) as u16;
                let lo = bus.read_byte(self.sp + 1) as u16;
                self.sp += 2;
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


#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruction::Instruction;

    #[test]
    fn test_out_of_bounds_register_access() {
        let mut cpu = CPU::new();
        let mut bus = Bus::new();

        // Pass an invalid register index >= 16 (e.g., 20)
        // With the mask & 0xF applied, 20 & 0xF = 4
        cpu.execute(Instruction::LDI(20, 0xAB), &mut bus);

        // Verify that it wrapped to register 4 without panicking
        assert_eq!(cpu.registers[4], 0x00AB);

        // Also test an ALU operation
        cpu.registers[4] = 10;
        cpu.registers[5] = 20;

        // ADD(rd: 20 -> 4, rs: 21 -> 5)
        cpu.execute(Instruction::ADD(20, 21), &mut bus);

        assert_eq!(cpu.registers[4], 30);
    }
}
