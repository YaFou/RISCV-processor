use std::{
    error::Error,
    fs::File,
    io::{Read, Write},
};

use cli::OutputFormat;
use colored::Colorize;

mod ast;
mod cli;
mod compiler;
mod parser;

fn run() -> Result<(), Box<dyn Error>> {
    let (input_filename, output_filename, output_format, load_bubbles) = cli::run();
    let mut content = String::new();
    let mut input_file = File::open(input_filename)?;
    input_file.read_to_string(&mut content)?;

    let program = parser::parse(content.as_str(), load_bubbles)?;
    let code = compiler::compile(program);
    let mut output_file = File::create(output_filename)?;
    let is_mif = output_format == OutputFormat::Mif;

    if is_mif {
        writeln!(
            output_file,
            "WIDTH=32;
DEPTH=1024;
ADDRESS_RADIX=UNS;
DATA_RADIX=HEX;
CONTENT BEGIN"
        )?;
    }

    for (index, instruction) in code.iter().enumerate() {
        if is_mif {
            writeln!(output_file, "{}:{:08x};", index, instruction)?;
        } else {
            writeln!(output_file, "{:08x}", instruction)?;
        }
    }

    if is_mif {
        writeln!(output_file, "END;")?;
    }

    Ok(())
}

fn main() {
    match run() {
        Ok(()) => {}
        Err(e) => eprintln!("{}: {}", "error".red(), e),
    }
}
