use async_trait::async_trait;

use crate::domain::{
    error::DomainError,
    models::task_interval::{NewTaskInterval, TaskInterval, TaskIntervalWithNetDuration},
};

use std::fmt::Debug;

#[async_trait]
pub trait TaskIntervalRepository: Send + Sync + Debug {
    async fn create(&self, interval: NewTaskInterval) -> Result<TaskInterval, DomainError>;
    async fn update(&self, interval: &TaskInterval) -> Result<Option<TaskInterval>, DomainError>;

    async fn find_by_id(&self, id: i32) -> Result<Option<TaskInterval>, DomainError>;
    async fn find_by_task_id(&self, task_id: i32) -> Result<Vec<TaskInterval>, DomainError>;
    async fn find_running_interval(&self) -> Result<Option<TaskInterval>, DomainError>;
    async fn find_by_task_id_with_net_duration(
        &self,
        task_id: i32,
    ) -> Result<Vec<TaskIntervalWithNetDuration>, DomainError>;
    async fn find_by_id_with_net_duration(
        &self,
        id: i32,
    ) -> Result<Option<TaskIntervalWithNetDuration>, DomainError>;
}
