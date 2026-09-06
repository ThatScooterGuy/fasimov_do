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
}

#[derive(Subcommand)]
#[command(name = "command", about = "The command to run")]
pub enum MainCommand {
    #[command(about = "installs a version of fasimov")]
    Install(InstallationYear),
    #[command(subcommand, about = "builds the project but does nothing with it")]
    Build(BuildTarget),
    #[command(about = "simulate the robot using bevy")]
    Sim,
    #[command(about = "deploy the code to the robot")]
    Deploy,
    #[command(about = "remove a target / fix instalation")]
    Remove {
        #[command(subcommand)]
        target: RemoveTarget,
    },
    #[command(about = "transpiles c++ dependencies into rust (not needed for normal usage)")]
    Transpile {
        #[arg(long, short = 'y', help = "year to transpile")]
        year: u16,
    },
}

#[derive(Args)]
#[command(name = "year")]
pub struct InstallationYear {
    #[arg(long, short = 'y', help = "year to initialize")]
    pub year: u16,
}

#[derive(Subcommand)]
#[command(name = "target")]
pub enum BuildTarget {
    #[command(about = "builds the robot for simulation")]
    Sim,
    #[command(about = "builds the robot for the roborio")]
    Roborio,
}

#[derive(Subcommand)]
#[command(name = "target")]
pub enum RemoveTarget {
    #[command(about = "remove a year")]
    Year(#[command(subcommand)] RemoveYear),
    #[command(about = "remove the dependency cache", name = "dep-cache")]
    DepCache,
}

#[derive(Args)]
pub struct RemoveYear {
    #[arg(long, short = 'y', help = "year to remove")]
    year: u16,
}

pub struct Requests {
    pub quiet: bool,
    pub verbose: bool,
}

pub static REQUESTS: std::sync::LazyLock<RwLock<Requests>> = std::sync::LazyLock::new(|| {
    RwLock::new(Requests {
        quiet: false,
        verbose: false,
    })
});

impl Arguments {
    pub fn run_args(self, lock: &crate::download::Lock) -> anyhow::Result<()> {
        let mut requests = REQUESTS.write().unwrap();
        *requests = Requests {
            quiet: self.quiet,
            verbose: self.verbose,
        };
        drop(requests);

        match self.main_command {
            MainCommand::Install(year) => crate::install::install_year(lock, year.year)?,
            MainCommand::Sim => {}
            MainCommand::Deploy => {}
            MainCommand::Build(_target) => {}
            MainCommand::Remove { target } => match target {
                RemoveTarget::Year(RemoveYear { year }) => crate::remove::remove_year(year)?,
                RemoveTarget::DepCache => crate::remove::remove_dep_cache()?,
            },
            MainCommand::Transpile { year } => {
                let year_info = crate::download::download_transcribe(lock, year)?;
                crate::compile::compile(year, year_info.transcribe.clone())?;
            }
        }
        Ok(())
    }
}
