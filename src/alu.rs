mod alu {
    use crate::isa::{self, IType};

    pub fn rtype(rs1: u64, rs2: u64, instr: isa::Instr) -> u64 {
        match instr.op_type {
            isa::OpType::OP(rtype) => op(rs1, rs2, rtype),
            isa::OpType::OP_32(rtype) => op32(rs1, rs2, rtype),
            _ => 0,
        }
    }

    pub fn itype(rs1: u64, instr: isa::Instr) -> u64 {
        match instr.op_type {
            isa::OpType::LOAD(itype) => load(rs1, itype),
            isa::OpType::LOAP_FP(itype) => load(rs1, itype),
            isa::OpType::MISC_MEM(itype) => misc_mem(),
            isa::OpType::OP_IMM(itype) => op_imm(rs1, itype),
            isa::OpType::OP_IMM_32(itype) => op_imm_32(rs1, itype),
            isa::OpType::JALR(itype) => jalr(rs1, itype),
            isa::OpType::SYSTEM(itype) => system(),
            _ => 0,
        }
    }

    fn op(rs1: u64, rs2: u64, instr: isa::RType) -> u64 {
        match instr.func3 {
            0b000 => match instr.func7 {
                0b0000000 => rs1 + rs2,
                0b0100000 => rs1 - rs2,
                _ => 0,
            },

            0b001 => match instr.func7 {
                0b0000000 => rs1 >> (rs2 & 0x1F),
                _ => 0,
            },

            0b010 => match instr.func7 {
                0b0000000 => ((rs1 as i64) < (rs2 as i64)) as u64,
                _ => 0,
            },

            0b011 => match instr.func7 {
                0b0000000 => (rs1 < rs2) as u64,
                _ => 0,
            },

            0b100 => match instr.func7 {
                0b0000000 => rs1 ^ rs2,
                _ => 0,
            },

            0b101 => match instr.func7 {
                0b0000000 => (rs1 >> (rs2 & 0x1F)),
                0b0100000 => ((rs1 as i64) >> (rs2 & 0x1F)) as u64,
                _ => 0,
            },

            0b110 => match instr.func7 {
                0b0000000 => rs1 | rs2,
                _ => 0,
            },

            0b111 => match instr.func7 {
                0b0000000 => rs1 & rs2,
                _ => 0,
            },

            _ => 0,
        }
    }

    fn op32(rs1: u64, rs2: u64, instr: isa::RType) -> u64 {
        match instr.func3 {
            0b000 => match instr.func7 {
                0b0000000 => ((rs1 as i32) + (rs2 as i32)) as i64 as u64,
                0b0100000 => ((rs1 as i32) - (rs2 as i32)) as i64 as u64,
                _ => 0,
            },

            0b001 => match instr.func7 {
                0b000000 => ((rs1 as u32) << (rs2 & 0x1F)) as u64,
                _ => 0,
            },

            0b101 => match instr.func7 {
                0b000000 => ((rs1 as u32) >> (rs2 & 0x1F)) as u64,
                0b010000 => ((rs1 as i32) >> (rs2 & 0x1F)) as i64 as u64,
                _ => 0,
            },
            _ => 0,
        }
    }

    fn op_imm(rs1: u64, instr: isa::IType) -> u64 {
        let extended_imm = extend_12(instr.imm);
        let control: u8 = ((instr.imm >> 6) & 0x3F) as u8;
        match instr.func3 {
            0b000 => rs1 + extended_imm,
            0b010 => ((rs1 as i64) < (extended_imm as i64)) as u64,
            0b011 => (rs1 < extended_imm) as u64,
            0b100 => rs1 ^ extended_imm,
            0b110 => rs1 | extended_imm,
            0b111 => rs1 & extended_imm,
            0b001 => rs1 << (extended_imm & 0x1F),
            0b101 => match control {
                0b0000000 => (rs1 >> (instr.imm & 0x3F)),
                _ => 0,
            },

            _ => 0,
        }
    }

    fn op_imm_32(rs1: u64, instr: isa::IType) -> u64 {
        let extended_imm: u32 = extend_12(instr.imm) as u32;
        let control: u8 = ((instr.imm >> 6) & 0x3F) as u8;

        match instr.func3 {
            0b000 => ((rs1 as i32) + (extended_imm as i32)) as u64,
            0b001 => ((rs1 as u32) << (extended_imm & 0x1F)) as u64,
            0b101 => match control {
                0b0000000 => ((rs1 as u32) >> (instr.imm & 0x1F)) as u64,
                0b0100000 => ((rs1 as i32) >> (instr.imm & 0x1F)) as u64,
                _ => 0,
            },
            _ => 0,
        }
    }

    fn load(rs1: u64, instr: isa::IType) -> u64 {
        (rs1 + (instr.imm as u64))
    }

    fn extend_12(val: u16) -> u64 {
        if ((val >> 12) & 1 == 1) {
            (val as u64) & 0xFFFFFFFFFFFFF000
        } else {
            val as u64
        }
    }

    fn misc_mem() -> u64 {
        0
    }

    fn system() -> u64 {
        0
    }

    fn jalr(rs1: u64, instr: isa::IType) -> u64 {
        let extended_imm: u64 = extend_12(instr.imm);
        extended_imm + rs1
    }
}
