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

    let binary_output = hardware::assembler::assemble(&source_code).unwrap_or_else(|err| {
        eprintln!("Assembly error: {}", err);
        process::exit(1);
    });

    fs::write(output_path, &binary_output).unwrap_or_else(|err| {
        eprintln!("Error writing output file: {}", err);
        process::exit(1);
    });

    println!("Assembly successful! ({} bytes)", binary_output.len());
}
