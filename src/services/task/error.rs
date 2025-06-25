use thiserror::Error;

use crate::services::task_interval::error::IntervalError;

#[derive(Error, Debug)]
pub enum TaskError {
    #[error("Database error: {0}")]
    Db(#[from] sea_orm::DbErr),

    #[error(transparent)]
    Interval(#[from] IntervalError),

    #[error("Task '{0}' not found")]
    NotFoundName(String),

    #[error("Task '{0}' not found")]
    NotFoundId(i32),

    #[error("Task '{0}' already exists")]
    DuplicateName(String),

    #[error("Task '{0}' is already running")]
    AlreadyRunning(String),

    #[error("Task '{0}' is not running")]
    NotRunning(String),
}
