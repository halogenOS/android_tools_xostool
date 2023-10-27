use std::path::PathBuf;
use crate::commands::repository::{Repository, RepositoryCommands, RepositoryError};

#[derive(Debug)]
pub struct GitLabRepositoryCommands {}

impl RepositoryCommands for GitLabRepositoryCommands {
    fn create_repository(&self, path: String) -> Result<Repository, RepositoryError> {
        todo!()
    }

    fn set_default_branch(&self, path: String) -> Result<(), RepositoryError> {
        todo!()
    }
}
