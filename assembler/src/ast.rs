use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub enum Instruction<'a> {
    Lui(u32, u32),              // LUI rd, imm
    Auipc(u32, u32),            // AUIPC rd, imm
    Addi(u32, u32, u32),        // ADDI rd, rs1, imm
    Slti(u32, u32, u32),        // SLTI rd, rs1, imm
    Sltiu(u32, u32, u32),       // SLTIU rd, rs1, imm
    Xori(u32, u32, u32),        // XORI rd, rs1, imm
    Ori(u32, u32, u32),         // ORI rd, rs1, imm
    Andi(u32, u32, u32),        // ANDI rd, rs1, imm
    Slli(u32, u32, u32),        // SLLI rd, rs1, imm
    Srli(u32, u32, u32),        // SRLI rd, rs1, imm
    Srai(u32, u32, u32),        // SRAI rd, rs1, imm
    Add(u32, u32, u32),         // ADD rd, rs1, rs2
    Sub(u32, u32, u32),         // SUB rd, rs1, rs2
    Sll(u32, u32, u32),         // SLL rd, rs1, rs2
    Slt(u32, u32, u32),         // SLT rd, rs1, rs2
    Sltu(u32, u32, u32),        // SLTU rd, rs1, rs2
    Xor(u32, u32, u32),         // XOR rd, rs1, rs2
    Srl(u32, u32, u32),         // SRL rd, rs1, rs2
    Sra(u32, u32, u32),         // SRA rd, rs1, rs2
    Or(u32, u32, u32),          // OR rd, rs1, rs2
    And(u32, u32, u32),         // AND rd, rs1, rs2
    Lb(u32, u32, u32),          // LB rd, offset(rs1)
    Lh(u32, u32, u32),          // LH rd, offset(rs1)
    Lw(u32, u32, u32),          // LW rd, offset(rs1)
    Lbu(u32, u32, u32),         // LBU rd, offset(rs1)
    Lhu(u32, u32, u32),         // LHU rd, offset(rs1)
    Sb(u32, u32, u32),          // SB rs2, offset(rs1)
    Sh(u32, u32, u32),          // SH rs2, offset(rs1)
    Sw(u32, u32, u32),          // SW rs2, offset(rs1)
    Jal(u32, Symbol<'a>),       // JAL rd, offset
    Jalr(u32, u32, u32),        // JALR rd, offset(rs1)
    Beq(u32, u32, Symbol<'a>),  // BEQ rs1, rs2, offset
    Bne(u32, u32, Symbol<'a>),  // BNE rs1, rs2, offset
    Blt(u32, u32, Symbol<'a>),  // BLT rs1, rs2, offset
    Bge(u32, u32, Symbol<'a>),  // BGE rs1, rs2, offset
    Bltu(u32, u32, Symbol<'a>), // BLTU rs1, rs2, offset
    Bgeu(u32, u32, Symbol<'a>), // BGEU rs1, rs2, offset
}

#[derive(Debug, Clone, Copy)]
pub enum RelativeLabelDirection {
    Backward,
    Forward,
}

#[derive(Debug, Clone, Copy)]
pub enum Symbol<'a> {
    Offset(u32),
    Label(&'a str),
    RelativeLabel(u32, RelativeLabelDirection),
}

#[derive(Debug)]
pub struct Program<'a> {
    pub instructions: Vec<Instruction<'a>>,
    pub labels: HashMap<&'a str, u32>,
    pub relative_labels: HashMap<u32, Vec<u32>>,
}

impl<'a> Program<'a> {
    pub fn new(
        instructions: Vec<Instruction<'a>>,
        labels: HashMap<&'a str, u32>,
        relative_labels: HashMap<u32, Vec<u32>>,
    ) -> Self {
        Self {
            instructions,
            labels,
            relative_labels,
        }
    }
}
