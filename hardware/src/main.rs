pub mod bus;
pub mod cpu;
pub mod alu;
pub mod instruction;
pub mod motherboard;
pub mod display;
pub mod font;

use std::env;
use std::fs;
use std::process;
use minifb::Key;
use motherboard::Motherboard;

fn key_to_ascii(key: Key, shift: bool) -> Option<u8> {
    match key {
        Key::A => Some(if shift { b'A' } else { b'a' }),
        Key::B => Some(if shift { b'B' } else { b'b' }),
        Key::C => Some(if shift { b'C' } else { b'c' }),
        Key::D => Some(if shift { b'D' } else { b'd' }),
        Key::E => Some(if shift { b'E' } else { b'e' }),
        Key::F => Some(if shift { b'F' } else { b'f' }),
        Key::G => Some(if shift { b'G' } else { b'g' }),
        Key::H => Some(if shift { b'H' } else { b'h' }),
        Key::I => Some(if shift { b'I' } else { b'i' }),
        Key::J => Some(if shift { b'J' } else { b'j' }),
        Key::K => Some(if shift { b'K' } else { b'k' }),
        Key::L => Some(if shift { b'L' } else { b'l' }),
        Key::M => Some(if shift { b'M' } else { b'm' }),
        Key::N => Some(if shift { b'N' } else { b'n' }),
        Key::O => Some(if shift { b'O' } else { b'o' }),
        Key::P => Some(if shift { b'P' } else { b'p' }),
        Key::Q => Some(if shift { b'Q' } else { b'q' }),
        Key::R => Some(if shift { b'R' } else { b'r' }),
        Key::S => Some(if shift { b'S' } else { b's' }),
        Key::T => Some(if shift { b'T' } else { b't' }),
        Key::U => Some(if shift { b'U' } else { b'u' }),
        Key::V => Some(if shift { b'V' } else { b'v' }),
        Key::W => Some(if shift { b'W' } else { b'w' }),
        Key::X => Some(if shift { b'X' } else { b'x' }),
        Key::Y => Some(if shift { b'Y' } else { b'y' }),
        Key::Z => Some(if shift { b'Z' } else { b'z' }),
        Key::Key0 => Some(if shift { b')' } else { b'0' }),
        Key::Key1 => Some(if shift { b'!' } else { b'1' }),
        Key::Key2 => Some(if shift { b'@' } else { b'2' }),
        Key::Key3 => Some(if shift { b'#' } else { b'3' }),
        Key::Key4 => Some(if shift { b'$' } else { b'4' }),
        Key::Key5 => Some(if shift { b'%' } else { b'5' }),
        Key::Key6 => Some(if shift { b'^' } else { b'6' }),
        Key::Key7 => Some(if shift { b'&' } else { b'7' }),
        Key::Key8 => Some(if shift { b'*' } else { b'8' }),
        Key::Key9 => Some(if shift { b'(' } else { b'9' }),
        Key::Space => Some(b' '),
        Key::Enter => Some(b'\n'),
        Key::Backspace => Some(0x08), // ASCII Backspace
        Key::Minus => Some(if shift { b'_' } else { b'-' }),
        Key::Equal => Some(if shift { b'+' } else { b'=' }),
        Key::LeftBracket => Some(if shift { b'{' } else { b'[' }),
        Key::RightBracket => Some(if shift { b'}' } else { b']' }),
        Key::Semicolon => Some(if shift { b':' } else { b';' }),
        Key::Apostrophe => Some(if shift { b'"' } else { b'\'' }),
        Key::Comma => Some(if shift { b'<' } else { b',' }),
        Key::Period => Some(if shift { b'>' } else { b'.' }),
        Key::Slash => Some(if shift { b'?' } else { b'/' }),
        Key::Backslash => Some(if shift { b'|' } else { b'\\' }),
        _ => None,
    }
}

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
        // Poll Keyboard
        let is_shift = display.window.is_key_down(Key::LeftShift) || display.window.is_key_down(Key::RightShift);
        let keys = display.window.get_keys_pressed(minifb::KeyRepeat::Yes);
        for key in keys {
            if let Some(ascii_code) = key_to_ascii(key, is_shift) {
                amadeus.bus.poll_keyboard(ascii_code);
            }
        }

        // Execute batch of cycles for the current frame
        let start_cycles = amadeus.cpu.cycles;
        while !amadeus.cpu.is_halted && (amadeus.cpu.cycles - start_cycles) < cycles_per_frame {
            amadeus.step();
            step_count += 1;
        }

        // Draw VRAM to screen
        if let Err(e) = display.update_from_vram(&amadeus.bus) {
            eprintln!("Display error: {}", e);
            break;
        }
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
