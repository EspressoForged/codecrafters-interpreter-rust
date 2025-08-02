use anyhow::Result;
use clap::{Parser, Subcommand};
use codecrafters_interpreter::Runner;
use std::fs;
use std::path::PathBuf;
use std::process;

/// A Rust port of the Lox interpreter from "Crafting Interpreters".
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Defines the subcommands for the Lox interpreter CLI.
#[derive(Subcommand, Debug)]
enum Command {
    /// Tokenizes a Lox source file and prints the tokens.
    Tokenize {
        /// The path to the Lox source file.
        file: PathBuf,
    },
    /// Parses a Lox source file and prints the AST (S-expression).
    Parse {
        /// The path to the Lox source file.
        file: PathBuf,
    },
    /// Evaluates a single Lox expression from a source file.
    Evaluate {
        /// The path to the Lox source file.
        file: PathBuf,
    },
    /// Runs a Lox script from a source file.
    Run {
        /// The path to the Lox source file.
        file: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut runner = Runner::new();

    // The main logic for handling each command.
    // The `runner` methods will handle the core logic and printing.
    // They will return boolean flags indicating if an error occurred.
    match cli.command {
        Command::Tokenize { file } => {
            let source = fs::read_to_string(file)?;
            runner.run_tokenize(&source);
        }
        Command::Parse { file } => {
            let source = fs::read_to_string(file)?;
            runner.run_parse(&source);
        }
        Command::Evaluate { file } => {
            let source = fs::read_to_string(file)?;
            runner.run_evaluate(&source);
        }
        Command::Run { file } => {
            let source = fs::read_to_string(file)?;
            runner.run_file(&source);
        }
    }

    // Exit with the appropriate status code based on the errors encountered.
    if runner.had_runtime_error() {
        process::exit(70);
    }
    if runner.had_error() {
        process::exit(65);
    }

    Ok(())
}