use std::process::ExitCode;

use crate::process_command::Arguments;
use clap::Parser;
use colored::Colorize;

pub mod build;
pub mod compile;
pub mod deploy;
pub mod download;
pub mod initialize;
pub mod install;
pub mod process_command;
pub mod remove;
pub mod requirements;
pub mod sim;
pub mod ui;

fn main() -> ExitCode {
    match shadow_main() {
        Err(e) => {
            eprintln!("{}: {:?}", "Error".bold().red(), e);
            ExitCode::from(1)
        }
        _ => ExitCode::SUCCESS,
    }
}

fn shadow_main() -> anyhow::Result<ExitCode> {
    requirements::check_requirements()?;
    let lock = download::get_lock()?;

    let args = Arguments::parse();
    args.run_args(&lock)?;
    Ok(ExitCode::SUCCESS)
}
