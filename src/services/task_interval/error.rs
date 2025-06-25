use thiserror::Error;

#[derive(Error, Debug)]
pub enum TaskIntervalError {
    #[error("Database error: {0}")]
    Db(#[from] sea_orm::DbErr),

    #[error("Task with id '{0}' is already running")]
    AlreadyRunning(i32),
}
