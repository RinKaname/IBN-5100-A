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

impl Instruction {
    pub fn decode(opcode: u16, next_word_fn: &mut dyn FnMut() -> u16) -> Instruction {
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
                let reg = ((opcode & 0x0F00) >> 8) as usize;
                let imm = (opcode & 0x00FF) as u8;
                Instruction::LDI(reg, imm)
            }
            0x2 => {
                // ADD (ADD Rd, Rs)
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::ADD(rd, rs)
            }
            0x3 => {
                // LOAD FROM ADDRESS (LD R, Addr16) - 32-bit instruction
                let reg = ((opcode & 0x0F00) >> 8) as usize;
                let addr = next_word_fn(); // Fetch next 16-bit word as immediate address
                Instruction::LD(reg, addr)
            }
            0x4 => {
                // STORE TO ADDRESS (ST Addr16, R) - 32-bit instruction
                let reg = ((opcode & 0x0F00) >> 8) as usize;
                let addr = next_word_fn(); // Fetch next 16-bit word as immediate address
                Instruction::ST(addr, reg)
            }
            0x5 => {
                // JUMP UNCONDITIONAL (JMP Addr16) - 32-bit instruction
                let addr = next_word_fn();
                Instruction::JMP(addr)
            }
            0x6 => {
                // JUMP IF ZERO (JZ Addr16) - 32-bit instruction
                let addr = next_word_fn();
                Instruction::JZ(addr)
            }
            0x7 => {
                // CALL SUBROUTINE (CALL Addr16) - 32-bit instruction
                let addr = next_word_fn();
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
}

#[cfg(test)]
mod tests {
    use super::*;

    // A dummy next_word function for testing instructions that don't need it
    fn dummy_next_word() -> u16 {
        panic!("next_word_fn should not be called for 16-bit instructions");
    }

    #[test]
    fn test_decode_basic_16bit() {
        let mut dw = || dummy_next_word();
        assert_eq!(Instruction::decode(0x0000, &mut dw), Instruction::NOP);
        assert_eq!(Instruction::decode(0x0FFF, &mut dw), Instruction::HLT);
        assert_eq!(Instruction::decode(0x0010, &mut dw), Instruction::RET);
        assert_eq!(Instruction::decode(0x0011, &mut dw), Instruction::EI);
        assert_eq!(Instruction::decode(0x0012, &mut dw), Instruction::DI);
        assert_eq!(Instruction::decode(0x0013, &mut dw), Instruction::IRET);
    }

    #[test]
    fn test_decode_ldi() {
        let mut dw = || dummy_next_word();
        // LDI: 0x1RII where R is reg and II is imm8
        // 0x1A42 -> R=10, Imm=0x42
        assert_eq!(Instruction::decode(0x1A42, &mut dw), Instruction::LDI(10, 0x42));
        assert_eq!(Instruction::decode(0x10FF, &mut dw), Instruction::LDI(0, 0xFF));
    }

    #[test]
    fn test_decode_alu() {
        let mut dw = || dummy_next_word();
        // ALU ops: Opcode | Rd | Rs | ...
        // ADD: 0x2
        assert_eq!(Instruction::decode(0x2340, &mut dw), Instruction::ADD(3, 4));
        // SUB: 0x8
        assert_eq!(Instruction::decode(0x8560, &mut dw), Instruction::SUB(5, 6));
        // OR: 0x9
        assert_eq!(Instruction::decode(0x9780, &mut dw), Instruction::OR(7, 8));
        // XOR: 0xA
        assert_eq!(Instruction::decode(0xA9A0, &mut dw), Instruction::XOR(9, 10));
        // SHL: 0xB
        assert_eq!(Instruction::decode(0xBBC0, &mut dw), Instruction::SHL(11, 12));
        // SHR: 0xC
        assert_eq!(Instruction::decode(0xCDE0, &mut dw), Instruction::SHR(13, 14));
        // CMP: 0xD
        assert_eq!(Instruction::decode(0xDF00, &mut dw), Instruction::CMP(15, 0));
        // MUL: 0xE
        assert_eq!(Instruction::decode(0xE120, &mut dw), Instruction::MUL(1, 2));
        // DIV: 0xF
        assert_eq!(Instruction::decode(0xF340, &mut dw), Instruction::DIV(3, 4));
    }

    #[test]
    fn test_decode_ldr_str() {
        let mut dw = || dummy_next_word();
        // LDR: 0x0A__ -> 0000 1010 DDDD SSSS
        assert_eq!(Instruction::decode(0x0A56, &mut dw), Instruction::LDR(5, 6));
        // STR: 0x0B__ -> 0000 1011 DDDD SSSS
        assert_eq!(Instruction::decode(0x0B78, &mut dw), Instruction::STR(7, 8));
    }

    #[test]
    fn test_decode_32bit() {
        // For 32-bit instructions, next_word_fn should be called exactly once

        // LD: 0x3
        let mut calls = 0;
        assert_eq!(Instruction::decode(0x3200, &mut || { calls += 1; 0xABCD }), Instruction::LD(2, 0xABCD));
        assert_eq!(calls, 1);

        // ST: 0x4
        let mut calls = 0;
        assert_eq!(Instruction::decode(0x4500, &mut || { calls += 1; 0xABCD }), Instruction::ST(0xABCD, 5));
        assert_eq!(calls, 1);

        // JMP: 0x5
        let mut calls = 0;
        assert_eq!(Instruction::decode(0x5000, &mut || { calls += 1; 0xABCD }), Instruction::JMP(0xABCD));
        assert_eq!(calls, 1);

        // JZ: 0x6
        let mut calls = 0;
        assert_eq!(Instruction::decode(0x6000, &mut || { calls += 1; 0xABCD }), Instruction::JZ(0xABCD));
        assert_eq!(calls, 1);

        // CALL: 0x7
        let mut calls = 0;
        assert_eq!(Instruction::decode(0x7000, &mut || { calls += 1; 0xABCD }), Instruction::CALL(0xABCD));
        assert_eq!(calls, 1);
    }

    #[test]
    fn test_decode_unknown() {
        let mut dw = || dummy_next_word();
        // Unknown sub-op for 0x0
        assert_eq!(Instruction::decode(0x0C00, &mut dw), Instruction::UNKNOWN(0x0C00));
        assert_eq!(Instruction::decode(0x0114, &mut dw), Instruction::UNKNOWN(0x0114));

        // Unknown top-level opcode (none of 0x0..=0xF match anything else since it's an exhaustive enum for op 4 bits,
        // but any other pattern that might sneak through or future expansion)
        // Note: op is 4 bits, so 0x0 to 0xF covers all possibilities.
        // We test any opcode that falls into the catch-all `_ => Instruction::UNKNOWN(opcode)` in the 0x0 match branch.
        assert_eq!(Instruction::decode(0x00A0, &mut dw), Instruction::UNKNOWN(0x00A0));
        assert_eq!(Instruction::decode(0x0F00, &mut dw), Instruction::UNKNOWN(0x0F00));
    }
}
