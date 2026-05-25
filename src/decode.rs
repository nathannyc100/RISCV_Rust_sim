pub mod decode {
    use std::arch::aarch64::int16x4_t;

    use crate::isa::{self, IType, Instr, OtherType};

    pub fn decode(instr_hex: u32) -> isa::Instr {
        let opcode: u8 = (instr_hex & 0x7F) as u8;

        let op_type = match opcode {
            //00
            0x03 => isa::OpType::LOAD(isa::IType::new(instr_hex)),
            0x07 => isa::OpType::LOAP_FP(isa::IType::new(instr_hex)),
            0x0B => isa::OpType::Custom0(isa::OtherType::new(instr_hex)),
            0x0F => isa::OpType::MISC_MEM(isa::IType::new(instr_hex)),
            0x13 => isa::OpType::OP_IMM(isa::IType::new(instr_hex)),
            0x17 => isa::OpType::AUIPC(isa::UType::new(instr_hex)),
            0x1B => isa::OpType::OP_IMM_32(isa::IType::new(instr_hex)),
            0x1F => isa::OpType::Reserved(isa::OtherType::new(instr_hex)),
            //01
            0x23 => isa::OpType::STORE(isa::SType::new(instr_hex)),
            0x27 => isa::OpType::STORE_FP(isa::SType::new(instr_hex)),
            0x2B => isa::OpType::Custom1(isa::OtherType::new(instr_hex)),
            0x2F => isa::OpType::AMO(isa::RType::new(instr_hex)),
            0x33 => isa::OpType::OP(isa::RType::new(instr_hex)),
            0x37 => isa::OpType::LUI(isa::UType::new(instr_hex)),
            0x3B => isa::OpType::OP_32(isa::RType::new(instr_hex)),
            0x3F => isa::OpType::Reserved(isa::OtherType::new(instr_hex)),
            //10
            0x43 => isa::OpType::MADD(isa::R4Type::new(instr_hex)),
            0x47 => isa::OpType::MSUB(isa::R4Type::new(instr_hex)),
            0x4B => isa::OpType::NMSUB(isa::R4Type::new(instr_hex)),
            0x4F => isa::OpType::NMADD(isa::R4Type::new(instr_hex)),
            0x53 => isa::OpType::OP_FP(isa::RType::new(instr_hex)),
            0x57 => isa::OpType::OP_V(isa::RType::new(instr_hex)),
            0x5B => isa::OpType::Custom2(isa::OtherType::new(instr_hex)),
            0x5F => isa::OpType::Reserved(isa::OtherType::new(instr_hex)),
            //11
            0x63 => isa::OpType::BRANCH(isa::BType::new(instr_hex)),
            0x67 => isa::OpType::JALR(isa::IType::new(instr_hex)),
            0x6B => isa::OpType::Reserved(isa::OtherType::new(instr_hex)),
            0x6F => isa::OpType::JAL(isa::JType::new(instr_hex)),
            0x73 => isa::OpType::SYSTEM(isa::IType::new(instr_hex)),
            0x77 => isa::OpType::OP_VE(isa::OtherType::new(instr_hex)),
            0x7B => isa::OpType::Custom3(isa::OtherType::new(instr_hex)),
            0x7F => isa::OpType::Reserved(isa::OtherType::new(instr_hex)),

            _ => isa::OpType::Other(isa::OtherType::new(instr_hex)),
        };

        let encoding = match opcode {
            0x2F | 0x33 | 0x3B | 0x53 | 0x57 => isa::Encoding::R(isa::RType::new(instr_hex)),
            0x43 | 0x47 | 0x4B | 0x4F => isa::Encoding::R4(isa::R4Type::new(instr_hex)),
            0x03 | 0x07 | 0x0F | 0x13 | 0x1B | 0x67 | 0x73 => {
                isa::Encoding::I(isa::IType::new(instr_hex))
            }
            0x23 | 0x27 => isa::Encoding::S(isa::SType::new(instr_hex)),
            0x63 => isa::Encoding::B(isa::BType::new(instr_hex)),
            0x17 | 0x37 => isa::Encoding::U(isa::UType::new(instr_hex)),
            0x6F => isa::Encoding::J(isa::JType::new(instr_hex)),
            _ => isa::Encoding::Other(isa::OtherType::new(instr_hex)),
        };

        let instr = isa::Instr { op_type, encoding };

        return instr;
    }
}
