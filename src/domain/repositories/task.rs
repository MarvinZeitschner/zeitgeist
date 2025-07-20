use async_trait::async_trait;

use crate::{
    application::dtos::task_with_duration::TaskWithDuration,
    domain::{
        error::DomainError,
        models::task::{NewTask, Task},
    },
};

use std::fmt::Debug;

#[async_trait]
pub trait TaskRepository: Send + Sync + Debug {
    async fn find_by_id(&self, id: i32) -> Result<Option<Task>, DomainError>;
    async fn find_by_name(&self, name: &str) -> Result<Option<Task>, DomainError>;
    async fn find_all(&self) -> Result<Vec<Task>, DomainError>;
    async fn find_all_with_duration(&self) -> Result<Vec<TaskWithDuration>, DomainError>;

    async fn create(&self, task: NewTask) -> Result<Task, DomainError>;
}
