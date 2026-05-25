use crate::decode;
use crate::isa;
use crate::ram;
use crate::regs;

pub struct Cpu {
    ram: ram::RAM,
    regs: regs::Regs,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            ram: ram::RAM::new(),
            regs: regs::Regs::new(),
        }
    }

    pub fn load_ram(&mut self, file: &str) {
        self.ram.load_ram(file);
    }

    pub fn step(&mut self) {
        println!("step");

        // if
        let pc: u64 = self.regs.get_pc();
        let instr_hex: u32 = ram::memory_manager::load_instr(&self.ram, pc);

        // id
        let instr: isa::Instr = decode::decode::decode(instr_hex);

        let rd: u8 = match &instr.encoding {
            isa::Encoding::R(x) => x.rd,
            isa::Encoding::R4(x) => x.rd,
            isa::Encoding::I(x) => x.rd,
            isa::Encoding::S(_) => 0,
            isa::Encoding::B(_) => 0,
            isa::Encoding::U(x) => x.rd,
            isa::Encoding::J(x) => x.rd,
            isa::Encoding::Other(_) => 0,
        };

        let rs1: u8 = match &instr.encoding {
            isa::Encoding::R(x) => x.rs1,
            isa::Encoding::R4(x) => x.rs1,
            isa::Encoding::I(x) => x.rs1,
            isa::Encoding::S(x) => x.rs1,
            isa::Encoding::B(x) => x.rs1,
            isa::Encoding::U(_) => 0,
            isa::Encoding::J(_) => 0,
            isa::Encoding::Other(_) => 0,
        };

        let rs2: u8 = match &instr.encoding {
            isa::Encoding::R(x) => x.rs2,
            isa::Encoding::R4(x) => x.rs2,
            isa::Encoding::I(_) => 0,
            isa::Encoding::S(x) => x.rs2,
            isa::Encoding::B(x) => x.rs2,
            isa::Encoding::U(_) => 0,
            isa::Encoding::J(_) => 0,
            isa::Encoding::Other(_) => 0,
        };

        let rs1_data: u64 = self.regs.read(rs1);
        let rs2_data: u64 = self.regs.read(rs2);

        // ex

        println!("{:?}", instr);

        self.regs.pc_incr4();
    }
}
