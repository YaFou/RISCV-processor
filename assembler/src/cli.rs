use std::path::PathBuf;

use clap::{Parser, ValueEnum};

#[derive(Clone, Debug, ValueEnum, PartialEq)]
pub enum OutputFormat {
    ModelSIM,
    Mif,
}

#[derive(Parser, Debug)]
#[command(
    version = "0.8.0",
    about = "A program to compile RISC-V assembly file to ModelSIM or MIF files"
)]
struct Args {
    #[arg(index = 1, help = "Assembly filename")]
    input: String,

    #[arg(index = 2, default_value = None, help = "Output filename")]
    output: Option<String>,

    #[arg(short = 'f', long, help = "Output file format", value_enum, default_value_t = OutputFormat::ModelSIM)]
    output_format: OutputFormat,

    #[arg(
        help = "Add bubble after load instructions which can fail due to the pipeline",
        action,
        default_value_t = false,
        long
    )]
    load_bubbles: bool,
}

pub fn run() -> (String, String, OutputFormat, bool) {
    let args = Args::parse();

    if let Some(output_filename) = args.output {
        (
            args.input,
            output_filename,
            args.output_format,
            args.load_bubbles,
        )
    } else {
        let mut path = PathBuf::from(args.input.clone());

        let extension = match args.output_format {
            OutputFormat::ModelSIM => "txt",
            OutputFormat::Mif => "mif",
        };

        path.set_extension(extension);
        (
            args.input,
            path.to_string_lossy().to_string(),
            args.output_format,
            args.load_bubbles,
        )
    }
}
