use std::process::ExitCode;

use crate::process_command::Arguments;
use clap::Parser;
use colored::Colorize;

pub mod build;
pub mod deploy;
pub mod download;
pub mod initialize;
pub mod install;
pub mod process_command;
pub mod remove;
pub mod requirements;
pub mod sim;
pub mod ui;
struct SelfRef<'s, T> {
    _data: T,
    _reference: Option<&'s T>,
}
impl<'s, T> SelfRef<'s, T> {
    fn new(data: T) -> Self {
        Self {
            _data: data,
            _reference: None,
        }
    }
    fn start(&'s mut self) {
        self._reference = Some(&self._data);
    }
    fn stop(&'s mut self) {
        self._reference = None;
    }
}
fn main() -> ExitCode {
    let self_ref = SelfRef::new(());
    let mut pinned = std::pin::pin!(self_ref);
    pinned.start();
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
