use crate::bus::Bus;
use crate::cpu::CPU;

pub const TIMER_INTERRUPT_VECTOR: u16 = 0x0010;

pub struct Motherboard {
    pub cpu: CPU,
    pub bus: Bus,

    timer_accumulator: u64,
}

impl Motherboard {
    pub fn new() -> Self {
        Self {
            cpu: CPU::new(),
            bus: Bus::new(),
            timer_accumulator: 0,
        }
    }

    /// IBM 5100 `RESTART` button: resets CPU, timer, and active bank while keeping
    /// loaded ROMs and attached tape intact.
    pub fn soft_reset(&mut self) {
        self.cpu = CPU::new();
        self.timer_accumulator = 0;
        self.bus.current_bank = 0;
        self.bus.clear_vram();
    }

    pub fn step(&mut self) {
        let initial_cycles = self.cpu.cycles;

        // 1. Step the CPU
        self.cpu.step(&mut self.bus);

        let delta_cycles = self.cpu.cycles - initial_cycles;

        // 2. Tick Hardware Timer & Peripherals
        self.tick_timer(delta_cycles);
        self.bus.tick_peripherals(delta_cycles);
    }

    fn tick_timer(&mut self, delta_cycles: u64) {
        if !self.bus.timer_enabled() {
            self.timer_accumulator = 0;
            return;
        }

        let divider = self.bus.timer_divider() as u64;
        if divider == 0 {
            self.timer_accumulator = 0;
            return;
        }

        self.timer_accumulator += delta_cycles;
        if self.timer_accumulator >= divider {
            self.timer_accumulator %= divider;
            self.cpu.pending_interrupt = Some(TIMER_INTERRUPT_VECTOR);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::{IO_TIMER_CONTROL, IO_TIMER_DIVIDER};

    #[test]
    fn test_timer_disabled() {
        let mut mb = Motherboard::new();
        mb.bus.write_byte(IO_TIMER_CONTROL + 1, 0);

        mb.bus.rom[0] = 0x00;
        mb.bus.rom[1] = 0x00; // NOP (2 cycles)

        mb.step();
        assert_eq!(mb.cpu.pending_interrupt, None);
    }

    #[test]
    fn test_timer_enabled_not_enough_cycles() {
        let mut mb = Motherboard::new();
        mb.bus.write_byte(IO_TIMER_CONTROL + 1, 1);
        mb.bus.write_byte(IO_TIMER_DIVIDER, 0);
        mb.bus.write_byte(IO_TIMER_DIVIDER + 1, 10);

        mb.bus.rom[0] = 0x00;
        mb.bus.rom[1] = 0x00; // NOP (2 cycles < 10)

        mb.step();
        assert_eq!(mb.cpu.pending_interrupt, None);
    }

    #[test]
    fn test_timer_enabled_interrupt_triggered() {
        let mut mb = Motherboard::new();
        mb.bus.write_byte(IO_TIMER_CONTROL + 1, 1);
        mb.bus.write_byte(IO_TIMER_DIVIDER, 0);
        mb.bus.write_byte(IO_TIMER_DIVIDER + 1, 2);

        mb.bus.rom[0] = 0x00;
        mb.bus.rom[1] = 0x00; // NOP (2 cycles == 2)

        mb.step();
        assert_eq!(mb.cpu.pending_interrupt, Some(TIMER_INTERRUPT_VECTOR));
    }

    #[test]
    fn test_timer_re_enabled_resets_accumulator() {
        let mut mb = Motherboard::new();
        // Run several cycles with timer disabled
        mb.step();
        mb.step();
        mb.step();

        // Now enable timer with divider 10; next NOP (2 cycles) should NOT immediately fire
        mb.bus.write_byte(IO_TIMER_CONTROL + 1, 1);
        mb.bus.write_byte(IO_TIMER_DIVIDER, 0);
        mb.bus.write_byte(IO_TIMER_DIVIDER + 1, 10);
        mb.step();
        assert_eq!(mb.cpu.pending_interrupt, None);
    }

    #[test]
    fn test_timer_divider_zero() {
        let mut mb = Motherboard::new();
        mb.bus.write_byte(IO_TIMER_CONTROL + 1, 1);
        mb.bus.write_byte(IO_TIMER_DIVIDER, 0);
        mb.bus.write_byte(IO_TIMER_DIVIDER + 1, 0);

        mb.step();
        assert_eq!(mb.cpu.pending_interrupt, None);
    }
}
