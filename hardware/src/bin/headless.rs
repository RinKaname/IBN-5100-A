use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::process;

use hardware::motherboard::Motherboard;

fn run_until_idle(mb: &mut Motherboard, max_steps: usize) {
    for _ in 0..max_steps {
        if mb.cpu.is_halted {
            break;
        }
        mb.step();
    }
}

fn render_crt(mb: &Motherboard) {
    println!("+----------------------------------------------------------------+");
    for row in 0..16 {
        let start = row * 64;
        let line: String = mb.bus.vram[start..start + 64]
            .iter()
            .map(|&b| if (32..=126).contains(&b) { b as char } else { ' ' })
            .collect();
        println!("|{}|", line);
    }
    println!("+----------------------------------------------------------------+");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut exec_rom_path: &str = "bios.bin";
    let mut bank0_path: Option<&str> = Some("abasic.bin");
    let mut bank1_path: Option<&str> = None;
    let mut tape_path: Option<&str> = None;

    let mut i = 1;
    let mut saw_positional = false;
    while i < args.len() {
        match args[i].as_str() {
            "--bank0" if i + 1 < args.len() => {
                bank0_path = Some(&args[i + 1]);
                i += 2;
            }
            "--bank1" if i + 1 < args.len() => {
                bank1_path = Some(&args[i + 1]);
                i += 2;
            }
            "--tape" if i + 1 < args.len() => {
                tape_path = Some(&args[i + 1]);
                i += 2;
            }
            other if !other.starts_with("--") && !saw_positional => {
                exec_rom_path = other;
                bank0_path = None;
                saw_positional = true;
                i += 1;
            }
            other => {
                eprintln!("Unknown argument: {}", other);
                eprintln!(
                    "Usage: {} [bios.bin] [--bank0 abasic.bin] [--bank1 cart.bin] [--tape file.tape]",
                    args[0]
                );
                process::exit(1);
            }
        }
    }

    let mut mb = Motherboard::new();

    let bios_data = fs::read(exec_rom_path).unwrap_or_else(|e| {
        eprintln!("Failed to read Executive ROM '{}': {}", exec_rom_path, e);
        process::exit(1);
    });
    if let Err(e) = mb.bus.load_executive_rom(&bios_data) {
        eprintln!("{}", e);
        process::exit(1);
    }

    if let Some(path) = bank0_path {
        let data = fs::read(path).unwrap_or_else(|e| {
            eprintln!("Failed to read Bank 0 ROM '{}': {}", path, e);
            process::exit(1);
        });
        if let Err(e) = mb.bus.load_rom_bank(0, &data) {
            eprintln!("{}", e);
            process::exit(1);
        }
    }

    if let Some(path) = bank1_path {
        let data = fs::read(path).unwrap_or_else(|e| {
            eprintln!("Failed to read Bank 1 ROM '{}': {}", path, e);
            process::exit(1);
        });
        if let Err(e) = mb.bus.load_rom_bank(1, &data) {
            eprintln!("{}", e);
            process::exit(1);
        }
    }

    if let Some(path) = tape_path {
        match mb.bus.attach_tape_path(path) {
            Ok(true) => println!(
                "Loaded Tape '{}': {} bytes",
                path,
                mb.bus.tape_file_data.len()
            ),
            Ok(false) => println!("Inserted blank Tape '{}' (ready for CSAVE)", path),
            Err(e) => {
                eprintln!("{}", e);
                process::exit(1);
            }
        }
    }

    println!("IBN-5100-A Headless Terminal (type ':quit' to exit)");
    run_until_idle(&mut mb, 20_000);
    render_crt(&mb);

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line_res in stdin.lock().lines() {
        let line = match line_res {
            Ok(l) => l,
            Err(_) => break,
        };
        if line.trim().eq_ignore_ascii_case(":quit") {
            break;
        }
        for &b in line.as_bytes() {
            mb.bus.poll_keyboard(b);
            run_until_idle(&mut mb, 200);
        }
        mb.bus.poll_keyboard(b'\n');
        run_until_idle(&mut mb, 300_000);

        render_crt(&mb);
        let _ = stdout.flush();
        if mb.cpu.is_halted {
            println!("CPU halted.");
            break;
        }
    }

    if let Err(e) = mb.bus.flush_tape() {
        eprintln!("{}", e);
    }
}
