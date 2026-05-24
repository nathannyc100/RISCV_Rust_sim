mod ram;
mod pc;

struct FlowControl {
    ram: ram::RAM,
    pc: pc::PC,
    instr: u32,
}

impl FlowControl {
    pub fn new() -> Self {
        Self {
            ram: ram::RAM::new(),
            pc: pc::PC::new(),
        }
    }

    pub fn step(&self) {
        self.pc.increment(4);
    }

    pub fn sim(&self) {
        self.getInstr();
    }

    fn getInstr(&mut self) {
        let curPc = self.pc.getPc();
        self.instr = self.ram.read(curPc + 3) << 24 + self.ram.read(curPc + 2) << 16 + self.ram.read(curPc + 1) << 8 + self.ram.read(curPc);
    }

}
