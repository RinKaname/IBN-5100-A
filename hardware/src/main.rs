pub mod bus;
pub mod cpu;
pub mod motherboard;

use std::env;
use std::fs;
use std::process;
use motherboard::Motherboard;

fn main() {
    println!("IBN-5100-A Fantasy PC Project");

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <rom_file.bin>", args[0]);
        process::exit(1);
    }

    let rom_path = &args[1];
    let rom_data = fs::read(rom_path).unwrap_or_else(|err| {
        eprintln!("Failed to read ROM file '{}': {}", rom_path, err);
        process::exit(1);
    });

    let mut amadeus = Motherboard::new();

    // Load ROM into Memory Bus
    let copy_len = std::cmp::min(rom_data.len(), amadeus.bus.rom.len());
    amadeus.bus.rom[..copy_len].copy_from_slice(&rom_data[..copy_len]);

    println!("Loaded ROM: {} bytes", copy_len);
    println!("Starting execution from PC: 0x{:04X}\n---", amadeus.cpu.pc);

    // Execution Loop
    let mut step_count = 0;
    while !amadeus.cpu.is_halted {
        // Break out if infinite loop
        if step_count > 10000 {
            println!("Execution limit reached. Breaking.");
            break;
        }

        let _pc = amadeus.cpu.pc;
        amadeus.step();

        // Debug output for tracing
        // println!("PC: {:04X} | Cycles: {} | R0: {}", _pc, amadeus.cpu.cycles, amadeus.cpu.registers[0]);

        step_count += 1;
    }

    println!("---");
    println!("Execution Halted.");
    println!("Total Instructions Executed: {}", step_count);
    println!("Total CPU Cycles: {}", amadeus.cpu.cycles);
    println!("Final State R0: {}", amadeus.cpu.registers[0]);

    let ram_val_hi = amadeus.bus.read_byte(0x2800) as u16;
    let ram_val_lo = amadeus.bus.read_byte(0x2801) as u16;
    let ram_val = (ram_val_hi << 8) | ram_val_lo;
    println!("Final RAM[0x2800]: {}", ram_val);
}
