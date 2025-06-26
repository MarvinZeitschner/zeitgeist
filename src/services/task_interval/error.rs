use thiserror::Error;

#[derive(Error, Debug)]
pub enum IntervalError {
    #[error("Database error: {0}")]
    Db(#[from] sea_orm::DbErr),

    #[error("Task with id '{0}' is already running")]
    AlreadyRunning(i32),

    #[error("Task with id '{0}' is not running")]
    NotRunning(i32),

    #[error("TaskInterval with task-id '{0}' not found")]
    NotFoundTaskId(i32),

    #[error("Comment too long. Max lengt: 127 character")]
    CommentTooLong(),
}
