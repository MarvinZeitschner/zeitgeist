use thiserror::Error;

#[derive(Error, Debug)]
pub enum TaskError {
    #[error("Task '{0}' not found")]
    NotFound(String),

    #[error("Task '{0}' already exists")]
    DuplicateName(String),

    #[error("Database error: {0}")]
    Db(#[from] sea_orm::DbErr),
}
