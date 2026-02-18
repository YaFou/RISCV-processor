use std::collections::HashMap;

use crate::ast::Instruction;
use crate::ast::Instruction::*;
use crate::ast::Program;
use crate::ast::RelativeLabelDirection;
use crate::ast::Symbol;

pub fn compile(program: Program) -> Vec<u32> {
    program
        .instructions
        .clone()
        .into_iter()
        .enumerate()
        .map(|(index, instruction)| replace_labels(&program, index as u32, instruction))
        .map(compile_instruction)
        .collect()
}

fn get_relative_label_offset(
    relative_labels: &HashMap<u32, Vec<u32>>,
    index: u32,
    number: u32,
    direction: RelativeLabelDirection,
) -> Symbol {
    let positions = relative_labels.get(&number).unwrap();

    match direction {
        RelativeLabelDirection::Backward => {
            let mut last: Option<&u32> = None;

            for pos in positions {
                if *pos > index {
                    match last {
                        None => panic!(),
                        Some(pos) => {
                            return Symbol::Offset(
                                4_u32.overflowing_mul(pos.overflowing_sub(index).0).0,
                            );
                        }
                    }
                }

                last = Some(pos)
            }

            if let Some(pos) = last {
                return Symbol::Offset(4_u32.overflowing_mul(pos.overflowing_sub(index).0).0);
            }
        }
        RelativeLabelDirection::Forward => {
            for pos in positions {
                if *pos > index {
                    return Symbol::Offset(4_u32.overflowing_mul(pos.overflowing_sub(index).0).0);
                }
            }
        }
    }

    unreachable!()
}

fn replace_labels<'a>(
    program: &'a Program,
    index: u32,
    instruction: Instruction<'a>,
) -> Instruction<'a> {
    macro_rules! label_offset {
        ($label:expr) => {
            Symbol::Offset(
                4_u32
                    .overflowing_mul(program.labels.get($label).unwrap().overflowing_sub(index).0)
                    .0,
            )
        };
    }

    macro_rules! relative_label_offset {
        ($number:expr, $direction:expr) => {
            get_relative_label_offset(&program.relative_labels, index, $number, $direction)
        };
    }

    match instruction {
        Jal(rd, Symbol::Label(label)) => Jal(rd, label_offset!(label)),
        Beq(rs1, rs2, Symbol::Label(label)) => Beq(rs1, rs2, label_offset!(label)),
        Bne(rs1, rs2, Symbol::Label(label)) => Bne(rs1, rs2, label_offset!(label)),
        Blt(rs1, rs2, Symbol::Label(label)) => Blt(rs1, rs2, label_offset!(label)),
        Bge(rs1, rs2, Symbol::Label(label)) => Bge(rs1, rs2, label_offset!(label)),
        Bltu(rs1, rs2, Symbol::Label(label)) => Bltu(rs1, rs2, label_offset!(label)),
        Bgeu(rs1, rs2, Symbol::Label(label)) => Bgeu(rs1, rs2, label_offset!(label)),
        Jal(rd, Symbol::RelativeLabel(number, direction)) => {
            Jal(rd, relative_label_offset!(number, direction))
        }
        Beq(rs1, rs2, Symbol::RelativeLabel(number, direction)) => {
            Beq(rs1, rs2, relative_label_offset!(number, direction))
        }
        Bne(rs1, rs2, Symbol::RelativeLabel(number, direction)) => {
            Bne(rs1, rs2, relative_label_offset!(number, direction))
        }
        Blt(rs1, rs2, Symbol::RelativeLabel(number, direction)) => {
            Blt(rs1, rs2, relative_label_offset!(number, direction))
        }
        Bge(rs1, rs2, Symbol::RelativeLabel(number, direction)) => {
            Bge(rs1, rs2, relative_label_offset!(number, direction))
        }
        Bltu(rs1, rs2, Symbol::RelativeLabel(number, direction)) => {
            Bltu(rs1, rs2, relative_label_offset!(number, direction))
        }
        Bgeu(rs1, rs2, Symbol::RelativeLabel(number, direction)) => {
            Bgeu(rs1, rs2, relative_label_offset!(number, direction))
        }
        _ => instruction,
    }
}

fn compile_instruction(instruction: Instruction) -> u32 {
    match instruction {
        Lui(rd, imm) => utype(0b0110111, rd, imm),
        Auipc(rd, imm) => utype(0b0010111, rd, imm),
        Addi(rd, rs, imm) => itype(0b0010011, rd, 0b000, rs, imm),
        Slti(rd, rs, imm) => itype(0b0010011, rd, 0b010, rs, imm),
        Sltiu(rd, rs, imm) => itype(0b0010011, rd, 0b011, rs, imm),
        Xori(rd, rs, imm) => itype(0b0010011, rd, 0b100, rs, imm),
        Ori(rd, rs, imm) => itype(0b0010011, rd, 0b110, rs, imm),
        Andi(rd, rs, imm) => itype(0b0010011, rd, 0b111, rs, imm),
        Slli(rd, rs, imm) => rtype(0b0010011, rd, 0b001, rs, imm, 0b0000000),
        Srli(rd, rs, imm) => rtype(0b0010011, rd, 0b101, rs, imm, 0b0000000),
        Srai(rd, rs, imm) => rtype(0b0010011, rd, 0b101, rs, imm, 0b0100000),
        Add(rd, rs1, rs2) => rtype(0b0110011, rd, 0b000, rs1, rs2, 0b0000000),
        Sub(rd, rs1, rs2) => rtype(0b0110011, rd, 0b000, rs1, rs2, 0b0100000),
        Sll(rd, rs1, rs2) => rtype(0b0110011, rd, 0b001, rs1, rs2, 0b0000000),
        Slt(rd, rs1, rs2) => rtype(0b0110011, rd, 0b010, rs1, rs2, 0b0000000),
        Sltu(rd, rs1, rs2) => rtype(0b0110011, rd, 0b011, rs1, rs2, 0b0000000),
        Xor(rd, rs1, rs2) => rtype(0b0110011, rd, 0b100, rs1, rs2, 0b0000000),
        Srl(rd, rs1, rs2) => rtype(0b0110011, rd, 0b101, rs1, rs2, 0b0000000),
        Sra(rd, rs1, rs2) => rtype(0b0110011, rd, 0b101, rs1, rs2, 0b0100000),
        Or(rd, rs1, rs2) => rtype(0b0110011, rd, 0b110, rs1, rs2, 0b0000000),
        And(rd, rs1, rs2) => rtype(0b0110011, rd, 0b111, rs1, rs2, 0b0000000),
        Lb(rd, imm, rs) => itype(0b0000011, rd, 0b000, rs, imm),
        Lh(rd, imm, rs) => itype(0b0000011, rd, 0b001, rs, imm),
        Lw(rd, imm, rs) => itype(0b0000011, rd, 0b010, rs, imm),
        Lbu(rd, imm, rs) => itype(0b0000011, rd, 0b100, rs, imm),
        Lhu(rd, imm, rs) => itype(0b0000011, rd, 0b101, rs, imm),
        Sb(rs2, imm, rs1) => stype(0b0100011, imm, 0b000, rs1, rs2),
        Sh(rs2, imm, rs1) => stype(0b0100011, imm, 0b001, rs1, rs2),
        Sw(rs2, imm, rs1) => stype(0b0100011, imm, 0b010, rs1, rs2),
        Jal(rd, Symbol::Offset(imm)) => {
            0b1101111
                + shift_and_mask(rd, 7, 11)
                + shift_and_mask(imm >> 12, 12, 19)
                + shift_and_mask(imm >> 11, 20, 20)
                + shift_and_mask(imm >> 1, 21, 30)
                + shift_and_mask(imm >> 20, 31, 31)
        }
        Jalr(rd, imm, rs1) => itype(0b1100111, rd, 0b000, rs1, imm),
        Beq(rs1, rs2, Symbol::Offset(imm)) => btype(0b1100011, imm, 0b000, rs1, rs2),
        Bne(rs1, rs2, Symbol::Offset(imm)) => btype(0b1100011, imm, 0b001, rs1, rs2),
        Blt(rs1, rs2, Symbol::Offset(imm)) => btype(0b1100011, imm, 0b100, rs1, rs2),
        Bge(rs1, rs2, Symbol::Offset(imm)) => btype(0b1100011, imm, 0b101, rs1, rs2),
        Bltu(rs1, rs2, Symbol::Offset(imm)) => btype(0b1100011, imm, 0b110, rs1, rs2),
        Bgeu(rs1, rs2, Symbol::Offset(imm)) => btype(0b1100011, imm, 0b111, rs1, rs2),
        _ => unreachable!(),
    }
}

fn rtype(opcode: u32, rd: u32, funct3: u32, rs1: u32, rs2: u32, funct7: u32) -> u32 {
    shift_and_mask(opcode, 0, 6)
        + shift_and_mask(rd, 7, 11)
        + shift_and_mask(funct3, 12, 14)
        + shift_and_mask(rs1, 15, 19)
        + shift_and_mask(rs2, 20, 24)
        + shift_and_mask(funct7, 25, 31)
}

fn itype(opcode: u32, rd: u32, funct3: u32, rs1: u32, imm: u32) -> u32 {
    shift_and_mask(opcode, 0, 6)
        + shift_and_mask(rd, 7, 11)
        + shift_and_mask(funct3, 12, 14)
        + shift_and_mask(rs1, 15, 19)
        + shift_and_mask(imm, 20, 31)
}

fn stype(opcode: u32, imm: u32, funct3: u32, rs1: u32, rs2: u32) -> u32 {
    shift_and_mask(opcode, 0, 6)
        + shift_and_mask(imm, 7, 11)
        + shift_and_mask(funct3, 12, 14)
        + shift_and_mask(rs1, 15, 19)
        + shift_and_mask(rs2, 20, 24)
        + shift_and_mask(imm >> 5, 25, 31)
}

fn btype(opcode: u32, imm: u32, funct3: u32, rs1: u32, rs2: u32) -> u32 {
    shift_and_mask(opcode, 0, 6)
        + shift_and_mask(imm >> 11, 7, 7)
        + shift_and_mask(imm >> 1, 8, 11)
        + shift_and_mask(funct3, 12, 14)
        + shift_and_mask(rs1, 15, 19)
        + shift_and_mask(rs2, 20, 24)
        + shift_and_mask(imm >> 5, 25, 30)
        + shift_and_mask(imm >> 12, 31, 31)
}

fn utype(opcode: u32, rd: u32, imm: u32) -> u32 {
    shift_and_mask(opcode, 0, 6) + shift_and_mask(rd, 7, 11) + shift_and_mask(imm, 12, 31)
}

fn shift_and_mask(data: u32, start: u32, end: u32) -> u32 {
    (data & ((1 << (end - start + 1)) - 1)) << start
}
