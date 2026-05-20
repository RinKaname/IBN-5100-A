use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <input.asm> <output.bin>", args[0]);
        process::exit(1);
    }

    let input_path = &args[1];
    let output_path = &args[2];

    println!("Assembling {} to {}...", input_path, output_path);

    let source_code = fs::read_to_string(input_path).unwrap_or_else(|err| {
        eprintln!("Error reading input file: {}", err);
        process::exit(1);
    });

    use std::collections::HashMap;

    // --- Pass 1: Resolve Labels and Calculate Addresses ---
    let mut labels: HashMap<String, u16> = HashMap::new();
    let mut current_address: u16 = 0;

    for line in source_code.lines() {
        // Strip comments and trim whitespace
        let mut clean_line = line.split(';').next().unwrap_or("").trim();
        if clean_line.is_empty() {
            continue;
        }

        // Check if line is a label (e.g., "START:")
        if clean_line.ends_with(':') {
            let label_name = clean_line.trim_end_matches(':').to_string();
            labels.insert(label_name, current_address);
            continue; // Label declarations don't take up space themselves
        }

        // If there's a label on the same line as an instruction (e.g., "LOOP: LDI R0, 5")
        if let Some(colon_idx) = clean_line.find(':') {
            let label_name = clean_line[..colon_idx].trim().to_string();
            labels.insert(label_name, current_address);
            clean_line = clean_line[colon_idx + 1..].trim();
            if clean_line.is_empty() {
                continue;
            }
        }

        // Tokenize (handle commas nicely)
        let parts: Vec<&str> = clean_line.split(|c: char| c.is_whitespace() || c == ',').filter(|s| !s.is_empty()).collect();
        let mnemonic = parts[0].to_uppercase();

        // Calculate size of instruction in bytes
        match mnemonic.as_str() {
            "NOP" | "HLT" | "RET" | "EI" | "DI" | "IRET" => {
                current_address += 2; // 16-bit
            }
            "LDI" | "ADD" | "SUB" | "OR" | "XOR" | "SHL" | "SHR" | "CMP" | "MUL" | "DIV" | "LDR" | "STR" => {
                current_address += 2; // 16-bit
            }
            "LD" | "ST" | "JMP" | "JZ" | "CALL" => {
                current_address += 4; // 32-bit (Opcode + Immediate 16-bit)
            }
            _ => {
                eprintln!("Unknown mnemonic during Pass 1: {}", mnemonic);
                process::exit(1);
            }
        }
    }

    // --- Pass 2: Generate Machine Code ---
    let mut binary_output: Vec<u8> = Vec::new();
    let mut line_number = 0;

    for line in source_code.lines() {
        line_number += 1;
        let mut clean_line = line.split(';').next().unwrap_or("").trim();
        if clean_line.is_empty() {
            continue;
        }

        if clean_line.ends_with(':') {
            continue;
        }
        if let Some(colon_idx) = clean_line.find(':') {
            clean_line = clean_line[colon_idx + 1..].trim();
            if clean_line.is_empty() {
                continue;
            }
        }

        // Tokenize (handle commas nicely)
        let parts: Vec<&str> = clean_line.split(|c: char| c.is_whitespace() || c == ',').filter(|s| !s.is_empty()).collect();
        let mnemonic = parts[0].to_uppercase();

        // Helper to parse registers (e.g., "R0" -> 0, "R15" -> 15)
        let parse_reg = |s: &str| -> u16 {
            if s.to_uppercase().starts_with('R') {
                s[1..].parse::<u16>().unwrap_or_else(|_| {
                    eprintln!("Line {}: Invalid register format '{}'", line_number, s);
                    process::exit(1);
                })
            } else {
                eprintln!("Line {}: Expected register (e.g., R0), got '{}'", line_number, s);
                process::exit(1);
            }
        };

        // Helper to parse immediate 8-bit values or 16-bit addresses
        let parse_imm = |s: &str, is_16bit: bool| -> u16 {
            // Check if it's a label first
            if labels.contains_key(s) {
                return *labels.get(s).unwrap();
            }

            // Otherwise, parse as number (hex or decimal)
            let val = if s.starts_with("0x") || s.starts_with("0X") {
                u16::from_str_radix(&s[2..], 16)
            } else {
                s.parse::<u16>()
            };

            match val {
                Ok(v) => {
                    if !is_16bit && v > 0xFF {
                        eprintln!("Line {}: Immediate value '{}' too large for 8-bit", line_number, s);
                        process::exit(1);
                    }
                    v
                }
                Err(_) => {
                    eprintln!("Line {}: Invalid number or unresolved label '{}'", line_number, s);
                    process::exit(1);
                }
            }
        };

        match mnemonic.as_str() {
            // Control/Special (0x0)
            "NOP"  => { binary_output.extend_from_slice(&[0x00, 0x00]); }
            "HLT"  => { binary_output.extend_from_slice(&[0x0F, 0xFF]); }
            "RET"  => { binary_output.extend_from_slice(&[0x00, 0x10]); }
            "EI"   => { binary_output.extend_from_slice(&[0x00, 0x11]); }
            "DI"   => { binary_output.extend_from_slice(&[0x00, 0x12]); }
            "IRET" => { binary_output.extend_from_slice(&[0x00, 0x13]); }

            // LDI R, Imm8 (0x1)
            "LDI" => {
                let r = parse_reg(parts[1]);
                let imm = parse_imm(parts[2], false);
                let op = 0x1000 | (r << 8) | imm;
                binary_output.extend_from_slice(&[(op >> 8) as u8, (op & 0xFF) as u8]);
            }

            // Math/Logic & Indirection (Rd, Rs) (0x2, 0x8 - 0xF)
            // LDR: Load from address in Rs to Rd
            // STR: Store Rd to address in Rs
            "ADD" | "SUB" | "OR" | "XOR" | "SHL" | "SHR" | "CMP" | "MUL" | "DIV" | "LDR" | "STR" => {
                let r_dest = parse_reg(parts[1]);
                let r_src = parse_reg(parts[2]);

                let op_prefix = match mnemonic.as_str() {
                    "ADD" => 0x2000,
                    "SUB" => 0x8000,
                    "OR"  => 0x9000,
                    "XOR" => 0xA000,
                    "SHL" => 0xB000,
                    "SHR" => 0xC000,
                    "CMP" => 0xD000,
                    "MUL" => 0xE000,
                    "DIV" => 0xF000,
                    "LDR" => 0x00A0, // Special Control OP (0000 0000 1010 RRRR RRRR)
                    "STR" => 0x00B0, // Special Control OP (0000 0000 1011 RRRR RRRR)
                    _ => unreachable!(),
                };

                let op = if mnemonic == "LDR" || mnemonic == "STR" {
                    // Fit LDR/STR in Special Opcode Block 0x0 (Format: 0000 101X DDDD SSSS)
                    let sub_op = if mnemonic == "LDR" { 0x0A00 } else { 0x0B00 };
                    sub_op | (r_dest << 4) | r_src
                } else {
                    op_prefix | (r_dest << 8) | (r_src << 4)
                };

                binary_output.extend_from_slice(&[(op >> 8) as u8, (op & 0xFF) as u8]);
            }

            // Memory Read (32-bit): LD R, Addr16 (0x3)
            "LD" => {
                let r = parse_reg(parts[1]);
                let addr = parse_imm(parts[2], true);
                let op1 = 0x3000 | (r << 8);
                binary_output.extend_from_slice(&[(op1 >> 8) as u8, (op1 & 0xFF) as u8]);
                binary_output.extend_from_slice(&[(addr >> 8) as u8, (addr & 0xFF) as u8]);
            }

            // Memory Write (32-bit): ST Addr16, R (0x4)
            "ST" => {
                let addr = parse_imm(parts[1], true);
                let r = parse_reg(parts[2]);
                let op1 = 0x4000 | (r << 8);
                binary_output.extend_from_slice(&[(op1 >> 8) as u8, (op1 & 0xFF) as u8]);
                binary_output.extend_from_slice(&[(addr >> 8) as u8, (addr & 0xFF) as u8]);
            }

            // Branching (32-bit): Addr16 (0x5, 0x6, 0x7)
            "JMP" | "JZ" | "CALL" => {
                let addr = parse_imm(parts[1], true);
                let op1 = match mnemonic.as_str() {
                    "JMP"  => 0x5000,
                    "JZ"   => 0x6000,
                    "CALL" => 0x7000,
                    _ => unreachable!(),
                };
                binary_output.extend_from_slice(&[(op1 >> 8) as u8, (op1 & 0xFF) as u8]);
                binary_output.extend_from_slice(&[(addr >> 8) as u8, (addr & 0xFF) as u8]);
            }

            _ => {
                eprintln!("Line {}: Unknown mnemonic '{}'", line_number, mnemonic);
                process::exit(1);
            }
        }
    }

    fs::write(output_path, binary_output).unwrap_or_else(|err| {
        eprintln!("Error writing output file: {}", err);
        process::exit(1);
    });

    println!("Assembly successful!");
}
