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
