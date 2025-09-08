mod assembler;
mod interpreter;
mod instruction;
mod basys;


use std::path::{PathBuf};
use clap::{Parser};
use crate::{assembler::Assembly, interpreter::Interpreter};
use crate::assembler::Code;

#[derive(Parser)]
#[command(name = "gnx")]
#[command(bin_name = "gnx")]
#[command(about = "Runs a .gnx file", long_about = None)]
#[command(version)]
struct CLIArgs {
    path: PathBuf,

    #[arg(short, long, action)]
    debug: bool
}

fn main() {
    let args = CLIArgs::parse();
    let assembly_file = args.path.with_extension("asal");
    let code = Code::from(Assembly::parse(&assembly_file));
    let mut interpreter = Interpreter::new(code);

    if args.debug { interpreter.debug() } else { interpreter.run() }
}

