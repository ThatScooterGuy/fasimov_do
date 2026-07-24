use std::process::ExitCode;

use crate::process_command::Arguments;
use clap::Parser;
use colored::Colorize;

pub mod build;
pub mod deploy;
pub mod download;
pub mod initialize;
pub mod process_command;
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

    let args = Arguments::parse();
    args.run_args();

    let lock = download::get_lock()?;
    download::fetch_dependencies(&lock, 2026)?;
    Ok(ExitCode::SUCCESS)
}
