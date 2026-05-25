//RType
//IType
//SType
//BType
//UType
//JType
//

#[derive(Debug)]
pub struct RType {
    pub op: u8,
    pub rd: u8,
    pub func3: u8,
    pub rs1: u8,
    pub rs2: u8,
    pub func7: u8,
}

impl RType {
    pub fn new(instr: u32) -> Self {
        Self {
            op: (instr & 0x7F) as u8,
            rd: ((instr >> 7) & 0x1F) as u8,
            func3: ((instr >> 12) & 0x7) as u8,
            rs1: ((instr >> 15) & 0x1F) as u8,
            rs2: ((instr >> 20) & 0x1F) as u8,
            func7: ((instr >> 25) & 0x7F) as u8,
        }
    }
}

#[derive(Debug)]
pub struct R4Type {
    pub op: u8,
    pub rd: u8,
    pub func3: u8,
    pub rs1: u8,
    pub rs2: u8,
    pub func2: u8,
    pub rs3: u8,
}

impl R4Type {
    pub fn new(instr: u32) -> Self {
        Self {
            op: (instr & 0x7F) as u8,
            rd: ((instr >> 7) & 0x1F) as u8,
            func3: ((instr >> 12) & 0x7) as u8,
            rs1: ((instr >> 15) & 0x1F) as u8,
            rs2: ((instr >> 20) & 0x1F) as u8,
            func2: ((instr >> 25) & 0x3) as u8,
            rs3: ((instr >> 27) & 0x1F) as u8,
        }
    }
}

#[derive(Debug)]
pub struct IType {
    pub op: u8,
    pub rd: u8,
    pub func3: u8,
    pub rs1: u8,
    pub imm: u16,
}

impl IType {
    pub fn new(instr: u32) -> Self {
        Self {
            op: (instr & 0x7F) as u8,
            rd: ((instr >> 7) & 0x1F) as u8,
            func3: ((instr >> 12) & 0x7) as u8,
            rs1: ((instr >> 15) & 0x1F) as u8,
            imm: ((instr >> 20) & 0xFFF) as u16,
        }
    }
}

#[derive(Debug)]
pub struct SType {
    pub op: u8,
    pub func3: u8,
    pub rs1: u8,
    pub rs2: u8,
    pub imm: u16,
}

impl SType {
    pub fn new(instr: u32) -> Self {
        Self {
            op: (instr & 0x7F) as u8,
            func3: ((instr >> 12) & 0x7) as u8,
            rs1: ((instr >> 15) & 0x1F) as u8,
            rs2: ((instr >> 20) & 0x1F) as u8,
            imm: ((instr >> 7) & 0xF + (((instr >> 25) & 0x7F) << 5)) as u16,
        }
    }
}

#[derive(Debug)]
pub struct BType {
    pub op: u8,
    pub func3: u8,
    pub rs1: u8,
    pub rs2: u8,
    pub imm: u16,
}

impl BType {
    pub fn new(instr: u32) -> Self {
        Self {
            op: (instr & 0x7F) as u8,
            func3: ((instr >> 12) & 0x7) as u8,
            rs1: ((instr >> 15) & 0x1F) as u8,
            rs2: ((instr >> 20) & 0x1F) as u8,
            imm: ((((instr >> 7) & 0xF) << 1) + (((instr >> 25) & 0x7F) << 6)) as u16,
        }
    }
}

#[derive(Debug)]
pub struct UType {
    pub op: u8,
    pub rd: u8,
    pub imm: u32,
}

impl UType {
    pub fn new(instr: u32) -> Self {
        Self {
            op: (instr & 0x7F) as u8,
            rd: ((instr >> 7) & 0x7F) as u8,
            imm: (((instr >> 12) & 0xFFFFF) << 12) as u32,
        }
    }
}

#[derive(Debug)]
pub struct JType {
    pub op: u8,
    pub rd: u8,
    pub imm: u32,
}

impl JType {
    pub fn new(instr: u32) -> Self {
        Self {
            op: (instr & 0x7F) as u8,
            rd: ((instr >> 7) & 0x7F) as u8,
            imm: (((instr >> 12) & 0xFFFFF) << 12) as u32,
        }
    }
}

#[derive(Debug)]
pub struct OtherType {
    pub op: u8,
    pub data: u32,
}

impl OtherType {
    pub fn new(instr: u32) -> Self {
        Self {
            op: (instr & 0x7F) as u8,
            data: instr,
        }
    }
}

#[derive(Debug)]
pub enum Encoding {
    R(RType),
    R4(R4Type),
    I(IType),
    S(SType),
    B(BType),
    U(UType),
    J(JType),
    Other(OtherType),
}

#[derive(Debug)]
pub enum OpType {
    LOAD(IType),
    LOAP_FP(IType),
    Custom0(OtherType),
    MISC_MEM(IType),
    OP_IMM(IType),
    AUIPC(UType),
    OP_IMM_32(IType),
    STORE(SType),
    STORE_FP(SType),
    Custom1(OtherType),
    AMO(RType),
    OP(RType),
    LUI(UType),
    OP_32(RType),
    MADD(R4Type),
    MSUB(R4Type),
    NMSUB(R4Type),
    NMADD(R4Type),
    OP_FP(RType),
    OP_V(RType),
    Custom2(OtherType),
    BRANCH(BType),
    JALR(IType),
    JAL(JType),
    SYSTEM(IType),
    OP_VE(OtherType),
    Custom3(OtherType),
    Reserved(OtherType),
    Other(OtherType),
}

#[derive(Debug)]
pub struct Instr {
    pub op_type: OpType,
    pub encoding: Encoding,
}
