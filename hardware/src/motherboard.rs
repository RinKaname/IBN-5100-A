use crate::cpu::CPU;
use crate::bus::Bus;

pub struct Motherboard {
    pub cpu: CPU,
    pub bus: Bus,
}

impl Motherboard {
    pub fn new() -> Self {
        Self {
            cpu: CPU::new(),
            bus: Bus::new(),
        }
    }

    pub fn step(&mut self) {
        self.cpu.step(&mut self.bus);
    }
}
