const INSTR_START: u64 = 0x80000000;

struct PC {
    pc: u64,
}

impl PC {
    pub fn new() -> Self {
        Self {
            pc: INSTR_START,
        }
    }

    pub fn increment(&mut self, count: u64) {
        self.pc += count;
    }

    pub fn getPC(&self) -> u64 {
        self.pc 
    }

    pub fn jump(&mut self, jumpAddr: u64) {
        self.pc = jumpAddr;
    }
}
