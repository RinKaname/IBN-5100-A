pub mod bus;
pub mod cpu;
pub mod motherboard;
pub mod display;
pub mod font;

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

    // Initialize the Display Window
    let mut display = display::Display::new();

    // Execution Loop (60 FPS Game Loop)
    let cycles_per_frame = 16_600; // Roughly 1MHz CPU speed (1M / 60)

    let mut step_count = 0;
    while !amadeus.cpu.is_halted && display.window.is_open() {
        // Execute batch of cycles for the current frame
        let start_cycles = amadeus.cpu.cycles;
        while !amadeus.cpu.is_halted && (amadeus.cpu.cycles - start_cycles) < cycles_per_frame {
            amadeus.step();
            step_count += 1;

            // Safety break to avoid infinite loops hanging the terminal
            if step_count > 500_000 {
                println!("Execution limit reached (500k instructions). Breaking.");
                amadeus.cpu.is_halted = true;
                break;
            }
        }

        // Draw VRAM to screen
        display.update_from_vram(&amadeus.bus);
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
