// src/errors/mod.rs (or errors.rs if it's the only file in the errors module)

use std::io;

use thiserror::Error;

use crate::domain::error::DomainError; // Import your domain-specific error

#[derive(Error, Debug)]
pub enum AppError {
    /// Errors originating from the database layer (Sea-ORM specific)
    #[error("Database error: {0}")]
    DbError(#[from] sea_orm::DbErr),

    /// Errors originating from the domain/business logic layer
    #[error("Domain error: {0}")]
    Domain(#[from] DomainError),

    /// Errors specific to parsing CLI arguments or general CLI presentation issues
    #[error("CLI error: {0}")]
    CliError(String),

    // A general catch-all for any other unexpected errors.
    #[error("An unexpected error occurred: {0}")]
    Any(#[from] anyhow::Error),

    #[error("Io error: {0}")]
    Io(#[from] io::Error),
}
