pub mod cpu;

use cpu::CPU;

fn main() {
    println!("IBN-5100-A Fantasy PC Project");

    let mut amadeus = CPU::new();

    // Test basic instruction cycle
    // 0x1015 => LDI R0, 0x15 (Load 21 into Register 0)
    amadeus.mmu.rom[0] = 0x10;
    amadeus.mmu.rom[1] = 0x15;

    // 0x1120 => LDI R1, 0x20 (Load 32 into Register 1)
    amadeus.mmu.rom[2] = 0x11;
    amadeus.mmu.rom[3] = 0x20;

    // 0x2010 => ADD R0, R1 (R0 = R0 + R1)
    amadeus.mmu.rom[4] = 0x20;
    amadeus.mmu.rom[5] = 0x10;

    // 0x0FFF => HALT
    amadeus.mmu.rom[6] = 0x0F;
    amadeus.mmu.rom[7] = 0xFF;

    println!("Initial PC: {:04X}", amadeus.pc);

    amadeus.step();
    println!("Executed LDI R0, 21. PC: {:04X}, R0: {}", amadeus.pc, amadeus.registers[0]);

    amadeus.step();
    println!("Executed LDI R1, 32. PC: {:04X}, R1: {}", amadeus.pc, amadeus.registers[1]);

    amadeus.step();
    println!("Executed ADD R0, R1. PC: {:04X}, R0: {}", amadeus.pc, amadeus.registers[0]);

    amadeus.step();
    println!("Executed HALT. PC: {:04X}, Halted: {}", amadeus.pc, amadeus.is_halted);
}
