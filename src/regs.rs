use crate::ram;

pub struct Regs {
    regs: [u64; 32],
    pc: u64,
}

impl Regs {
    pub fn new() -> Self {
        Self {
            regs: [0; 32],
            pc: ram::INSTR_START,
        }
    }

    pub fn write(&mut self, addr: u8, data: u64) {
        if (addr == 0) {
            return;
        }

        self.regs[addr as usize] = data;
    }

    pub fn read(&self, addr: u8) -> u64 {
        self.regs[addr as usize]
    }

    pub fn pc_incr2(&mut self) {
        self.pc += 2;
    }

    pub fn pc_incr4(&mut self) {
        self.pc += 4;
    }

    pub fn pc_jump(&mut self, addr: u64) {
        self.pc = addr;
    }

    pub fn get_pc(&self) -> u64 {
        self.pc
    }
}
