use std::env;
use std::fs;
use std::process;

use hardware::audio::Buzzer;
use hardware::display;
use hardware::motherboard::Motherboard;
use minifb::Key;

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
        Key::Backspace => Some(0x08),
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

fn print_usage(prog: &str) {
    eprintln!(
        "Usage: {} <exec_rom.bin> [--bank0 <language_rom.bin>] [--bank1 <cartridge_rom.bin>] [--tape <file.tape>]",
        prog
    );
}

fn main() {
    println!("IBN-5100-A (Amadeus) Fantasy PC — Rev 2.0");

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage(&args[0]);
        process::exit(1);
    }

    let exec_rom_path = &args[1];
    let mut bank0_path: Option<&str> = None;
    let mut bank1_path: Option<&str> = None;
    let mut tape_path: Option<&str> = None;

    let mut i = 2;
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
            other => {
                eprintln!("Unknown argument: {}", other);
                print_usage(&args[0]);
                process::exit(1);
            }
        }
    }

    let mut amadeus = Motherboard::new();

    // Load Executive ROS (0x0000..=0x0FFF)
    let rom_data = fs::read(exec_rom_path).unwrap_or_else(|err| {
        eprintln!("Failed to read Executive ROM '{}': {}", exec_rom_path, err);
        process::exit(1);
    });
    if let Err(err) = amadeus.bus.load_executive_rom(&rom_data) {
        eprintln!("{}", err);
        process::exit(1);
    }
    println!("Loaded Executive ROS: {} bytes", rom_data.len());

    // Load optional 32 KB Language ROS / Cartridge ROM banks
    if let Some(path) = bank0_path {
        let data = fs::read(path).unwrap_or_else(|err| {
            eprintln!("Failed to read Bank 0 ROM '{}': {}", path, err);
            process::exit(1);
        });
        if let Err(err) = amadeus.bus.load_rom_bank(0, &data) {
            eprintln!("{}", err);
            process::exit(1);
        }
        println!("Loaded Bank 0 (A-BASIC ROS): {} bytes", data.len());
    }

    if let Some(path) = bank1_path {
        let data = fs::read(path).unwrap_or_else(|err| {
            eprintln!("Failed to read Bank 1 ROM '{}': {}", path, err);
            process::exit(1);
        });
        if let Err(err) = amadeus.bus.load_rom_bank(1, &data) {
            eprintln!("{}", err);
            process::exit(1);
        }
        println!("Loaded Bank 1 (Cartridge ROS): {} bytes", data.len());
    }

    if let Some(path) = tape_path {
        match amadeus.bus.attach_tape_path(path) {
            Ok(true) => println!(
                "Loaded Tape '{}': {} bytes",
                path,
                amadeus.bus.tape_file_data.len()
            ),
            Ok(false) => println!("Inserted blank Tape '{}' (ready for CSAVE)", path),
            Err(err) => {
                eprintln!("{}", err);
                process::exit(1);
            }
        }
    }

    println!("Starting execution from PC: 0x{:04X}\n---", amadeus.cpu.pc);

    // Initialize the Display Window & Motherboard Buzzer
    let mut display = display::Display::new();
    let mut buzzer = Buzzer::new();

    // Execution Loop (60 FPS Game Loop)
    let cycles_per_frame = 16_600; // Roughly 1MHz CPU speed (1M / 60)

    let mut step_count = 0;
    let mut paused = false;

    while display.window.is_open() {
        // Front-panel hotkeys (IBM 5100 DISPLAY REGISTERS / HALT / STEP / MUTE / RESTART)
        if display.window.is_key_pressed(Key::F12, minifb::KeyRepeat::No) {
            display.show_registers = !display.show_registers;
        }
        if display.window.is_key_pressed(Key::F11, minifb::KeyRepeat::No) {
            paused = !paused;
        }
        if display.window.is_key_pressed(Key::F9, minifb::KeyRepeat::No) {
            buzzer.muted = !buzzer.muted;
            if buzzer.muted {
                buzzer.stop();
            }
        }
        if display.window.is_key_pressed(Key::F8, minifb::KeyRepeat::No) {
            amadeus.soft_reset();
            paused = false;
            buzzer.stop();
        }
        let single_step =
            paused && display.window.is_key_pressed(Key::F10, minifb::KeyRepeat::Yes);

        // Poll Keyboard (only when viewing the CRT and not paused)
        let is_shift = display.window.is_key_down(Key::LeftShift)
            || display.window.is_key_down(Key::RightShift);
        let keys = display.window.get_keys_pressed(minifb::KeyRepeat::Yes);
        if !display.show_registers && !paused {
            for key in keys {
                if let Some(ascii_code) = key_to_ascii(key, is_shift) {
                    amadeus.bus.poll_keyboard(ascii_code);
                }
            }
        }

        // Execute CPU cycles
        if single_step && !amadeus.cpu.is_halted {
            amadeus.step();
            step_count += 1;
        } else if !paused && !amadeus.cpu.is_halted {
            let start_cycles = amadeus.cpu.cycles;
            while !amadeus.cpu.is_halted && (amadeus.cpu.cycles - start_cycles) < cycles_per_frame {
                amadeus.step();
                step_count += 1;
            }
        }

        // Trigger real square-wave buzzer sound if CPU wrote to IO_BUZZER_CTRL (0x100C)
        if let Some(tone) = amadeus.bus.take_buzzer_trigger() {
            buzzer.play_tone(tone);
        }

        // Draw CRT (with blinking cursor) or IBM 5100 DISPLAY REGISTERS view
        display.render(&amadeus, paused);
    }

    if let Err(err) = amadeus.bus.flush_tape() {
        eprintln!("{}", err);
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
