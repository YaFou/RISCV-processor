use std::collections::HashMap;

use crate::ast::{Instruction, Program, Symbol};
use crate::ast::{Instruction::*, RelativeLabelDirection};
use pest::iterators::Pair;
use pest::{Parser, error::Error, iterators::Pairs};
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "grammar.pest"]
struct AssemblyParser;

pub fn parse(content: &str, load_bubbles: bool) -> Result<Program, Box<Error<Rule>>> {
    let mut raw_ast = AssemblyParser::parse(Rule::program, content)?;

    if let Some(pair) = raw_ast.next() {
        if pair.as_rule() == Rule::program {
            return Ok(parse_program(pair.into_inner(), load_bubbles));
        }
    }

    unreachable!()
}

fn parse_program(raw_instructions: Pairs<'_, Rule>, load_bubbles: bool) -> Program {
    let mut instructions: Vec<Instruction> = Vec::new();
    let mut labels = HashMap::new();
    let mut relative_labels: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut index = 0;

    for pair in raw_instructions {
        match pair.as_rule() {
            Rule::decimal_number => {
                // relative label
                let number = pair.as_str().parse::<u32>().unwrap();

                match relative_labels.remove(&number) {
                    Some(mut positions) => {
                        positions.push(index);
                        let _ = relative_labels.insert(number, positions);
                    }
                    None => {
                        let _ = relative_labels.insert(number, vec![index]);
                    }
                }
            }
            Rule::label => {
                let _ = labels.insert(pair.as_str(), index);
            }
            Rule::instruction => {
                let instructions_count =
                    parse_instruction(&mut instructions, pair.into_inner(), load_bubbles);
                index += instructions_count;
            }
            Rule::EOI => {}
            _ => unreachable!(),
        }
    }

    Program::new(instructions, labels, relative_labels)
}

macro_rules! reg {
    ($inner_rules:expr) => {
        parse_register($inner_rules.next().unwrap())
    };
}

macro_rules! num {
    ($inner_rules:expr) => {
        parse_number($inner_rules.next().unwrap())
    };
}

macro_rules! symbol {
    ($inner_rules:expr) => {
        parse_symbol($inner_rules.next().unwrap())
    };
}

macro_rules! ins_reg_reg_num {
    ($pair:expr, $instructions:expr, $type:expr) => {{
        let mut inner_rules = $pair.into_inner();
        let rd = reg!(inner_rules);
        let rs1 = reg!(inner_rules);
        let imm = num!(inner_rules);
        $instructions.push($type(rd, rs1, imm));
    }};
}

macro_rules! ins_reg_reg_symbol {
    ($pair:expr, $instructions:expr, $type:expr) => {{
        let mut inner_rules = $pair.into_inner();
        let rd = reg!(inner_rules);
        let rs = reg!(inner_rules);
        let symbol = symbol!(inner_rules);
        $instructions.push($type(rd, rs, symbol));
    }};
}

macro_rules! ins_reg_reg_reg {
    ($pair:expr, $instructions:expr, $type:expr) => {{
        let mut inner_rules = $pair.into_inner();
        let rd = reg!(inner_rules);
        let rs1 = reg!(inner_rules);
        let rs2 = reg!(inner_rules);
        $instructions.push($type(rd, rs1, rs2));
    }};
}

macro_rules! ins_reg_offreg {
    ($pair:expr, $instructions:expr, $type:expr) => {{
        let mut inner_rules = $pair.into_inner();
        let rd = reg!(inner_rules);
        let (imm, rs1) = parse_offsetreg(inner_rules);
        $instructions.push($type(rd, imm, rs1));
    }};
}

macro_rules! ins_reg_num {
    ($pair:expr, $instructions:expr, $type:expr) => {{
        let mut inner_rules = $pair.into_inner();
        let rd = reg!(inner_rules);
        let imm = num!(inner_rules);
        $instructions.push($type(rd, imm));
    }};
}

fn parse_offsetreg(mut inner_rules: Pairs<'_, Rule>) -> (u32, u32) {
    let next = inner_rules.next().unwrap();

    match next.as_rule() {
        Rule::number => match inner_rules.next() {
            Some(rs) => (parse_number(next), parse_register(rs)),
            None => (parse_number(next), 0),
        },
        Rule::register => (0, parse_register(next)),
        _ => unreachable!(),
    }
}

macro_rules! bubble_if_same_register {
    ($instructions:expr, $rd:expr, $rs:expr, $insert_nop:expr) => {
        if (*$rd == $rs) {
            $instructions.push(Addi(0, 0, 0));
            $insert_nop = true;
        }
    };
    ($instructions:expr, $rd:expr, $rs1:expr, $rs2:expr, $insert_nop:expr) => {
        if (*$rd == $rs1 || *$rd == $rs2) {
            $instructions.push(Addi(0, 0, 0));
            $insert_nop = true;
        }
    };
}

fn parse_instruction<'a>(
    instructions: &mut Vec<Instruction<'a>>,
    instruction: Pairs<'a, Rule>,
    load_bubbles: bool,
) -> u32 {
    for pair in instruction {
        match pair.as_rule() {
            Rule::lui => ins_reg_num!(pair, instructions, Lui),
            Rule::auipc => ins_reg_num!(pair, instructions, Auipc),
            Rule::nop => instructions.push(Addi(0, 0, 0)),
            Rule::li => {
                let mut inner_rules = pair.into_inner();
                let rd = reg!(inner_rules);
                let imm = num!(inner_rules);

                if imm >= 1 << 12 {
                    let upper = imm >> 12;
                    let lower = imm & ((1 << 12) - 1);

                    if lower >= 1 << 11 {
                        instructions.push(Lui(rd, upper + 1));
                    } else {
                        instructions.push(Lui(rd, upper));
                    }

                    if lower != 0 {
                        instructions.push(Addi(rd, rd, imm));
                    }
                } else {
                    instructions.push(Addi(rd, 0, imm));
                }
            }
            Rule::mv => {
                let mut inner_rules = pair.into_inner();
                let rd = reg!(inner_rules);
                let rs1 = reg!(inner_rules);
                instructions.push(Addi(rd, rs1, 0));
            }

            // Arithmetic
            Rule::addi => ins_reg_reg_num!(pair, instructions, Addi),
            Rule::slti => ins_reg_reg_num!(pair, instructions, Slti),
            Rule::sltiu => ins_reg_reg_num!(pair, instructions, Sltiu),
            Rule::xori => ins_reg_reg_num!(pair, instructions, Xori),
            Rule::ori => ins_reg_reg_num!(pair, instructions, Ori),
            Rule::andi => ins_reg_reg_num!(pair, instructions, Andi),
            Rule::slli => ins_reg_reg_num!(pair, instructions, Slli),
            Rule::srli => ins_reg_reg_num!(pair, instructions, Srli),
            Rule::srai => ins_reg_reg_num!(pair, instructions, Srai),
            Rule::add => ins_reg_reg_reg!(pair, instructions, Add),
            Rule::sub => ins_reg_reg_reg!(pair, instructions, Sub),
            Rule::sll => ins_reg_reg_reg!(pair, instructions, Sll),
            Rule::slt => ins_reg_reg_reg!(pair, instructions, Slt),
            Rule::sltu => ins_reg_reg_reg!(pair, instructions, Sltu),
            Rule::xor => ins_reg_reg_reg!(pair, instructions, Xor),
            Rule::srl => ins_reg_reg_reg!(pair, instructions, Srl),
            Rule::sra => ins_reg_reg_reg!(pair, instructions, Sra),
            Rule::or => ins_reg_reg_reg!(pair, instructions, Or),
            Rule::and => ins_reg_reg_reg!(pair, instructions, And),
            Rule::not => {
                let mut inner_rules = pair.into_inner();
                let rd = reg!(inner_rules);
                let rs = reg!(inner_rules);
                instructions.push(Xori(rd, rs, u32::MAX));
            }
            Rule::neg => {
                let mut inner_rules = pair.into_inner();
                let rd = reg!(inner_rules);
                let rs = reg!(inner_rules);
                instructions.push(Sub(rd, 0, rs));
            }
            Rule::seqz => {
                let mut inner_rules = pair.into_inner();
                let rd = reg!(inner_rules);
                let rs = reg!(inner_rules);
                instructions.push(Sltiu(rd, rs, 1));
            }
            Rule::snez => {
                let mut inner_rules = pair.into_inner();
                let rd = reg!(inner_rules);
                let rs = reg!(inner_rules);
                instructions.push(Sltu(rd, 0, rs));
            }
            Rule::sltz => {
                let mut inner_rules = pair.into_inner();
                let rd = reg!(inner_rules);
                let rs = reg!(inner_rules);
                instructions.push(Slt(rd, rs, 0));
            }
            Rule::sgtz => {
                let mut inner_rules = pair.into_inner();
                let rd = reg!(inner_rules);
                let rs = reg!(inner_rules);
                instructions.push(Slt(rd, 0, rs));
            }
            Rule::inc => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                instructions.push(Addi(rs1, rs1, 1));
            }
            Rule::dec => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                instructions.push(Addi(rs1, rs1, u32::MAX));
            }

            // Memory
            Rule::lb => ins_reg_offreg!(pair, instructions, Lb),
            Rule::lh => ins_reg_offreg!(pair, instructions, Lh),
            Rule::lw => ins_reg_offreg!(pair, instructions, Lw),
            Rule::lbu => ins_reg_offreg!(pair, instructions, Lbu),
            Rule::lhu => ins_reg_offreg!(pair, instructions, Lhu),
            Rule::sb => ins_reg_offreg!(pair, instructions, Sb),
            Rule::sh => ins_reg_offreg!(pair, instructions, Sh),
            Rule::sw => ins_reg_offreg!(pair, instructions, Sw),

            // Jumps
            Rule::jal => {
                let mut inner_rules = pair.into_inner();
                let rd = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Jal(rd, symbol));
            }
            Rule::jalr => ins_reg_offreg!(pair, instructions, Jalr),
            Rule::j => {
                let mut inner_rules = pair.into_inner();
                let symbol = symbol!(inner_rules);
                instructions.push(Jal(0, symbol));
            }
            Rule::jr => {
                let inner_rules = pair.into_inner();
                let (imm, rs) = parse_offsetreg(inner_rules);
                instructions.push(Jalr(0, imm, rs));
            }
            Rule::call => {
                let mut inner_rules = pair.into_inner();
                let symbol = symbol!(inner_rules);
                instructions.push(Jal(1, symbol));
            }
            Rule::ret => {
                instructions.push(Jalr(0, 0, 1));
            }

            Rule::beq => ins_reg_reg_symbol!(pair, instructions, Beq),
            Rule::bne => ins_reg_reg_symbol!(pair, instructions, Bne),
            Rule::blt => ins_reg_reg_symbol!(pair, instructions, Blt),
            Rule::bge => ins_reg_reg_symbol!(pair, instructions, Bge),
            Rule::bltu => ins_reg_reg_symbol!(pair, instructions, Bltu),
            Rule::bgeu => ins_reg_reg_symbol!(pair, instructions, Bgeu),
            Rule::beqz => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Beq(rs1, 0, symbol));
            }
            Rule::bnez => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Bne(rs1, 0, symbol));
            }
            Rule::blez => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Bge(0, rs1, symbol));
            }
            Rule::bgez => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Bge(rs1, 0, symbol));
            }
            Rule::bltz => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Blt(rs1, 0, symbol));
            }
            Rule::bgtz => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Blt(0, rs1, symbol));
            }
            Rule::bgt => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                let rs2 = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Blt(rs2, rs1, symbol));
            }
            Rule::ble => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                let rs2 = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Bge(rs2, rs1, symbol));
            }
            Rule::bgtu => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                let rs2 = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Bltu(rs2, rs1, symbol));
            }
            Rule::bleu => {
                let mut inner_rules = pair.into_inner();
                let rs1 = reg!(inner_rules);
                let rs2 = reg!(inner_rules);
                let symbol = symbol!(inner_rules);
                instructions.push(Bgeu(rs2, rs1, symbol));
            }
            _ => unreachable!(),
        }
    }

    if load_bubbles && instructions.len() >= 2 {
        let cloned_instructions = instructions.clone();
        let last = cloned_instructions.get(instructions.len() - 2);
        let mut insert_nop = false;

        match last {
            Some(Lb(rd, _, _)) | Some(Lh(rd, _, _)) | Some(Lw(rd, _, _)) => {
                let current = instructions.pop();

                match current {
                    Some(Addi(_, rs1, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Slti(_, rs1, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Sltiu(_, rs1, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Xori(_, rs1, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Ori(_, rs1, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Andi(_, rs1, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Slli(_, rs1, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Srli(_, rs1, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Srai(_, rs1, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Add(_, rs1, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Sub(_, rs1, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Sll(_, rs1, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Slt(_, rs1, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Sltu(_, rs1, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Xor(_, rs1, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Srl(_, rs1, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Sra(_, rs1, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Or(_, rs1, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(And(_, rs1, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Lb(_, _, rs1)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Lh(_, _, rs1)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Lw(_, _, rs1)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Lbu(_, _, rs1)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Lhu(_, _, rs1)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Sb(rs1, _, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Sh(rs1, _, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Sw(rs1, _, rs2)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Jalr(_, _, rs1)) => {
                        bubble_if_same_register!(instructions, rd, rs1, insert_nop)
                    }
                    Some(Beq(rs1, rs2, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Bne(rs1, rs2, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Blt(rs1, rs2, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Bge(rs1, rs2, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Bltu(rs1, rs2, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    Some(Bgeu(rs1, rs2, _)) => {
                        bubble_if_same_register!(instructions, rd, rs1, rs2, insert_nop)
                    }
                    _ => {}
                }

                if let Some(instruction) = current {
                    instructions.push(instruction);
                }
            }
            _ => {}
        }

        if insert_nop { 2 } else { 1 }
    } else {
        1
    }
}

fn parse_number(number: Pair<'_, Rule>) -> u32 {
    match number.as_rule() {
        Rule::number => {
            let sign = if !number.as_str().starts_with("-") {
                1
            } else {
                u32::MAX
            };

            let next = number.into_inner().next().unwrap();

            sign.overflowing_mul(match next.as_rule() {
                Rule::binary_number => u32::from_str_radix(next.as_str(), 2).unwrap(),
                Rule::decimal_number => next.as_str().parse::<u32>().unwrap(),
                Rule::hexadecimal_number => u32::from_str_radix(next.as_str(), 16).unwrap(),
                _ => unreachable!(),
            })
            .0
        }
        _ => unreachable!(),
    }
}

fn parse_register(reg: Pair<'_, Rule>) -> u32 {
    match reg.as_str() {
        "x0" | "zero" => 0,
        "x1" | "ra" => 1,
        "x2" | "sp" => 2,
        "x3" | "gp" => 3,
        "x4" | "tp" => 4,
        "x5" | "t0" => 5,
        "x6" | "t1" => 6,
        "x7" | "t2" => 7,
        "x8" | "s0" | "fp" => 8,
        "x9" | "s1" => 9,
        "x10" | "a0" => 10,
        "x11" | "a1" => 11,
        "x12" | "a2" => 12,
        "x13" | "a3" => 13,
        "x14" | "a4" => 14,
        "x15" | "a5" => 15,
        "x16" | "a6" => 16,
        "x17" | "a7" => 17,
        "x18" | "s2" => 18,
        "x19" | "s3" => 19,
        "x20" | "s4" => 20,
        "x21" | "s5" => 21,
        "x22" | "s6" => 22,
        "x23" | "s7" => 23,
        "x24" | "s8" => 24,
        "x25" | "s9" => 25,
        "x26" | "s10" => 26,
        "x27" | "s11" => 27,
        "x28" | "t3" => 28,
        "x29" | "t4" => 29,
        "x30" | "t5" => 30,
        "x31" | "t6" => 31,
        _ => unreachable!(),
    }
}

fn parse_symbol(symbol: Pair<'_, Rule>) -> Symbol {
    match symbol.as_rule() {
        Rule::symbol => {
            let next = symbol.into_inner().next().unwrap();

            match next.as_rule() {
                Rule::number => Symbol::Offset(parse_number(next)),
                Rule::label => Symbol::Label(next.as_str()),
                Rule::relative_label => {
                    let direction = if next.as_str().ends_with("b") {
                        RelativeLabelDirection::Backward
                    } else {
                        RelativeLabelDirection::Forward
                    };

                    let number = next
                        .into_inner()
                        .next()
                        .unwrap()
                        .as_str()
                        .parse::<u32>()
                        .unwrap();
                    Symbol::RelativeLabel(number, direction)
                }
                _ => unreachable!(),
            }
        }
        _ => unreachable!(),
    }
}
