use crate::cpu::CPU;
use crate::bus::Bus;

use crate::bus::{IO_TIMER_CONTROL, IO_TIMER_DIVIDER};

pub struct Motherboard {
    pub cpu: CPU,
    pub bus: Bus,

    last_timer_cycle: u64,
}

impl Motherboard {
    pub fn new() -> Self {
        Self {
            cpu: CPU::new(),
            bus: Bus::new(),
            last_timer_cycle: 0,
        }
    }

    pub fn step(&mut self) {
        let initial_cycles = self.cpu.cycles;

        // 1. Step the CPU
        self.cpu.step(&mut self.bus);

        let delta_cycles = self.cpu.cycles - initial_cycles;

        // 2. Tick Hardware Timer
        self.tick_timer(delta_cycles);
    }

    fn tick_timer(&mut self, _delta_cycles: u64) {
        // Check if Timer is enabled
        let is_enabled = self.bus.io_registers[(IO_TIMER_CONTROL - 0x1000) as usize] == 1;
        if !is_enabled {
            return;
        }

        // Get Divider (ticks to wait before triggering)
        let hi = self.bus.io_registers[(IO_TIMER_DIVIDER - 0x1000) as usize] as u16;
        let lo = self.bus.io_registers[(IO_TIMER_DIVIDER - 0x1000 + 1) as usize] as u16;
        let divider = (hi << 8) | lo;

        // Prevent div by zero or too-fast timers
        if divider == 0 {
            return;
        }

        // If CPU cycles surpassed our target, trigger the interrupt
        if self.cpu.cycles - self.last_timer_cycle >= (divider as u64) {
            self.last_timer_cycle = self.cpu.cycles;

            // Set pending timer interrupt. In IBN-5100-A, we'll map Timer to vector 0x0010
            self.cpu.pending_interrupt = Some(0x0010);
        }
    }
}
