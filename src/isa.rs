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
    LOAD,
    LOAP_FP,
    Custom0,
    MISC_MEM,
    OP_IMM,
    AUIPC,
    OP_IMM_32,
    STORE,
    STORE_FP,
    Custom1,
    AMO,
    OP,
    LUI,
    OP_32,
    MADD,
    MSUB,
    NMSUB,
    NMADD,
    OP_FP,
    OP_V,
    Custom2,
    BRANCH,
    JALR,
    JAL,
    SYSTEM,
    OP_VE,
    Custom3,
    Reserved,
    Other,
}

/*
    LOAD,           I
    LOAP_FP,        I
    Custom0,
    MISC_MEM,       I
    OP_IMM,         I
    AUIPC,          U
    OP_IMM_32,      I
    STORE,          S
    STORE_FP,       S
    Custom1,
    AMO,            R
    OP,             R
    LUI,            U
    OP_32,          R
    MADD,           R4
    MSUB,           R4
    NMSUB,          R4
    NMADD,          R4
    OP_FP,          R
    OP_V,           R
    Custom2,
    BRANCH,         B
    JALR,           I
    JAL,            J
    SYSTEM,         I
    OP_VE,
    Custom3,
    Reserved,
    Other,
*/

#[derive(Debug)]
pub struct Instr {
    pub op_type: OpType,
    pub encoding: Encoding,
}
