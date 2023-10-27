mod gitlab;

use clap::Subcommand;
use crate::commands::repository::gitlab::GitLabRepositoryCommands;

#[derive(Subcommand, Debug)]
pub enum RepositoryCommand {
    /// Create a repository
    Create {
        /// Path of repository, like halogenOS/android_frameworks_base
        path: String
    },
    /// Create a repository, deriving the creation path
    /// from the current working directory
    CreateFromPath {},
    /// Change the default branch of a repository
    UpdateDefaultBranch {
        /// Whether to use the latest branch (otherwise specify the branch parameter)
        #[arg(short, long)]
        latest: bool,
        /// Branch to set the default to, if not using the latest flag
        #[arg(short, long)]
        branch: Option<String>,
        /// Repository path to change the default branch for.
         /// Omit to derive from current working directory
        #[arg(short, long)]
        path: Option<String>,
    },
}

#[derive(Clone, Debug)]
pub struct Repository {
    name: String,
    path: String,
    url: String,
}

#[derive(Debug)]
pub enum RepositoryError {
    AlreadyExists,
    PermissionDenied { why: Option<String> },
    BadRequest { details: String },
    NotFound { what: Option<String> },
    MiscError { message: String },
}

pub trait RepositoryCommands {
    fn create_repository(&self, path: String) -> Result<Repository, RepositoryError>;
    fn set_default_branch(&self, path: String) -> Result<(), RepositoryError>;
}

// For now, we'll keep it here
const fn repository_providers() -> [impl RepositoryCommands; 1] {
    [
        GitLabRepositoryCommands {},
    ]
}

pub fn run_cmd(cmd: RepositoryCommand) -> Result<(), RepositoryError> {
    use RepositoryCommand::*;
    match cmd {
        Create { path } => {
            repository_providers().iter()
                .map(|prov| prov.create_repository(path.clone()))
                .map(|r| r.map(|_| ()))
                .collect()
        }
        _ => todo!("Unimplemented")
    }
}