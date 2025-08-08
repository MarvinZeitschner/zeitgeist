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

    // --- Suspension-related errors ---
    #[error("Task suspension not found")]
    SuspensionNotFound(),

    #[error("Task is already suspended")]
    TaskAlreadySuspended(),

    #[error("Task is not suspended")]
    TaskNotSuspended(),

    // --- Suspension-related errors ---
    #[error("Space with '{0}' not found.")]
    SpaceNotFound(String),

    #[error("Space with name '{0}' already exists.")]
    SpaceAlreadyExists(String),

    // --- Infrastructure/Repository Bridge Error ---
    #[error("Repository error: {0}")]
    RepositoryError(#[from] Box<dyn std::error::Error + Send + Sync>),

    // --- Catch-all for unexpected domain issues ---
    #[error("Other domain error: {0}")]
    Other(String),
}
