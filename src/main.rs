mod commands;

use clap::{Parser, Subcommand};
use crate::commands::repository::RepositoryCommand;

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>
}

#[derive(Subcommand, Debug)]
enum Command {
    Repository {
        /// Commands related to repositories
        #[command(subcommand)]
        command: Option<RepositoryCommand>
    },
}

fn main() -> Result<(), String> {
    let cli = Args::parse();

    match cli.command {
        Some(cmd) => {
            run_cmd(cmd)?;
            Ok(())
        }
        None => Err("Missing command".into())
    }
}

fn run_cmd(cmd: Command) -> Result<(), String> {
    use Command::*;
    match cmd {
        Repository { command: repo_cmd } => {
            if let Some(repo_cmd) = repo_cmd {
                commands::repository::run_cmd(repo_cmd)
            } else {
                return Err("Missing repository command".into())
            }
        }
    }.map_err(|err| format!("{:?}", err))
}