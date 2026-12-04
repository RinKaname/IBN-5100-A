use std::collections::HashMap;

fn strip_comment(line: &str) -> &str {
    // Strip ';' comments while ignoring ';' inside single-quoted char literals or double-quoted strings
    let bytes = line.as_bytes();
    let mut in_char = false;
    let mut in_str = false;
    for i in 0..bytes.len() {
        if bytes[i] == b'"' && !in_char {
            in_str = !in_str;
        } else if bytes[i] == b'\'' && !in_str {
            in_char = !in_char;
        } else if bytes[i] == b';' && !in_char && !in_str {
            return &line[..i];
        }
    }
    line
}

fn tokenize(clean_line: &str) -> Vec<&str> {
    // Tokenize on whitespace and commas, keeping single-quoted literals like ' ' or ',' intact
    let mut tokens = Vec::new();
    let bytes = clean_line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        if bytes[i] == b'\'' {
            i += 1;
            if i < bytes.len() {
                i += 1; // character inside quotes
            }
            if i < bytes.len() && bytes[i] == b'\'' {
                i += 1;
            }
        } else {
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b',' {
                i += 1;
            }
        }
        tokens.push(&clean_line[start..i]);
    }
    tokens
}

fn parse_reg(s: &str, line_number: usize) -> Result<u16, String> {
    if let Some(rest) = s.strip_prefix('R').or_else(|| s.strip_prefix('r')) {
        let reg = rest
            .parse::<u16>()
            .map_err(|_| format!("Line {}: Invalid register format '{}'", line_number, s))?;
        if reg > 15 {
            return Err(format!(
                "Line {}: Register '{}' out of range (valid: R0-R15)",
                line_number, s
            ));
        }
        Ok(reg)
    } else {
        Err(format!(
            "Line {}: Expected register (e.g., R0), got '{}'",
            line_number, s
        ))
    }
}

fn parse_number(s: &str) -> Result<u16, ()> {
    // Character literal like 'A' or ' '
    if s.len() == 3 && s.starts_with('\'') && s.ends_with('\'') {
        return Ok(s.as_bytes()[1] as u16);
    }
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return u16::from_str_radix(hex, 16).map_err(|_| ());
    }
    if s.starts_with('-') {
        return s.parse::<i16>().map(|v| v as u16).map_err(|_| ());
    }
    s.parse::<u16>().map_err(|_| ())
}

fn parse_imm(
    s: &str,
    is_16bit: bool,
    labels: &HashMap<String, u16>,
    line_number: usize,
) -> Result<u16, String> {
    if let Some(&addr) = labels.get(s) {
        if !is_16bit && addr > 0xFF {
            return Err(format!(
                "Line {}: Label '{}' (0x{:04X}) too large for 8-bit immediate",
                line_number, s, addr
            ));
        }
        return Ok(addr);
    }

    let val = parse_number(s).map_err(|_| {
        format!(
            "Line {}: Invalid number or unresolved label '{}'",
            line_number, s
        )
    })?;

    if !is_16bit && val > 0xFF {
        return Err(format!(
            "Line {}: Immediate value '{}' too large for 8-bit",
            line_number, s
        ));
    }

    Ok(val)
}

fn branch_condition_nibble(mnemonic: &str) -> Option<u16> {
    match mnemonic {
        "JZ" | "JE" => Some(0x0),
        "JNZ" | "JNE" => Some(0x1),
        "JC" | "JULT" => Some(0x2),
        "JNC" | "JUGE" => Some(0x3),
        "JS" => Some(0x4),
        "JNS" => Some(0x5),
        "JO" => Some(0x6),
        "JNO" => Some(0x7),
        "JL" => Some(0x8),
        "JLE" => Some(0x9),
        "JG" => Some(0xA),
        "JGE" => Some(0xB),
        _ => None,
    }
}

fn instruction_size(mnemonic: &str) -> Option<u16> {
    match mnemonic {
        "NOP" | "HLT" | "RET" | "EI" | "DI" | "IRET" | "LDI" | "MOV" | "AND" | "NOT" | "PUSH"
        | "POP" | "ADD" | "SUB" | "OR" | "XOR" | "SHL" | "SHR" | "CMP" | "MUL" | "DIV" | "IDIV"
        | "MOD" | "IMOD" | "LDR" | "STR" | "LDW" | "STW" => Some(2),

        "LDI16" | "LD" | "ST" | "JMP" | "CALL" => Some(4),
        m if branch_condition_nibble(m).is_some() => Some(4),
        _ => None,
    }
}

fn require_args(parts: &[&str], expected: usize, line_number: usize) -> Result<(), String> {
    if parts.len() != expected {
        return Err(format!(
            "Line {}: '{}' expects {} operand(s), got {}",
            line_number,
            parts[0],
            expected - 1,
            parts.len().saturating_sub(1)
        ));
    }
    Ok(())
}

/// Parse an `.ASCIZ "..."` string literal, returning its bytes + null terminator,
/// padded with an extra 0x00 if needed so the following instruction stays 2-byte aligned.
fn parse_asciz(clean_line: &str, line_number: usize) -> Result<Vec<u8>, String> {
    let first_quote = clean_line.find('"').ok_or_else(|| {
        format!("Line {}: .ASCIZ expects a quoted string literal", line_number)
    })?;
    let last_quote = clean_line.rfind('"').unwrap();
    if last_quote <= first_quote {
        return Err(format!(
            "Line {}: Unterminated string literal in .ASCIZ",
            line_number
        ));
    }
    let content = &clean_line[first_quote + 1..last_quote];
    let mut bytes: Vec<u8> = content.as_bytes().to_vec();
    bytes.push(0); // Null terminator
    if bytes.len() % 2 != 0 {
        bytes.push(0); // Pad to 16-bit alignment
    }
    Ok(bytes)
}

/// Parse `.DB` operands (8-bit numbers, char literals, or quoted strings).
fn parse_db(clean_line: &str, line_number: usize) -> Result<Vec<u8>, String> {
    let rest = clean_line
        .split_once(char::is_whitespace)
        .map(|(_, r)| r.trim())
        .unwrap_or("");
    if rest.is_empty() {
        return Err(format!("Line {}: .DB expects at least one operand", line_number));
    }

    let mut out = Vec::new();
    let bytes = rest.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }

        if bytes[i] == b'"' {
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            if i >= bytes.len() {
                return Err(format!("Line {}: Unterminated string in .DB", line_number));
            }
            out.extend_from_slice(&bytes[start..i]);
            i += 1; // Consume closing '"'
        } else if bytes[i] == b'\'' {
            if i + 2 >= bytes.len() || bytes[i + 2] != b'\'' {
                return Err(format!("Line {}: Invalid char literal in .DB", line_number));
            }
            out.push(bytes[i + 1]);
            i += 3;
        } else {
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b',' {
                i += 1;
            }
            let tok = &rest[start..i];
            let val = parse_number(tok)
                .map_err(|_| format!("Line {}: Invalid byte value '{}' in .DB", line_number, tok))?;
            if val > 0xFF {
                return Err(format!(
                    "Line {}: Value '{}' out of 8-bit range for .DB",
                    line_number, tok
                ));
            }
            out.push(val as u8);
        }
    }

    if out.is_empty() {
        return Err(format!("Line {}: .DB expects at least one operand", line_number));
    }
    Ok(out)
}

/// Assemble IBN-5100-A Rev 2.0 assembly source into Big-Endian machine code bytes.
pub fn assemble(source_code: &str) -> Result<Vec<u8>, String> {
    // --- Pass 1: Resolve Labels and Calculate Addresses ---
    let mut labels: HashMap<String, u16> = HashMap::new();
    let mut current_address: u16 = 0;
    let mut emitted_any = false;

    for (idx, line) in source_code.lines().enumerate() {
        let line_number = idx + 1;
        let mut clean_line = strip_comment(line).trim();
        if clean_line.is_empty() {
            continue;
        }

        // Handle label declarations (standalone or inline with an instruction)
        if let Some(colon_idx) = clean_line.find(':') {
            // Ensure ':' isn't inside a char literal like ':'
            let prefix = clean_line[..colon_idx].trim();
            if !prefix.starts_with('\'') && !prefix.contains(char::is_whitespace) {
                if labels.contains_key(prefix) {
                    return Err(format!("Line {}: Duplicate label '{}'", line_number, prefix));
                }
                labels.insert(prefix.to_string(), current_address);
                clean_line = clean_line[colon_idx + 1..].trim();
                if clean_line.is_empty() {
                    continue;
                }
            }
        }

        let parts = tokenize(clean_line);
        if parts.is_empty() {
            continue;
        }
        let mnemonic = parts[0].to_uppercase();

        if mnemonic == ".ORG" {
            require_args(&parts, 2, line_number)?;
            let target = parse_number(parts[1]).map_err(|_| {
                format!("Line {}: Invalid .ORG address '{}'", line_number, parts[1])
            })?;
            if emitted_any && target < current_address {
                return Err(format!(
                    "Line {}: .ORG 0x{:04X} moves backwards from 0x{:04X}",
                    line_number, target, current_address
                ));
            }
            current_address = target;
            continue;
        }

        if mnemonic == ".ASCIZ" {
            let bytes = parse_asciz(clean_line, line_number)?;
            current_address = current_address
                .checked_add(bytes.len() as u16)
                .ok_or_else(|| format!("Line {}: Address space overflow past 0xFFFF", line_number))?;
            emitted_any = true;
            continue;
        }

        if mnemonic == ".DB" {
            let bytes = parse_db(clean_line, line_number)?;
            current_address = current_address
                .checked_add(bytes.len() as u16)
                .ok_or_else(|| format!("Line {}: Address space overflow past 0xFFFF", line_number))?;
            emitted_any = true;
            continue;
        }

        if mnemonic == ".DW" {
            if parts.len() < 2 {
                return Err(format!("Line {}: .DW expects at least one operand", line_number));
            }
            let byte_len = ((parts.len() - 1) * 2) as u16;
            current_address = current_address
                .checked_add(byte_len)
                .ok_or_else(|| format!("Line {}: Address space overflow past 0xFFFF", line_number))?;
            emitted_any = true;
            continue;
        }

        if mnemonic == ".ALIGN" {
            let align = if parts.len() == 1 {
                2u16
            } else {
                require_args(&parts, 2, line_number)?;
                parse_number(parts[1]).map_err(|_| {
                    format!("Line {}: Invalid .ALIGN value '{}'", line_number, parts[1])
                })?
            };
            if align == 0 {
                return Err(format!("Line {}: .ALIGN cannot be 0", line_number));
            }
            let rem = current_address % align;
            if rem != 0 {
                let pad = align - rem;
                current_address = current_address
                    .checked_add(pad)
                    .ok_or_else(|| format!("Line {}: Address space overflow past 0xFFFF", line_number))?;
                emitted_any = true;
            }
            continue;
        }

        if current_address % 2 != 0 {
            return Err(format!(
                "Line {}: Instruction '{}' at odd address 0x{:04X} (add .ALIGN 2 after odd-length .DB)",
                line_number, parts[0], current_address
            ));
        }

        let size = instruction_size(&mnemonic).ok_or_else(|| {
            format!("Line {}: Unknown mnemonic '{}'", line_number, parts[0])
        })?;
        current_address = current_address
            .checked_add(size)
            .ok_or_else(|| format!("Line {}: Address space overflow past 0xFFFF", line_number))?;
        emitted_any = true;
    }

    // --- Pass 2: Generate Machine Code ---
    let mut binary_output: Vec<u8> = Vec::new();
    let mut current_address: u16 = 0;
    let mut emitted_any = false;

    for (idx, line) in source_code.lines().enumerate() {
        let line_number = idx + 1;
        let mut clean_line = strip_comment(line).trim();
        if clean_line.is_empty() {
            continue;
        }

        if let Some(colon_idx) = clean_line.find(':') {
            let prefix = clean_line[..colon_idx].trim();
            if !prefix.starts_with('\'') && !prefix.contains(char::is_whitespace) {
                clean_line = clean_line[colon_idx + 1..].trim();
                if clean_line.is_empty() {
                    continue;
                }
            }
        }

        let parts = tokenize(clean_line);
        if parts.is_empty() {
            continue;
        }
        let mnemonic = parts[0].to_uppercase();

        if mnemonic == ".ORG" {
            let target = parse_number(parts[1]).map_err(|_| {
                format!("Line {}: Invalid .ORG address '{}'", line_number, parts[1])
            })?;
            if emitted_any {
                let pad = (target - current_address) as usize;
                binary_output.extend(std::iter::repeat_n(0u8, pad));
            }
            current_address = target;
            continue;
        }

        if mnemonic == ".ASCIZ" {
            let bytes = parse_asciz(clean_line, line_number)?;
            let len = bytes.len() as u16;
            binary_output.extend_from_slice(&bytes);
            current_address = current_address.wrapping_add(len);
            emitted_any = true;
            continue;
        }

        if mnemonic == ".DB" {
            let bytes = parse_db(clean_line, line_number)?;
            let len = bytes.len() as u16;
            binary_output.extend_from_slice(&bytes);
            current_address = current_address.wrapping_add(len);
            emitted_any = true;
            continue;
        }

        if mnemonic == ".DW" {
            for &operand in &parts[1..] {
                let word = parse_imm(operand, true, &labels, line_number)?;
                binary_output.push((word >> 8) as u8);
                binary_output.push((word & 0xFF) as u8);
                current_address = current_address.wrapping_add(2);
            }
            emitted_any = true;
            continue;
        }

        if mnemonic == ".ALIGN" {
            let align = if parts.len() == 1 {
                2u16
            } else {
                parse_number(parts[1]).unwrap()
            };
            let rem = current_address % align;
            if rem != 0 {
                let pad = align - rem;
                binary_output.extend(std::iter::repeat_n(0u8, pad as usize));
                current_address = current_address.wrapping_add(pad);
                emitted_any = true;
            }
            continue;
        }

        let emit_u16 = |buf: &mut Vec<u8>, word: u16| {
            buf.push((word >> 8) as u8);
            buf.push((word & 0xFF) as u8);
        };

        match mnemonic.as_str() {
            // Control & Interrupts (16-bit)
            "NOP" => {
                require_args(&parts, 1, line_number)?;
                emit_u16(&mut binary_output, 0x0000);
            }
            "HLT" => {
                require_args(&parts, 1, line_number)?;
                emit_u16(&mut binary_output, 0x0FFF);
            }
            "RET" => {
                require_args(&parts, 1, line_number)?;
                emit_u16(&mut binary_output, 0x0010);
            }
            "EI" => {
                require_args(&parts, 1, line_number)?;
                emit_u16(&mut binary_output, 0x0011);
            }
            "DI" => {
                require_args(&parts, 1, line_number)?;
                emit_u16(&mut binary_output, 0x0012);
            }
            "IRET" => {
                require_args(&parts, 1, line_number)?;
                emit_u16(&mut binary_output, 0x0013);
            }

            // LDI Rd, Imm8 (16-bit)
            "LDI" => {
                require_args(&parts, 3, line_number)?;
                let r = parse_reg(parts[1], line_number)?;
                let imm = parse_imm(parts[2], false, &labels, line_number)?;
                emit_u16(&mut binary_output, 0x1000 | (r << 8) | imm);
            }

            // LDI16 Rd, Imm16 (32-bit)
            "LDI16" => {
                require_args(&parts, 3, line_number)?;
                let r = parse_reg(parts[1], line_number)?;
                let imm16 = parse_imm(parts[2], true, &labels, line_number)?;
                emit_u16(&mut binary_output, 0x0100 | (r << 4));
                emit_u16(&mut binary_output, imm16);
            }

            // Single-register 0x0___ instructions
            "NOT" | "PUSH" | "POP" => {
                require_args(&parts, 2, line_number)?;
                let r = parse_reg(parts[1], line_number)?;
                let sub = match mnemonic.as_str() {
                    "NOT" => 0x0400,
                    "PUSH" => 0x0500,
                    "POP" => 0x0600,
                    _ => unreachable!(),
                };
                emit_u16(&mut binary_output, sub | (r << 4));
            }

            // Extended two-register 0x0___ instructions: 0000 SSSS DDDD RRRR
            "MOV" | "AND" | "IDIV" | "MOD" | "IMOD" | "LDR" | "STR" | "LDW" | "STW" => {
                require_args(&parts, 3, line_number)?;
                let rd = parse_reg(parts[1], line_number)?;
                let rs = parse_reg(parts[2], line_number)?;
                let sub = match mnemonic.as_str() {
                    "MOV" => 0x0200,
                    "AND" => 0x0300,
                    "IDIV" => 0x0700,
                    "MOD" => 0x0800,
                    "IMOD" => 0x0900,
                    "LDR" => 0x0A00,
                    "STR" => 0x0B00,
                    "LDW" => 0x0C00,
                    "STW" => 0x0D00,
                    _ => unreachable!(),
                };
                emit_u16(&mut binary_output, sub | (rd << 4) | rs);
            }

            // Standard two-register ALU instructions: OOOO DDDD SSSS 0000
            "ADD" | "SUB" | "OR" | "XOR" | "SHL" | "SHR" | "CMP" | "MUL" | "DIV" => {
                require_args(&parts, 3, line_number)?;
                let rd = parse_reg(parts[1], line_number)?;
                let rs = parse_reg(parts[2], line_number)?;
                let op_prefix = match mnemonic.as_str() {
                    "ADD" => 0x2000,
                    "SUB" => 0x8000,
                    "OR" => 0x9000,
                    "XOR" => 0xA000,
                    "SHL" => 0xB000,
                    "SHR" => 0xC000,
                    "CMP" => 0xD000,
                    "MUL" => 0xE000,
                    "DIV" => 0xF000,
                    _ => unreachable!(),
                };
                emit_u16(&mut binary_output, op_prefix | (rd << 8) | (rs << 4));
            }

            // Direct Memory (32-bit)
            "LD" => {
                require_args(&parts, 3, line_number)?;
                let r = parse_reg(parts[1], line_number)?;
                let addr = parse_imm(parts[2], true, &labels, line_number)?;
                emit_u16(&mut binary_output, 0x3000 | (r << 8));
                emit_u16(&mut binary_output, addr);
            }
            "ST" => {
                require_args(&parts, 3, line_number)?;
                let addr = parse_imm(parts[1], true, &labels, line_number)?;
                let r = parse_reg(parts[2], line_number)?;
                emit_u16(&mut binary_output, 0x4000 | (r << 8));
                emit_u16(&mut binary_output, addr);
            }

            // Control Flow (32-bit)
            "JMP" => {
                require_args(&parts, 2, line_number)?;
                let addr = parse_imm(parts[1], true, &labels, line_number)?;
                emit_u16(&mut binary_output, 0x5000);
                emit_u16(&mut binary_output, addr);
            }
            "CALL" => {
                require_args(&parts, 2, line_number)?;
                let addr = parse_imm(parts[1], true, &labels, line_number)?;
                emit_u16(&mut binary_output, 0x7000);
                emit_u16(&mut binary_output, addr);
            }
            m if branch_condition_nibble(m).is_some() => {
                require_args(&parts, 2, line_number)?;
                let cond = branch_condition_nibble(m).unwrap();
                let addr = parse_imm(parts[1], true, &labels, line_number)?;
                emit_u16(&mut binary_output, 0x6000 | (cond << 8));
                emit_u16(&mut binary_output, addr);
            }

            _ => {
                return Err(format!("Line {}: Unknown mnemonic '{}'", line_number, parts[0]));
            }
        }

        current_address = current_address.wrapping_add(instruction_size(&mnemonic).unwrap());
        emitted_any = true;
    }

    Ok(binary_output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motherboard::Motherboard;

    #[test]
    fn test_assemble_rev2_instructions_and_run_in_bank0() {
        // Executive ROS at 0x0000: select Bank 0 and jump to 0x8000
        let exec_asm = r#"
            LDI R0, 0
            ST 0x1000, R0
            JMP 0x8000
        "#;

        // Language ROS (Bank 0) at 0x8000: test LDI16, MOV, AND, PUSH/POP, IDIV, JG, LDW/STW
        let bank0_asm = r#"
            .ORG 0x8000
            START:
                LDI16 R0, -20
                LDI R1, 4
                IDIV R0, R1      ; R0 = -5 (0xFFFB)
                PUSH R0
                POP R2           ; R2 = -5
                LDI R3, 3
                CMP R2, R3       ; -5 < 3
                JL WAS_LESS
                LDI R0, 0
                HLT
            WAS_LESS:
                LDI16 R4, 0x2800
                LDI16 R5, 0xCAFE
                STW R4, R5
                LDW R6, R4       ; R6 = 0xCAFE
                LDI16 R7, 0x00FF
                AND R6, R7       ; R6 = 0x00FE
                MOV R0, R6       ; R0 = 0x00FE
                HLT
        "#;

        let exec_bin = assemble(exec_asm).expect("exec_asm failed");
        let bank0_bin = assemble(bank0_asm).expect("bank0_asm failed");

        let mut mb = Motherboard::new();
        mb.bus.load_executive_rom(&exec_bin).unwrap();
        mb.bus.load_rom_bank(0, &bank0_bin).unwrap();

        for _ in 0..100 {
            if mb.cpu.is_halted {
                break;
            }
            mb.step();
        }

        assert!(mb.cpu.is_halted);
        assert_eq!(mb.cpu.registers[0], 0x00FE);
    }

    #[test]
    fn test_org_padding_for_timer_isr() {
        let asm = r#"
            START:
                JMP MAIN
            .ORG 0x0010
            ISR:
                IRET
            MAIN:
                HLT
        "#;
        let bin = assemble(asm).unwrap();
        // JMP is 4 bytes, padded with 12 zero bytes to 0x0010, then IRET (0x0013) at bytes 16..18
        assert_eq!(bin[16], 0x00);
        assert_eq!(bin[17], 0x13);
    }

    #[test]
    fn test_duplicate_label_rejected() {
        let asm = "FOO:\nNOP\nFOO:\nHLT\n";
        assert!(assemble(asm).is_err());
    }

    #[test]
    fn test_char_literal_and_invalid_reg_rejected() {
        let bin = assemble("LDI R0, ' '\nHLT\n").unwrap();
        assert_eq!(&bin[0..2], &[0x10, 32]);

        assert!(assemble("LDI R16, 1\n").is_err());
    }

    #[test]
    fn test_db_dw_and_align_directives() {
        let asm = r#"
            .ORG 0x0000
            START:
                LDI16 R1, BYTE_TBL
                LDR R0, R1           ; R0 = 0x12
                LDI16 R2, WORD_TBL
                LDW R3, R2           ; R3 = 0xBEEF
                LDI R4, 2
                ADD R2, R4
                LDW R5, R2           ; R5 = address of START (0x0000)
                HLT

            BYTE_TBL:
                .DB 0x12, 'A', "HI"
            ODD_BYTE:
                .DB 0xFF
                .ALIGN 2
            WORD_TBL:
                .DW 0xBEEF, START, -1
        "#;

        let bin = assemble(asm).expect("DB/DW/ALIGN failed to assemble");
        let mut mb = Motherboard::new();
        mb.bus.load_executive_rom(&bin).unwrap();
        for _ in 0..50 {
            if mb.cpu.is_halted {
                break;
            }
            mb.step();
        }
        assert!(mb.cpu.is_halted);
        assert_eq!(mb.cpu.registers[0], 0x0012);
        assert_eq!(mb.cpu.registers[3], 0xBEEF);
        assert_eq!(mb.cpu.registers[5], 0x0000);

        // Instruction at odd address without .ALIGN should be caught
        assert!(assemble("START:\n.DB 1\nNOP\n").is_err());
    }
}
