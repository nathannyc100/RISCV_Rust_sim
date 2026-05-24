pub mod decode {
    use crate::isa;

    pub fn decode(instr_hex: u32) -> isa::Instr {
        let opcode: u8 = (instr_hex & 0x7F) as u8;

        let op_type = match opcode {
            //00
            0x03 => isa::OpType::LOAD,
            0x07 => isa::OpType::LOAP_FP,
            0x0B => isa::OpType::Custom0,
            0x0F => isa::OpType::MISC_MEM,
            0x13 => isa::OpType::OP_IMM,
            0x17 => isa::OpType::AUIPC,
            0x1B => isa::OpType::OP_IMM_32,
            0x1F => isa::OpType::Reserved,
            //01
            0x23 => isa::OpType::STORE,
            0x27 => isa::OpType::STORE_FP,
            0x2B => isa::OpType::Custom1,
            0x2F => isa::OpType::AMO,
            0x33 => isa::OpType::OP,
            0x37 => isa::OpType::LUI,
            0x3B => isa::OpType::OP_32,
            0x3F => isa::OpType::Reserved,
            //10
            0x43 => isa::OpType::MADD,
            0x47 => isa::OpType::MSUB,
            0x4B => isa::OpType::NMSUB,
            0x4F => isa::OpType::NMADD,
            0x53 => isa::OpType::OP_FP,
            0x57 => isa::OpType::OP_V,
            0x5B => isa::OpType::Custom2,
            0x5F => isa::OpType::Reserved,
            //11
            0x63 => isa::OpType::BRANCH,
            0x67 => isa::OpType::JALR,
            0x6B => isa::OpType::Reserved,
            0x6F => isa::OpType::JAL,
            0x73 => isa::OpType::SYSTEM,
            0x77 => isa::OpType::OP_VE,
            0x7B => isa::OpType::Custom3,
            0x7F => isa::OpType::Reserved,

            _ => isa::OpType::Other,
        };

        let encoding = match opcode {
            0x2F | 0x33 | 0x3B | 0x53 | 0x57                => isa::Encoding::R(isa::RType::new(instr_hex)),
            0x43 | 0x47 | 0x4B | 0x4F                       => isa::Encoding::R4(isa::R4Type::new(instr_hex)),
            0x03 | 0x07 | 0x0F | 0x13 | 0x1B | 0x67 | 0x73  => isa::Encoding::I(isa::IType::new(instr_hex)),
            0x23 | 0x27                                     => isa::Encoding::S(isa::SType::new(instr_hex)),
            0x63                                            => isa::Encoding::B(isa::BType::new(instr_hex)),
            0x17 | 0x37                                     => isa::Encoding::U(isa::UType::new(instr_hex)),
            0x6F                                            => isa::Encoding::J(isa::JType::new(instr_hex)),
            _ => isa::Encoding::Other(isa::OtherType::new(instr_hex)),
        };

        let instr = isa::Instr { op_type, encoding };

        return instr;
    }
}
