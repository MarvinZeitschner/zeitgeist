use std::env::VarError;

use sea_orm::DbErr;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("environment error: {0}")]
    Env(#[from] VarError),

    #[error("database error: {0}")]
    Db(#[from] DbErr),
}
