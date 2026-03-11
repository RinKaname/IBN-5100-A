pub mod bus;
pub mod cpu;
pub mod motherboard;

use motherboard::Motherboard;

fn main() {
    println!("IBN-5100-A Fantasy PC Project");

    let mut amadeus = Motherboard::new();

    // Test basic instruction cycle
    // 0x1015 => LDI R0, 0x15 (Load 21 into Register 0)
    amadeus.bus.rom[0] = 0x10;
    amadeus.bus.rom[1] = 0x15;

    // 0x1120 => LDI R1, 0x20 (Load 32 into Register 1)
    amadeus.bus.rom[2] = 0x11;
    amadeus.bus.rom[3] = 0x20;

    // 0x2010 => ADD R0, R1 (R0 = R0 + R1)
    amadeus.bus.rom[4] = 0x20;
    amadeus.bus.rom[5] = 0x10;

    // 0x0FFF => HALT
    amadeus.bus.rom[6] = 0x0F;
    amadeus.bus.rom[7] = 0xFF;

    println!("Initial PC: {:04X}", amadeus.cpu.pc);

    amadeus.step();
    println!("Executed LDI R0, 21. PC: {:04X}, R0: {}", amadeus.cpu.pc, amadeus.cpu.registers[0]);

    amadeus.step();
    println!("Executed LDI R1, 32. PC: {:04X}, R1: {}", amadeus.cpu.pc, amadeus.cpu.registers[1]);

    amadeus.step();
    println!("Executed ADD R0, R1. PC: {:04X}, R0: {}", amadeus.cpu.pc, amadeus.cpu.registers[0]);

    amadeus.step();
    println!("Executed HALT. PC: {:04X}, Halted: {}", amadeus.cpu.pc, amadeus.cpu.is_halted);
}
