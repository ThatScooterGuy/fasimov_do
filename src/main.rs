use crate::process_command::Arguments;
use clap::Parser;

pub mod build;
pub mod deploy;
pub mod get_information;
pub mod initialize;
pub mod process_command;
pub mod sim;

fn main() {
    get_information::get_year(2027, true).unwrap().librarys;
    let args = Arguments::parse();
    args.run_args();
}
