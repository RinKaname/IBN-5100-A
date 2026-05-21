// IBN-5100-A Core Architecture
// A fictional 16-bit processor inspired by the IBM PALM architecture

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

pub use crate::alu::StatusFlags;

pub struct CPU {
    pub registers: [u16; 16], // 16 General purpose registers (R0-R15)
    pub pc: u16,              // Program Counter
    pub sp: u16,              // Stack Pointer
    pub flags: StatusFlags,   // Status Flags (Carry, Zero, etc.)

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
        self.cycles += CYCLES_INTERRUPT_PENALTY;
    }

    pub fn execute(&mut self, instruction: crate::instruction::Instruction, bus: &mut Bus) {
        use crate::instruction::Instruction;
        let cycles_taken = match instruction {
            Instruction::NOP => {
                // Do nothing
                CYCLES_FETCH_DECODE // 2 cycles for fetch and decode
            }
            Instruction::HLT => {
                self.is_halted = true;
                CYCLES_FETCH_DECODE // 2 cycles for fetch and decode
            }
            Instruction::LDI(reg, imm) => {
                self.registers[reg & 0xF] = imm as u16;
                CYCLES_BASIC_OP // 4 cycles: fetch, decode, memory write (internal register)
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
            Instruction::SHL(rd, rs) => {
                // Shift amount is usually taken from bottom bits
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
            Instruction::LD(reg, addr) => {
                // Load 16-bit value from memory (Big-Endian)
                let hi = bus.read_byte(addr) as u16;
                let lo = bus.read_byte(addr + 1) as u16;
                self.registers[reg & 0xF] = (hi << 8) | lo;
                CYCLES_MEMORY_OP // Memory access takes longer
            }
            Instruction::ST(addr, reg) => {
                // Store 16-bit value to memory (Big-Endian)
                let val = self.registers[reg & 0xF];
                bus.write_byte(addr, (val >> 8) as u8);
                bus.write_byte(addr + 1, (val & 0xFF) as u8);
                CYCLES_MEMORY_OP
            }
            Instruction::LDR(rd, rs) => {
                // Load 8-bit byte from memory using address in Rs
                let addr = self.registers[rs & 0xF];
                self.registers[rd & 0xF] = bus.read_byte(addr) as u16;
                CYCLES_BASIC_OP
            }
            Instruction::STR(rd, rs) => {
                // Store 8-bit byte from Rs to memory using address in Rd
                let addr = self.registers[rd & 0xF];
                let val = (self.registers[rs & 0xF] & 0xFF) as u8;
                bus.write_byte(addr, val);
                CYCLES_BASIC_OP
            }
            Instruction::JMP(addr) => {
                self.pc = addr;
                CYCLES_BASIC_OP
            }
            Instruction::JZ(addr) => {
                if self.flags.contains(StatusFlags::ZERO) {
                    self.pc = addr;
                    CYCLES_BASIC_OP // Jump taken
                } else {
                    CYCLES_FETCH_DECODE // Jump not taken
                }
            }
            Instruction::CALL(addr) => {
                // Push PC to Stack
                self.sp -= 2;
                bus.write_byte(self.sp, (self.pc >> 8) as u8);
                bus.write_byte(self.sp + 1, (self.pc & 0xFF) as u8);

                self.pc = addr;
                CYCLES_STACK_OP // Stack manipulation is slow
            }
            Instruction::RET => {
                // Pop PC from Stack
                let hi = bus.read_byte(self.sp) as u16;
                let lo = bus.read_byte(self.sp + 1) as u16;
                self.sp += 2;

                self.pc = (hi << 8) | lo;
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

                CYCLES_IRET // Popping multiple things takes time
            }
            Instruction::UNKNOWN(op) => {
                let pc = self.pc.wrapping_sub(2);
                println!("Unknown opcode: {:04X} at PC: {:04X}", op, pc);
                CYCLES_FETCH_DECODE // Minimum cycles for an unknown instruction (fetch + decode)
            }
        };

        self.cycles += cycles_taken;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruction::Instruction;

    fn setup_cpu_and_bus() -> (CPU, Bus) {
        (CPU::new(), Bus::new())
    }

    #[test]
    fn test_execute_nop() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.execute(Instruction::NOP, &mut bus);
        assert_eq!(cpu.cycles, 2);
    }

    #[test]
    fn test_execute_hlt() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.execute(Instruction::HLT, &mut bus);
        assert_eq!(cpu.is_halted, true);
        assert_eq!(cpu.cycles, 2);
    }

    #[test]
    fn test_execute_ldi() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.execute(Instruction::LDI(0, 0x42), &mut bus);
        assert_eq!(cpu.registers[0], 0x42);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_add() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 10;
        cpu.registers[2] = 20;
        cpu.execute(Instruction::ADD(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 30);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_sub() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 20;
        cpu.registers[2] = 10;
        cpu.execute(Instruction::SUB(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 10);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_or() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 0b1010;
        cpu.registers[2] = 0b0101;
        cpu.execute(Instruction::OR(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 0b1111);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_xor() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 0b1111;
        cpu.registers[2] = 0b0101;
        cpu.execute(Instruction::XOR(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 0b1010);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_shl() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 0b0001;
        cpu.registers[2] = 3;
        cpu.execute(Instruction::SHL(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 0b1000);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_shr() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 0b1000;
        cpu.registers[2] = 3;
        cpu.execute(Instruction::SHR(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 0b0001);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_cmp() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 10;
        cpu.registers[2] = 10;
        cpu.execute(Instruction::CMP(1, 2), &mut bus);
        assert!(cpu.flags.contains(StatusFlags::ZERO));
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_mul() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 10;
        cpu.registers[2] = 5;
        cpu.execute(Instruction::MUL(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 50);
        assert_eq!(cpu.cycles, 12);
    }

    #[test]
    fn test_execute_div() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 10;
        cpu.registers[2] = 2;
        cpu.execute(Instruction::DIV(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 5);
        assert_eq!(cpu.cycles, 16);
    }

    #[test]
    fn test_execute_ld() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        bus.write_byte(0x2000, 0x12);
        bus.write_byte(0x2001, 0x34);
        cpu.execute(Instruction::LD(1, 0x2000), &mut bus);
        assert_eq!(cpu.registers[1], 0x1234);
        assert_eq!(cpu.cycles, 6);
    }

    #[test]
    fn test_execute_st() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 0x5678;
        cpu.execute(Instruction::ST(0x2000, 1), &mut bus);
        assert_eq!(bus.read_byte(0x2000), 0x56);
        assert_eq!(bus.read_byte(0x2001), 0x78);
        assert_eq!(cpu.cycles, 6);
    }

    #[test]
    fn test_execute_ldr() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[2] = 0x2000;
        bus.write_byte(0x2000, 0xAB);
        cpu.execute(Instruction::LDR(1, 2), &mut bus);
        assert_eq!(cpu.registers[1], 0xAB);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_str() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.registers[1] = 0x2000;
        cpu.registers[2] = 0xCD;
        cpu.execute(Instruction::STR(1, 2), &mut bus);
        assert_eq!(bus.read_byte(0x2000), 0xCD);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_jmp() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.execute(Instruction::JMP(0x1000), &mut bus);
        assert_eq!(cpu.pc, 0x1000);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_jz_taken() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.flags.insert(StatusFlags::ZERO);
        cpu.execute(Instruction::JZ(0x1000), &mut bus);
        assert_eq!(cpu.pc, 0x1000);
        assert_eq!(cpu.cycles, 4);
    }

    #[test]
    fn test_execute_jz_not_taken() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.pc = 0x0100;
        cpu.flags.remove(StatusFlags::ZERO);
        cpu.execute(Instruction::JZ(0x1000), &mut bus);
        assert_eq!(cpu.pc, 0x0100);
        assert_eq!(cpu.cycles, 2);
    }

    #[test]
    fn test_execute_call() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.pc = 0x0100;
        cpu.sp = 0xFFFF;
        cpu.execute(Instruction::CALL(0x1000), &mut bus);
        assert_eq!(cpu.pc, 0x1000);
        assert_eq!(cpu.sp, 0xFFFD);
        assert_eq!(bus.read_byte(0xFFFD), 0x01);
        assert_eq!(bus.read_byte(0xFFFE), 0x00);
        assert_eq!(cpu.cycles, 8);
    }

    #[test]
    fn test_execute_ret() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.sp = 0xFFFD;
        bus.write_byte(0xFFFD, 0x01);
        bus.write_byte(0xFFFE, 0x00);
        cpu.execute(Instruction::RET, &mut bus);
        assert_eq!(cpu.pc, 0x0100);
        assert_eq!(cpu.sp, 0xFFFF);
        assert_eq!(cpu.cycles, 6);
    }

    #[test]
    fn test_execute_ei() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.interrupts_enabled = false;
        cpu.execute(Instruction::EI, &mut bus);
        assert_eq!(cpu.interrupts_enabled, true);
        assert_eq!(cpu.cycles, 2);
    }

    #[test]
    fn test_execute_di() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.interrupts_enabled = true;
        cpu.execute(Instruction::DI, &mut bus);
        assert_eq!(cpu.interrupts_enabled, false);
        assert_eq!(cpu.cycles, 2);
    }

    #[test]
    fn test_execute_iret() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.sp = 0xFFFB;

        // Push Flags (Zero flag set)
        bus.write_byte(0xFFFB, StatusFlags::ZERO.bits());
        bus.write_byte(0xFFFC, 0x00);

        // Push PC (0x0100)
        bus.write_byte(0xFFFD, 0x01);
        bus.write_byte(0xFFFE, 0x00);

        cpu.execute(Instruction::IRET, &mut bus);

        assert_eq!(cpu.flags, StatusFlags::ZERO);
        assert_eq!(cpu.pc, 0x0100);
        assert_eq!(cpu.sp, 0xFFFF);
        assert_eq!(cpu.interrupts_enabled, true);
        assert_eq!(cpu.cycles, 10);
    }

    #[test]
    fn test_execute_unknown() {
        let (mut cpu, mut bus) = setup_cpu_and_bus();
        cpu.pc = 2; // Set PC to > 1 so `self.pc - 2` doesn't underflow
        cpu.execute(Instruction::UNKNOWN(0xFFFF), &mut bus);
        assert_eq!(cpu.cycles, 2);
    }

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
