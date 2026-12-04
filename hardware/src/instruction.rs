use crate::alu::StatusFlags;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchCondition {
    Zero = 0x0,           // JZ / JE
    NotZero = 0x1,        // JNZ / JNE
    Carry = 0x2,          // JC / JULT
    NotCarry = 0x3,       // JNC / JUGE
    Sign = 0x4,           // JS
    NotSign = 0x5,        // JNS
    Overflow = 0x6,       // JO
    NotOverflow = 0x7,    // JNO
    Less = 0x8,           // JL  (signed <)
    LessOrEqual = 0x9,    // JLE (signed <=)
    Greater = 0xA,        // JG  (signed >)
    GreaterOrEqual = 0xB, // JGE (signed >=)
}

impl BranchCondition {
    pub fn from_nibble(nibble: u8) -> Option<Self> {
        match nibble {
            0x0 => Some(Self::Zero),
            0x1 => Some(Self::NotZero),
            0x2 => Some(Self::Carry),
            0x3 => Some(Self::NotCarry),
            0x4 => Some(Self::Sign),
            0x5 => Some(Self::NotSign),
            0x6 => Some(Self::Overflow),
            0x7 => Some(Self::NotOverflow),
            0x8 => Some(Self::Less),
            0x9 => Some(Self::LessOrEqual),
            0xA => Some(Self::Greater),
            0xB => Some(Self::GreaterOrEqual),
            _ => None,
        }
    }

    pub fn is_met(self, flags: StatusFlags) -> bool {
        let z = flags.contains(StatusFlags::ZERO);
        let c = flags.contains(StatusFlags::CARRY);
        let s = flags.contains(StatusFlags::SIGN);
        let o = flags.contains(StatusFlags::OVERFLOW);

        match self {
            Self::Zero => z,
            Self::NotZero => !z,
            Self::Carry => c,
            Self::NotCarry => !c,
            Self::Sign => s,
            Self::NotSign => !s,
            Self::Overflow => o,
            Self::NotOverflow => !o,
            Self::Less => s != o,
            Self::LessOrEqual => z || (s != o),
            Self::Greater => !z && (s == o),
            Self::GreaterOrEqual => s == o,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    // Control & Interrupts (16-bit)
    NOP,  // No Operation
    HLT,  // Halt Execution
    RET,  // Return from Subroutine
    EI,   // Enable Interrupts
    DI,   // Disable Interrupts
    IRET, // Interrupt Return (Restore Flags and PC from Stack)

    // Data Movement & Stack
    LDI(usize, u8),     // Load 8-bit Immediate zero-extended (Rd, Imm8)
    LDI16(usize, u16),  // Load 16-bit Immediate (Rd, Imm16) - 32-bit instruction
    MOV(usize, usize),  // Move Register to Register (Rd = Rs)
    PUSH(usize),        // Push Register to Stack (Rs)
    POP(usize),         // Pop from Stack to Register (Rd)

    // ALU Math/Logic (Register to Register: Rd, Rs)
    ADD(usize, usize),  // Add (Rd = Rd + Rs)
    SUB(usize, usize),  // Subtract (Rd = Rd - Rs)
    AND(usize, usize),  // Bitwise AND (Rd = Rd & Rs)
    OR(usize, usize),   // Bitwise OR (Rd = Rd | Rs)
    XOR(usize, usize),  // Bitwise XOR (Rd = Rd ^ Rs)
    NOT(usize),         // Bitwise NOT (Rd = !Rd)
    SHL(usize, usize),  // Shift Left Logical (Rd = Rd << (Rs & 0xF))
    SHR(usize, usize),  // Shift Right Logical (Rd = Rd >> (Rs & 0xF))
    CMP(usize, usize),  // Compare (sets flags from Rd - Rs)
    MUL(usize, usize),  // Multiply low 16-bit (Rd = Rd * Rs)
    DIV(usize, usize),  // Unsigned Divide (Rd = Rd / Rs)
    IDIV(usize, usize), // Signed Divide (Rd = (Rd as i16) / (Rs as i16))
    MOD(usize, usize),  // Unsigned Remainder (Rd = Rd % Rs)
    IMOD(usize, usize), // Signed Remainder (Rd = (Rd as i16) % (Rs as i16))

    // Direct Memory Instructions (32-bit: Opcode + 16-bit Immediate Address)
    LD(usize, u16),     // Load 16-bit Big-Endian from Addr16 to Rd
    ST(u16, usize),     // Store 16-bit Big-Endian from Rs to Addr16

    // Register Indirect Memory Instructions (16-bit)
    LDR(usize, usize),  // Load 8-bit byte from MEM8[Rs] to Rd
    STR(usize, usize),  // Store 8-bit byte from Rs to MEM8[Rd]
    LDW(usize, usize),  // Load 16-bit Big-Endian word from MEM16[Rs] to Rd
    STW(usize, usize),  // Store 16-bit Big-Endian word from Rs to MEM16[Rd]

    // Control Flow (32-bit: Opcode + 16-bit Immediate Address)
    JMP(u16),                     // Unconditional Jump (Addr16)
    JCC(BranchCondition, u16),    // Conditional Jump (Condition, Addr16)
    CALL(u16),                    // Call Subroutine (Addr16)

    UNKNOWN(u16), // Unknown Opcode
}

impl Instruction {
    pub fn decode(opcode: u16, next_word_fn: &mut dyn FnMut() -> u16) -> Instruction {
        let op = (opcode & 0xF000) >> 12; // Top 4 bits

        match op {
            0x0 => {
                let sub_op = (opcode & 0x0F00) >> 8;
                let rd = ((opcode & 0x00F0) >> 4) as usize;
                let rs = (opcode & 0x000F) as usize;

                match sub_op {
                    0x0 => match opcode {
                        0x0000 => Instruction::NOP,
                        0x0010 => Instruction::RET,
                        0x0011 => Instruction::EI,
                        0x0012 => Instruction::DI,
                        0x0013 => Instruction::IRET,
                        _ => Instruction::UNKNOWN(opcode),
                    },
                    0x1 if rs == 0 => {
                        let imm16 = next_word_fn();
                        Instruction::LDI16(rd, imm16)
                    }
                    0x2 => Instruction::MOV(rd, rs),
                    0x3 => Instruction::AND(rd, rs),
                    0x4 if rs == 0 => Instruction::NOT(rd),
                    0x5 if rs == 0 => Instruction::PUSH(rd),
                    0x6 if rs == 0 => Instruction::POP(rd),
                    0x7 => Instruction::IDIV(rd, rs),
                    0x8 => Instruction::MOD(rd, rs),
                    0x9 => Instruction::IMOD(rd, rs),
                    0xA => Instruction::LDR(rd, rs),
                    0xB => Instruction::STR(rd, rs),
                    0xC => Instruction::LDW(rd, rs),
                    0xD => Instruction::STW(rd, rs),
                    0xF if opcode == 0x0FFF => Instruction::HLT,
                    _ => Instruction::UNKNOWN(opcode),
                }
            }
            0x1 => {
                // LOAD IMMEDIATE 8-bit (LDI Rd, Imm8)
                let reg = ((opcode & 0x0F00) >> 8) as usize;
                let imm = (opcode & 0x00FF) as u8;
                Instruction::LDI(reg, imm)
            }
            0x2 => {
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::ADD(rd, rs)
            }
            0x3 => {
                let reg = ((opcode & 0x0F00) >> 8) as usize;
                let addr = next_word_fn();
                Instruction::LD(reg, addr)
            }
            0x4 => {
                let reg = ((opcode & 0x0F00) >> 8) as usize;
                let addr = next_word_fn();
                Instruction::ST(addr, reg)
            }
            0x5 => {
                let addr = next_word_fn();
                Instruction::JMP(addr)
            }
            0x6 => {
                let cond_nibble = ((opcode & 0x0F00) >> 8) as u8;
                if let Some(cond) = BranchCondition::from_nibble(cond_nibble) {
                    let addr = next_word_fn();
                    Instruction::JCC(cond, addr)
                } else {
                    Instruction::UNKNOWN(opcode)
                }
            }
            0x7 => {
                let addr = next_word_fn();
                Instruction::CALL(addr)
            }
            0x8 => {
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::SUB(rd, rs)
            }
            0x9 => {
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::OR(rd, rs)
            }
            0xA => {
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::XOR(rd, rs)
            }
            0xB => {
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::SHL(rd, rs)
            }
            0xC => {
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::SHR(rd, rs)
            }
            0xD => {
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::CMP(rd, rs)
            }
            0xE => {
                let rd = ((opcode & 0x0F00) >> 8) as usize;
                let rs = ((opcode & 0x00F0) >> 4) as usize;
                Instruction::MUL(rd, rs)
            }
            0xF => {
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
    fn test_decode_ldi_and_ldi16() {
        let mut dw = || dummy_next_word();
        assert_eq!(Instruction::decode(0x1A42, &mut dw), Instruction::LDI(10, 0x42));
        assert_eq!(Instruction::decode(0x10FF, &mut dw), Instruction::LDI(0, 0xFF));

        let mut calls = 0;
        assert_eq!(
            Instruction::decode(0x01B0, &mut || {
                calls += 1;
                0xDEAD
            }),
            Instruction::LDI16(11, 0xDEAD)
        );
        assert_eq!(calls, 1);
    }

    #[test]
    fn test_decode_rev2_extended_ops() {
        let mut dw = || dummy_next_word();
        assert_eq!(Instruction::decode(0x0234, &mut dw), Instruction::MOV(3, 4));
        assert_eq!(Instruction::decode(0x0356, &mut dw), Instruction::AND(5, 6));
        assert_eq!(Instruction::decode(0x0470, &mut dw), Instruction::NOT(7));
        assert_eq!(Instruction::decode(0x0580, &mut dw), Instruction::PUSH(8));
        assert_eq!(Instruction::decode(0x0690, &mut dw), Instruction::POP(9));
        assert_eq!(Instruction::decode(0x07AB, &mut dw), Instruction::IDIV(10, 11));
        assert_eq!(Instruction::decode(0x08CD, &mut dw), Instruction::MOD(12, 13));
        assert_eq!(Instruction::decode(0x09EF, &mut dw), Instruction::IMOD(14, 15));
        assert_eq!(Instruction::decode(0x0A56, &mut dw), Instruction::LDR(5, 6));
        assert_eq!(Instruction::decode(0x0B78, &mut dw), Instruction::STR(7, 8));
        assert_eq!(Instruction::decode(0x0C12, &mut dw), Instruction::LDW(1, 2));
        assert_eq!(Instruction::decode(0x0D34, &mut dw), Instruction::STW(3, 4));
    }

    #[test]
    fn test_decode_alu() {
        let mut dw = || dummy_next_word();
        assert_eq!(Instruction::decode(0x2340, &mut dw), Instruction::ADD(3, 4));
        assert_eq!(Instruction::decode(0x8560, &mut dw), Instruction::SUB(5, 6));
        assert_eq!(Instruction::decode(0x9780, &mut dw), Instruction::OR(7, 8));
        assert_eq!(Instruction::decode(0xA9A0, &mut dw), Instruction::XOR(9, 10));
        assert_eq!(Instruction::decode(0xBBC0, &mut dw), Instruction::SHL(11, 12));
        assert_eq!(Instruction::decode(0xCDE0, &mut dw), Instruction::SHR(13, 14));
        assert_eq!(Instruction::decode(0xDF00, &mut dw), Instruction::CMP(15, 0));
        assert_eq!(Instruction::decode(0xE120, &mut dw), Instruction::MUL(1, 2));
        assert_eq!(Instruction::decode(0xF340, &mut dw), Instruction::DIV(3, 4));
    }

    #[test]
    fn test_decode_32bit_and_jcc() {
        let mut calls = 0;
        assert_eq!(
            Instruction::decode(0x3200, &mut || {
                calls += 1;
                0xABCD
            }),
            Instruction::LD(2, 0xABCD)
        );
        assert_eq!(calls, 1);

        let mut calls = 0;
        assert_eq!(
            Instruction::decode(0x4500, &mut || {
                calls += 1;
                0xABCD
            }),
            Instruction::ST(0xABCD, 5)
        );
        assert_eq!(calls, 1);

        let mut calls = 0;
        assert_eq!(
            Instruction::decode(0x5000, &mut || {
                calls += 1;
                0xABCD
            }),
            Instruction::JMP(0xABCD)
        );
        assert_eq!(calls, 1);

        // JZ (0x6000), JNZ (0x6100), JL (0x6800), JG (0x6A00)
        assert_eq!(
            Instruction::decode(0x6000, &mut || 0x1234),
            Instruction::JCC(BranchCondition::Zero, 0x1234)
        );
        assert_eq!(
            Instruction::decode(0x6100, &mut || 0x1234),
            Instruction::JCC(BranchCondition::NotZero, 0x1234)
        );
        assert_eq!(
            Instruction::decode(0x6800, &mut || 0x1234),
            Instruction::JCC(BranchCondition::Less, 0x1234)
        );
        assert_eq!(
            Instruction::decode(0x6A00, &mut || 0x1234),
            Instruction::JCC(BranchCondition::Greater, 0x1234)
        );

        let mut calls = 0;
        assert_eq!(
            Instruction::decode(0x7000, &mut || {
                calls += 1;
                0xABCD
            }),
            Instruction::CALL(0xABCD)
        );
        assert_eq!(calls, 1);
    }

    #[test]
    fn test_decode_unknown() {
        let mut dw = || dummy_next_word();
        assert_eq!(Instruction::decode(0x00A0, &mut dw), Instruction::UNKNOWN(0x00A0));
        assert_eq!(Instruction::decode(0x0114, &mut dw), Instruction::UNKNOWN(0x0114));
        assert_eq!(Instruction::decode(0x0E00, &mut dw), Instruction::UNKNOWN(0x0E00));
        assert_eq!(Instruction::decode(0x0F00, &mut dw), Instruction::UNKNOWN(0x0F00));
        assert_eq!(Instruction::decode(0x6C00, &mut dw), Instruction::UNKNOWN(0x6C00));
    }
}
