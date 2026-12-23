//! # Command Line Module.  
//! Parsing and check the commandline,   
//! commands supported:   
//! 1. interact(in debug mode)  
//! 2. debug  
//! 3. run/exec/interpret  
//! 4. compile  
//! 
//! Manually check and parse the commandline in this version.  
//! 
//! I will refactor it with `clap` library in version `1.11.0`  

mod utils;
use std::fs;

use clap::Parser;
use vm_compiler::parse;

use crate::error::ResultIgnoringOk;


/// Use `clap` to parse the commandline arguments.  
/// The definition is clear and easy to use.(Oh, my disk...).  
#[derive(Debug, Clone)]
#[derive(clap::Parser)]
struct CommandlineArguments {
    /// Goes to `command` directly.  
    /// There is no positional arguments.  
    #[command(subcommand)]
    command: Command,
}

/// Commands supported.  
/// for example:  
/// ```bash  
/// vm_runtime compile /path/to/your/source/code  
/// vm_runtime run /path/to/your/binary/code  
/// ```  
#[derive(Debug, Clone)]
#[derive(clap::Subcommand)]
enum Command {

    Compile {
        // #[arg(short, long)]
        file: String,

        #[arg(short, long)]
        output: Option<String>
    },

    #[command(alias = "exec")]
    #[command(alias = "interpret")]
    Run { // also exec/interpret  
        // #[arg(short, long)]
        file: String,
    },

    Interact,

    Debug {
        // #[arg(short, long)]
        file: String
    }
}

/// Distribute the different commands to different processor function.
pub fn parse_command_line_and_run() -> ResultIgnoringOk {
    let args = CommandlineArguments::parse();

    match args.command {
        Command::Compile { file, output } => compile(file, output)?,
        Command::Run { file } => run(file)?,
        Command::Debug { file } => debug(file)?,
        Command::Interact => interact()?,
    }
    Ok(())
}

fn compile(source_file: String, output_file: Option<String>) -> ResultIgnoringOk {
    let output_file = match output_file {
        Some(w) => w,
        None => source_file.clone() + ".ir",
    };

    let source_code = fs::read_to_string(source_file)?;
    let (instructions, constant_pool) = parse(&source_code)?;
    let bytecode = vm_compiler::compile(instructions, constant_pool)?;
    fs::write(output_file, bytecode)?;
    Ok(())
}

fn run(source_file: String) -> ResultIgnoringOk {
    let buffer = fs::read(&source_file)?;

    if utils::is_binary(&buffer) {
        utils::run_as_bytecode(&buffer)?;
    } else {
        let mut temp_file_path = source_file.clone();
        temp_file_path.push_str(".ir");

        compile(source_file, Some(temp_file_path.clone()))?;
        utils::run_as_bytecode(&fs::read(&temp_file_path)?)?;
        fs::remove_file(&temp_file_path)?;
    }
    Ok(())
}

fn debug(source_file: String) -> ResultIgnoringOk {
    let buffer = fs::read(&source_file)?;

    if utils::is_binary(&buffer) {
        utils::debug_as_bytecode(&buffer)?;
    } else {
        let mut temp_file_path = source_file.clone();
        temp_file_path.push_str(".ir");

        compile(source_file, Some(temp_file_path.clone()))?;
        utils::debug_as_bytecode(&fs::read(&temp_file_path)?)?;
        fs::remove_file(&temp_file_path)?;
    }
    Ok(())
}

fn interact() -> ResultIgnoringOk {
    utils::__interact()?;
    Ok(())
}