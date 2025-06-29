use async_trait::async_trait;

use crate::domain::{error::DomainError, models::task::Task};

#[async_trait]
pub trait TaskRepository: Send + Sync {
    async fn find_by_name(&self, name: &str) -> Result<Option<Task>, DomainError>;
    async fn create(&self, task: &Task) -> Result<Task, DomainError>;
}
