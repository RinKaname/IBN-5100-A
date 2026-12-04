// IBN-5100-A Core Architecture (Rev 2.0)
// A fictional 16-bit processor inspired by the IBM 5100 PALM architecture

use crate::bus::Bus;

// Cycle count constants
const CYCLES_FETCH_DECODE: u64 = 2;
const CYCLES_BASIC_OP: u64 = 4;
const CYCLES_MEMORY_OP: u64 = 6;
const CYCLES_STACK_OP: u64 = 8;
const CYCLES_MUL: u64 = 12;
const CYCLES_DIV: u64 = 16;
const CYCLES_IRET: u64 = 10;
const CYCLES_INTERRUPT_PENALTY: u64 = 14;

pub const RESET_SP: u16 = 0x7FFE; // Top of Fixed RAM (even-aligned; survives bank switches)

pub use crate::alu::StatusFlags;

pub struct CPU {
    pub registers: [u16; 16], // 16 General purpose registers (R0-R15)
    pub pc: u16,              // Program Counter
    pub sp: u16,              // Stack Pointer
    pub flags: StatusFlags,   // Status Flags (Carry, Zero, Sign, Overflow)

    pub is_halted: bool,
    pub cycles: u64, // Total clock cycles executed

    pub interrupts_enabled: bool,
    pub pending_interrupt: Option<u16>, // Holds the address of the interrupt vector
}

impl CPU {
    pub fn new() -> Self {
        Self {
            registers: [0; 16],
            pc: 0x0000,
            sp: RESET_SP,
            flags: StatusFlags::empty(),
            is_halted: false,
            cycles: 0,
            interrupts_enabled: false,
            pending_interrupt: None,
        }
    }

    fn read_word(bus: &mut Bus, addr: u16) -> u16 {
        let hi = bus.read_byte(addr) as u16;
        let lo = bus.read_byte(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    fn write_word(bus: &mut Bus, addr: u16, val: u16) {
        bus.write_byte(addr, (val >> 8) as u8);
        bus.write_byte(addr.wrapping_add(1), (val & 0xFF) as u8);
    }

    fn push_word(&mut self, val: u16, bus: &mut Bus) {
        self.sp = self.sp.wrapping_sub(2);
        Self::write_word(bus, self.sp, val);
    }

    fn pop_word(&mut self, bus: &mut Bus) -> u16 {
        let val = Self::read_word(bus, self.sp);
        self.sp = self.sp.wrapping_add(2);
        val
    }

    // Fetch a 16-bit Big-Endian word from memory at PC and advance PC by 2
    pub fn fetch(&mut self, bus: &mut Bus) -> u16 {
        let opcode = Self::read_word(bus, self.pc);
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
        let mut next_word_fn = || self.fetch(bus);
        let instruction = crate::instruction::Instruction::decode(opcode, &mut next_word_fn);
        self.execute(instruction, bus);
    }

    fn handle_interrupt(&mut self, vector_addr: u16, bus: &mut Bus) {
        // 1. Disable interrupts to prevent nested interrupt loops
        self.interrupts_enabled = false;

        // 2. Push PC to Stack
        self.push_word(self.pc, bus);

        // 3. Push Flags to Stack (aligned as 16-bit: [flags, 0x00])
        self.push_word((self.flags.bits() as u16) << 8, bus);

        // 4. Jump to Interrupt Handler (Vector Address)
        self.pc = vector_addr;

        // 5. Accumulate penalty cycles for context switch
        self.cycles += CYCLES_INTERRUPT_PENALTY;
    }

    pub fn execute(&mut self, instruction: crate::instruction::Instruction, bus: &mut Bus) {
        use crate::instruction::Instruction;
        let cycles_taken = match instruction {
            Instruction::NOP => CYCLES_FETCH_DECODE,
            Instruction::HLT => {
                self.is_halted = true;
                CYCLES_FETCH_DECODE
            }
            Instruction::LDI(reg, imm) => {
                self.registers[reg & 0xF] = imm as u16;
                CYCLES_BASIC_OP
            }
            Instruction::LDI16(reg, imm16) => {
                self.registers[reg & 0xF] = imm16;
                CYCLES_MEMORY_OP
            }
            Instruction::MOV(rd, rs) => {
                self.registers[rd & 0xF] = self.registers[rs & 0xF];
                CYCLES_BASIC_OP
            }
            Instruction::PUSH(rs) => {
                let val = self.registers[rs & 0xF];
                self.push_word(val, bus);
                CYCLES_STACK_OP
            }
            Instruction::POP(rd) => {
                self.registers[rd & 0xF] = self.pop_word(bus);
                CYCLES_MEMORY_OP
            }
            Instruction::ADD(rd, rs) => {
                let (res, flags) =
                    crate::alu::add(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_BASIC_OP
            }
            Instruction::SUB(rd, rs) => {
                let (res, flags) =
                    crate::alu::sub(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_BASIC_OP
            }
            Instruction::AND(rd, rs) => {
                let (res, flags) =
                    crate::alu::and(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_BASIC_OP
            }
            Instruction::OR(rd, rs) => {
                let (res, flags) =
                    crate::alu::or(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_BASIC_OP
            }
            Instruction::XOR(rd, rs) => {
                let (res, flags) =
                    crate::alu::xor(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_BASIC_OP
            }
            Instruction::NOT(rd) => {
                let (res, flags) = crate::alu::not(self.registers[rd & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_BASIC_OP
            }
            Instruction::SHL(rd, rs) => {
                let shift_amt = self.registers[rs & 0xF] & 0x000F;
                let (res, flags) = crate::alu::shl(self.registers[rd & 0xF], shift_amt);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_BASIC_OP
            }
            Instruction::SHR(rd, rs) => {
                let shift_amt = self.registers[rs & 0xF] & 0x000F;
                let (res, flags) = crate::alu::shr(self.registers[rd & 0xF], shift_amt);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_BASIC_OP
            }
            Instruction::CMP(rd, rs) => {
                self.flags = crate::alu::cmp(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                CYCLES_BASIC_OP
            }
            Instruction::MUL(rd, rs) => {
                let (res, flags) =
                    crate::alu::mul(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_MUL
            }
            Instruction::DIV(rd, rs) => {
                let (res, flags) =
                    crate::alu::div(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_DIV
            }
            Instruction::IDIV(rd, rs) => {
                let (res, flags) =
                    crate::alu::idiv(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_DIV
            }
            Instruction::MOD(rd, rs) => {
                let (res, flags) =
                    crate::alu::rem(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_DIV
            }
            Instruction::IMOD(rd, rs) => {
                let (res, flags) =
                    crate::alu::irem(self.registers[rd & 0xF], self.registers[rs & 0xF]);
                self.registers[rd & 0xF] = res;
                self.flags = flags;
                CYCLES_DIV
            }
            Instruction::LD(reg, addr) => {
                self.registers[reg & 0xF] = Self::read_word(bus, addr);
                CYCLES_MEMORY_OP
            }
            Instruction::ST(addr, reg) => {
                Self::write_word(bus, addr, self.registers[reg & 0xF]);
                CYCLES_MEMORY_OP
            }
            Instruction::LDR(rd, rs) => {
                let addr = self.registers[rs & 0xF];
                self.registers[rd & 0xF] = bus.read_byte(addr) as u16;
                CYCLES_BASIC_OP
            }
            Instruction::STR(rd, rs) => {
                let addr = self.registers[rd & 0xF];
                let val = (self.registers[rs & 0xF] & 0xFF) as u8;
                bus.write_byte(addr, val);
                CYCLES_BASIC_OP
            }
            Instruction::LDW(rd, rs) => {
                let addr = self.registers[rs & 0xF];
                self.registers[rd & 0xF] = Self::read_word(bus, addr);
                CYCLES_MEMORY_OP
            }
            Instruction::STW(rd, rs) => {
                let addr = self.registers[rd & 0xF];
                Self::write_word(bus, addr, self.registers[rs & 0xF]);
                CYCLES_MEMORY_OP
            }
            Instruction::JMP(addr) => {
                self.pc = addr;
                CYCLES_BASIC_OP
            }
            Instruction::JCC(cond, addr) => {
                if cond.is_met(self.flags) {
                    self.pc = addr;
                    CYCLES_BASIC_OP
                } else {
                    CYCLES_FETCH_DECODE
                }
            }
            Instruction::CALL(addr) => {
                self.push_word(self.pc, bus);
                self.pc = addr;
                CYCLES_STACK_OP
            }
            Instruction::RET => {
                self.pc = self.pop_word(bus);
                CYCLES_MEMORY_OP
            }
            Instruction::EI => {
                self.interrupts_enabled = true;
                CYCLES_FETCH_DECODE
            }
            Instruction::DI => {
                self.interrupts_enabled = false;
                CYCLES_FETCH_DECODE
            }
            Instruction::IRET => {
                let flags_word = self.pop_word(bus);
                self.flags = StatusFlags::from_bits_truncate((flags_word >> 8) as u8);
                self.pc = self.pop_word(bus);
                self.interrupts_enabled = true;
                CYCLES_IRET
            }
            Instruction::UNKNOWN(op) => {
                let pc = self.pc.wrapping_sub(2);
                println!("Unknown opcode: {:04X} at PC: {:04X}", op, pc);
                CYCLES_FETCH_DECODE
            }
        };

        self.cycles += cycles_taken;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruction::{BranchCondition, Instruction};

    fn setup_cpu_and_bus() -> (CPU, Bus) {
        (CPU::new(), Bus::new())
    }

    #[test]
    fn test_reset_state() {
        let cpu = CPU::new();
        assert_eq!(cpu.pc, 0x0000);
        assert_eq!(cpu.sp, RESET_SP);
        assert_eq!(cpu.flags, StatusFlags::empty());
        assert!(!cpu.interrupts_enabled);
        assert!(!cpu.is_halted);
    }

    #[test]
    fn test_execute_nop_and_hlt() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.execute(Instruction::NOP, &mut bus);
        assert_eq!(cpu.cycles, 2);

        cpu.execute(Instruction::HLT, &mut bus);
        assert!(cpu.is_halted);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_ldi_ldi16_mov() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.execute(Instruction::LDI(0, 0x42), &mut bus);
        assert_eq!(cpu.registers[0], 0x0042);

        cpu.execute(Instruction::LDI16(1, 0xBEEF), &mut bus);
        assert_eq!(cpu.registers[1], 0xBEEF);

        cpu.flags = StatusFlags::ZERO;
        cpu.execute(Instruction::MOV(2, 1), &mut bus);
        assert_eq!(cpu.registers[2], 0xBEEF);
        assert_eq!(cpu.flags, StatusFlags::ZERO); // MOV preserves flags
    }

    #[test]
    fn test_execute_push_pop() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[3] = 0x1234;
        cpu.execute(Instruction::PUSH(3), &mut bus);
        assert_eq!(cpu.sp, RESET_SP - 2);
        assert_eq!(bus.read_byte(RESET_SP - 2), 0x12);
        assert_eq!(bus.read_byte(RESET_SP - 1), 0x34);

        cpu.execute(Instruction::POP(4), &mut bus);
        assert_eq!(cpu.registers[4], 0x1234);
        assert_eq!(cpu.sp, RESET_SP);
    }

    #[test]
    fn test_execute_alu_ops() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 10;
        cpu.registers[2] = 20;
        cpu.execute(Instruction::ADD(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 30);

        cpu.execute(Instruction::SUB(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 10);

        cpu.registers[1] = 0b1100;
        cpu.registers[2] = 0b1010;
        cpu.execute(Instruction::AND(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 0b1000);

        cpu.execute(Instruction::OR(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 0b1010);

        cpu.execute(Instruction::XOR(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 0);
        assert!(cpu.flags.contains(StatusFlags::ZERO));

        cpu.execute(Instruction::NOT(1), &mut bus);
        assert_eq!(cpu.registers[1], 0xFFFF);
        assert!(cpu.flags.contains(StatusFlags::SIGN));
    }

    #[test]
    fn test_execute_shifts_mul_div_idiv_mod() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 0b0001;
        cpu.registers[2] = 3;
        cpu.execute(Instruction::SHL(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 0b1000);

        cpu.execute(Instruction::SHR(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 0b0001);

        cpu.registers[1] = 10;
        cpu.registers[2] = 5;
        cpu.execute(Instruction::MUL(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 50);

        cpu.registers[1] = 17;
        cpu.registers[2] = 5;
        cpu.execute(Instruction::DIV(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 3);

        cpu.registers[1] = 17;
        cpu.registers[2] = 5;
        cpu.execute(Instruction::MOD(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 2);

        cpu.registers[1] = (-10i16) as u16;
        cpu.registers[2] = 3;
        cpu.execute(Instruction::IDIV(1, 2), &mut bus);
        assert_eq!(cpu.registers[1] as i16, -3);

        cpu.registers[1] = (-10i16) as u16;
        cpu.registers[2] = 3;
        cpu.execute(Instruction::IMOD(1, 2), &mut bus);
        assert_eq!(cpu.registers[1] as i16, -1);
    }

    #[test]
    fn test_execute_memory_direct_and_indirect() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 0x5678;
        cpu.execute(Instruction::ST(0x2800, 1), &mut bus);
        cpu.execute(Instruction::LD(2, 0x2800), &mut bus);
        assert_eq!(cpu.registers[2], 0x5678);

        cpu.registers[3] = 0x2810;
        cpu.registers[4] = 0xABCD;
        cpu.execute(Instruction::STW(3, 4), &mut bus);
        cpu.execute(Instruction::LDW(5, 3), &mut bus);
        assert_eq!(cpu.registers[5], 0xABCD);

        cpu.registers[6] = 0x2820;
        cpu.registers[7] = 0xEF;
        cpu.execute(Instruction::STR(6, 7), &mut bus);
        cpu.execute(Instruction::LDR(8, 6), &mut bus);
        assert_eq!(cpu.registers[8], 0x00EF);
    }

    #[test]
    fn test_execute_branches_and_signed_comparisons() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();

        // -5 < 3 (signed)
        cpu.registers[1] = (-5i16) as u16;
        cpu.registers[2] = 3;
        cpu.execute(Instruction::CMP(1, 2), &mut bus);

        cpu.pc = 0x0100;
        cpu.execute(Instruction::JCC(BranchCondition::Less, 0x0200), &mut bus);
        assert_eq!(cpu.pc, 0x0200);

        cpu.pc = 0x0100;
        cpu.execute(Instruction::JCC(BranchCondition::Greater, 0x0200), &mut bus);
        assert_eq!(cpu.pc, 0x0100);

        cpu.pc = 0x0100;
        cpu.execute(Instruction::JCC(BranchCondition::NotZero, 0x0300), &mut bus);
        assert_eq!(cpu.pc, 0x0300);

        // Equal
        cpu.registers[1] = 42;
        cpu.registers[2] = 42;
        cpu.execute(Instruction::CMP(1, 2), &mut bus);
        cpu.pc = 0x0100;
        cpu.execute(Instruction::JCC(BranchCondition::Zero, 0x0400), &mut bus);
        assert_eq!(cpu.pc, 0x0400);
    }

    #[test]
    fn test_execute_call_ret_and_iret() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.pc = 0x0100;
        cpu.execute(Instruction::CALL(0x1000), &mut bus);
        assert_eq!(cpu.pc, 0x1000);
        assert_eq!(cpu.sp, RESET_SP - 2);

        cpu.execute(Instruction::RET, &mut bus);
        assert_eq!(cpu.pc, 0x0100);
        assert_eq!(cpu.sp, RESET_SP);

        // Interrupt entry + IRET round-trip
        cpu.flags = StatusFlags::ZERO | StatusFlags::CARRY;
        cpu.interrupts_enabled = true;
        cpu.pending_interrupt = Some(0x0010);
        bus.rom[0x0010] = 0x00;
        bus.rom[0x0011] = 0x13; // IRET
        cpu.step(&mut bus);
        assert_eq!(cpu.pc, 0x0100);
        assert_eq!(cpu.sp, RESET_SP);
        assert_eq!(cpu.flags, StatusFlags::ZERO | StatusFlags::CARRY);
        assert!(cpu.interrupts_enabled);
    }

    #[test]
    fn test_out_of_bounds_register_access_and_pc_wrap() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.execute(Instruction::LDI(20, 0xAB), &mut bus);
        assert_eq!(cpu.registers[4], 0x00AB);

        // Wrapping fetch at 0xFFFE shouldn't panic
        cpu.pc = 0xFFFE;
        let _ = cpu.fetch(&mut bus);
        assert_eq!(cpu.pc, 0x0000);
    }
}
