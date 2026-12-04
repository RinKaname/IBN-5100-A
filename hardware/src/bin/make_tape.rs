use std::env;
use std::fs;
use std::process;

use hardware::motherboard::Motherboard;

fn run_steps(mb: &mut Motherboard, steps: usize) {
    for _ in 0..steps {
        if mb.cpu.is_halted {
            break;
        }
        mb.step();
    }
}

fn type_line(mb: &mut Motherboard, line: &str) {
    for &b in line.as_bytes() {
        mb.bus.poll_keyboard(b);
        run_steps(mb, 200);
    }
    mb.bus.poll_keyboard(b'\n');
    run_steps(mb, 60_000);
}

/// Packs a plain-text A-BASIC `.bas` file into a genuine IBN-5100-A `.tape` image
/// by booting the emulated BIOS + A-BASIC ROM headless and executing `CSAVE`.
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <input.bas> <output.tape>", args[0]);
        process::exit(1);
    }

    let input_path = &args[1];
    let output_path = &args[2];

    let bas_src = fs::read_to_string(input_path).unwrap_or_else(|e| {
        eprintln!("Failed to read '{}': {}", input_path, e);
        process::exit(1);
    });
    let bios_bin = fs::read("bios.bin").unwrap_or_else(|e| {
        eprintln!("Failed to read 'bios.bin' (run from hardware/): {}", e);
        process::exit(1);
    });
    let abasic_bin = fs::read("abasic.bin").unwrap_or_else(|e| {
        eprintln!("Failed to read 'abasic.bin' (run from hardware/): {}", e);
        process::exit(1);
    });

    let mut mb = Motherboard::new();
    mb.bus.load_executive_rom(&bios_bin).unwrap();
    mb.bus.load_rom_bank(0, &abasic_bin).unwrap();
    let _ = fs::remove_file(output_path);
    mb.bus.attach_tape_path(output_path).unwrap();

    // Boot to prompt
    run_steps(&mut mb, 20_000);

    let mut line_count = 0;
    for (idx, raw_line) in bas_src.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.len() > 62 {
            eprintln!(
                "Warning: line {} exceeds 62-char A-BASIC input buffer ({} chars): {}",
                idx + 1,
                line.len(),
                line
            );
        }
        type_line(&mut mb, line);
        line_count += 1;
    }

    // Record to virtual tape via A-BASIC CSAVE
    type_line(&mut mb, "CSAVE");
    run_steps(&mut mb, 400_000);
    mb.bus.flush_tape().unwrap();

    println!(
        "Recorded {} BASIC lines from '{}' -> '{}' ({} tape bytes)",
        line_count,
        input_path,
        output_path,
        mb.bus.tape_file_data.len()
    );
}
