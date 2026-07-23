use std::sync::RwLock;

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "fasimov_do",
    about = "A helper tool for automatically managing FRC deployment cycles and dependency management"
)]
pub struct Arguments {
    #[command(subcommand)]
    pub main_command: MainCommand,

    #[arg(long, short = 'q', global = true, help = "Suppress output messages")]
    pub quiet: bool,
    #[arg(
        long,
        short = 'v',
        global = true,
        help = "prints all commands run and results"
    )]
    pub verbose: bool,
    #[arg(
        long,
        short = 'y',
        global = true,
        help = "automatically accepts all prompts"
    )]
    pub yes: bool,
}

#[derive(Subcommand)]
#[command(name = "command", about = "The command to run")]
pub enum MainCommand {
    #[command(about = "Initialize a version of fasimov")]
    Initialize(InitializationYear),
    #[command(subcommand, about = "builds the project but does nothing with it")]
    Build(BuildTarget),
    #[command(about = "Simulate the robot using bevy")]
    Sim,
    #[command(about = "Deploy the code to the robot")]
    Deploy,
}

#[derive(Args)]
#[command(name = "year")]
pub struct InitializationYear {
    #[arg(
        long,
        short = 'Y',
        help = "year to initialize, defaults to the latest year"
    )]
    pub year: Option<u16>,
}

#[derive(Subcommand)]
#[command(name = "target")]
pub enum BuildTarget {
    #[command(about = "builds the robot for simulation")]
    Sim,
    #[command(about = "builds the robot for the roborio")]
    Roborio,
}

pub struct Requests {
    pub quiet: bool,
    pub verbose: bool,
    pub yes: bool,
}

pub static REQUESTS: std::sync::LazyLock<RwLock<Requests>> = std::sync::LazyLock::new(|| {
    RwLock::new(Requests {
        quiet: false,
        verbose: false,
        yes: false,
    })
});

impl Arguments {
    pub fn run_args(self) {
        let mut requests = REQUESTS.write().unwrap();
        *requests = Requests {
            quiet: self.quiet,
            verbose: self.verbose,
            yes: self.yes,
        };
        drop(requests);

        match self.main_command {
            MainCommand::Initialize(_year) => {}
            MainCommand::Sim => {}
            MainCommand::Deploy => {}
            MainCommand::Build(_target) => {}
        }
    }
}
