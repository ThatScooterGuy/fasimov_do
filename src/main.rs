use crate::process_command::Arguments;
use clap::Parser;
use colored::Colorize;

pub mod build;
pub mod deploy;
pub mod download;
pub mod initialize;
pub mod process_command;
pub mod sim;

fn main() {
    let args = Arguments::parse();
    args.run_args();
    let lock = download::get_lock().unwrap();
    match download::fetch_dependencies(&lock, 2027) {
        Err(e) => println!("{}: {}", "Error".bold().red(), e),
        _ => {}
    }
}
