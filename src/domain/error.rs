use thiserror::Error;

#[derive(Error, Debug)]
pub enum DomainError {
    // --- Task-related errors ---
    #[error("Task with name '{0}' already exists.")]
    TaskAlreadyExists(String),

    // --- Infrastructure/Repository Bridge Error ---
    #[error("Repository error: {0}")]
    RepositoryError(#[from] Box<dyn std::error::Error + Send + Sync>),

    // --- Catch-all for unexpected domain issues ---
    #[error("Other domain error: {0}")]
    Other(String),
}
