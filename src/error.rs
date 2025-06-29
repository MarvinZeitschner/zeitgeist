use std::io;

use thiserror::Error;

use crate::domain::error::DomainError;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    DbError(#[from] sea_orm::DbErr),

    #[error("Domain error: {0}")]
    Domain(#[from] DomainError),

    #[error("CLI error: {0}")]
    CliError(String),

    #[error("An unexpected error occurred: {0}")]
    Any(#[from] anyhow::Error),

    #[error("Io error: {0}")]
    Io(#[from] io::Error),
}
