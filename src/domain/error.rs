use thiserror::Error;

#[derive(Error, Debug)]
pub enum DomainError {
    // --- Task-related errors ---
    #[error("Task with id '{0}' not found.")]
    TaskNotFound(i32),

    #[error("Task with name '{0}' already exists.")]
    TaskAlreadyExists(String),

    #[error("Task with name '{0}' doesn't exist.")]
    TaskNameDoesntExists(String),

    // --- Interval-related errors ---
    #[error("Task is not running.")]
    TaskNotRunning(),

    #[error("A task is already running.")]
    TaskAlreadyRunning(),

    #[error("Interval with id '{0}' not found")]
    TaskIntervalNotFound(i32),

    #[error("Comments can be a maximum of 127 characters")]
    CommentTooLong(),

    // --- Interval-related errors ---
    #[error("Task is alredy suspended")]
    TaskAlreadySuspended(),

    // --- Infrastructure/Repository Bridge Error ---
    #[error("Repository error: {0}")]
    RepositoryError(#[from] Box<dyn std::error::Error + Send + Sync>),

    // --- Catch-all for unexpected domain issues ---
    #[error("Other domain error: {0}")]
    Other(String),
}
