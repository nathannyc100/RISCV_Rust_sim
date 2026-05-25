mod alu {
    use crate::isa;

    pub fn rtype(rs1: u64, rs2: u64, instr: isa::Instr) -> u64 {
        match instr.op_type {
            isa::OpType::OP(rtype) => op(rs1, rs2, rtype),
            isa::OpType::OP_32(rtype) => op32(rs1, rs2, rtype),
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
}
