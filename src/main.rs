use std::process::ExitCode;

use clap::Parser;

use cleon_skill_kit::cli;
use cleon_skill_kit::paint::{red_bold, On};

fn main() -> ExitCode {
    let parsed = cli::Cli::parse();
    match cli::run(parsed) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{} {e}", red_bold("error:", On::Stderr));
            ExitCode::from(1)
        }
    }
}
