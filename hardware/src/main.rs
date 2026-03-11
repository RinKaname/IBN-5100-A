pub mod bus;
pub mod cpu;
pub mod motherboard;

use motherboard::Motherboard;

fn main() {
    println!("IBN-5100-A Fantasy PC Project");

    let mut amadeus = Motherboard::new();

    // --- Program: Test Math and Logic ALU ---

    // 0x0000: LDI R0, 0x0A (Load 10 into R0)
    amadeus.bus.rom[0] = 0x10; amadeus.bus.rom[1] = 0x0A;

    // 0x0002: LDI R1, 0x05 (Load 5 into R1)
    amadeus.bus.rom[2] = 0x11; amadeus.bus.rom[3] = 0x05;

    // 0x0004: MUL R0, R1 (R0 = 10 * 5 = 50 = 0x32)
    amadeus.bus.rom[4] = 0xE0; amadeus.bus.rom[5] = 0x10; // E = MUL, 0 = R0, 1 = R1

    // 0x0006: LDI R2, 0x10 (Load 16 into R2)
    amadeus.bus.rom[6] = 0x12; amadeus.bus.rom[7] = 0x10;

    // 0x0008: SUB R0, R2 (R0 = 50 - 16 = 34 = 0x22)
    amadeus.bus.rom[8] = 0x80; amadeus.bus.rom[9] = 0x20; // 8 = SUB, 0 = R0, 2 = R2

    // 0x000A: CMP R0, R0 (Compare 34 to 34, should set ZERO flag)
    amadeus.bus.rom[10] = 0xD0; amadeus.bus.rom[11] = 0x00; // D = CMP, 0 = R0, 0 = R0

    // 0x000C: HLT
    amadeus.bus.rom[12] = 0x0F; amadeus.bus.rom[13] = 0xFF;

    println!("Initial PC: {:04X}", amadeus.cpu.pc);

    amadeus.step();
    println!("Executed LDI R0, 10. R0: {}", amadeus.cpu.registers[0]);

    amadeus.step();
    println!("Executed LDI R1, 5. R1: {}", amadeus.cpu.registers[1]);

    amadeus.step();
    println!("Executed MUL R0, R1. R0: {} (Expected 50)", amadeus.cpu.registers[0]);

    amadeus.step();
    println!("Executed LDI R2, 16. R2: {}", amadeus.cpu.registers[2]);

    amadeus.step();
    println!("Executed SUB R0, R2. R0: {} (Expected 34)", amadeus.cpu.registers[0]);

    amadeus.step();
    println!("Executed CMP R0, R0. Zero Flag: {:?}", amadeus.cpu.flags);

    amadeus.step();
    println!("Executed HLT. PC: {:04X}, Halted: {}", amadeus.cpu.pc, amadeus.cpu.is_halted);
}
