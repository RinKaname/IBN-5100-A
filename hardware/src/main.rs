pub mod bus;
pub mod cpu;
pub mod motherboard;

use motherboard::Motherboard;

fn main() {
    println!("IBN-5100-A Fantasy PC Project");

    let mut amadeus = Motherboard::new();

    // --- Program: Call a Subroutine ---

    // Main Routine
    // 0x0000: CALL 0x0008 (Call subroutine at address 8)
    amadeus.bus.rom[0] = 0x70; amadeus.bus.rom[1] = 0x00;
    amadeus.bus.rom[2] = 0x00; amadeus.bus.rom[3] = 0x08;

    // 0x0004: ST 0x2800, R0 (Store Subroutine Result from R0 into RAM address 0x2800)
    amadeus.bus.rom[4] = 0x40; amadeus.bus.rom[5] = 0x00;
    amadeus.bus.rom[6] = 0x28; amadeus.bus.rom[7] = 0x00;

    // 0x0008: HLT (Halt)
    amadeus.bus.rom[8] = 0x0F; amadeus.bus.rom[9] = 0xFF;

    // Subroutine (at 0x000A) - Wait, we called 0x0008 but we just put HLT at 0x0008. Let's fix the addresses!

    // Let's rewrite the layout properly:
    // 0x0000: CALL 0x000A (Call subroutine at address 10)
    amadeus.bus.rom[0] = 0x70; amadeus.bus.rom[1] = 0x00;
    amadeus.bus.rom[2] = 0x00; amadeus.bus.rom[3] = 0x0A;

    // 0x0004: ST 0x2800, R0 (Store Subroutine Result from R0 into RAM address 0x2800)
    amadeus.bus.rom[4] = 0x40; amadeus.bus.rom[5] = 0x00;
    amadeus.bus.rom[6] = 0x28; amadeus.bus.rom[7] = 0x00;

    // 0x0008: HLT (Halt)
    amadeus.bus.rom[8] = 0x0F; amadeus.bus.rom[9] = 0xFF;

    // Subroutine at 0x000A
    // 0x000A: LDI R0, 0x42 (Load 66 into R0)
    amadeus.bus.rom[10] = 0x10; amadeus.bus.rom[11] = 0x42;

    // 0x000C: RET (Return from Subroutine)
    amadeus.bus.rom[12] = 0x00; amadeus.bus.rom[13] = 0x10;

    println!("Initial PC: {:04X}, SP: {:04X}", amadeus.cpu.pc, amadeus.cpu.sp);

    // Step 1: Execute CALL
    amadeus.step();
    println!("Executed CALL 0x000A. PC: {:04X}, SP: {:04X}", amadeus.cpu.pc, amadeus.cpu.sp);

    // Step 2: Execute LDI in Subroutine
    amadeus.step();
    println!("Executed LDI R0, 0x42. PC: {:04X}, R0: 0x{:04X}", amadeus.cpu.pc, amadeus.cpu.registers[0]);

    // Step 3: Execute RET
    amadeus.step();
    println!("Executed RET. PC: {:04X}, SP: {:04X}", amadeus.cpu.pc, amadeus.cpu.sp);

    // Step 4: Execute ST
    amadeus.step();
    let ram_val_hi = amadeus.bus.read_byte(0x2800) as u16;
    let ram_val_lo = amadeus.bus.read_byte(0x2801) as u16;
    let ram_val = (ram_val_hi << 8) | ram_val_lo;
    println!("Executed ST 0x2800, R0. PC: {:04X}, RAM[0x2800]: 0x{:04X}", amadeus.cpu.pc, ram_val);

    // Step 5: Execute HLT
    amadeus.step();
    println!("Executed HLT. PC: {:04X}, Halted: {}", amadeus.cpu.pc, amadeus.cpu.is_halted);
}
