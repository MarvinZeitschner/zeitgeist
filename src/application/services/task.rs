use std::sync::Arc;

use tracing::instrument;

use crate::{
    application::{commands::task::CreateTaskCommandInput, dtos::task::TaskOutput},
    domain::{error::DomainError, models::task::Task, repositories::task::TaskRepository},
};

#[derive(Debug)]
pub struct TaskTrackingService {
    task_repo: Arc<dyn TaskRepository>,
}

impl TaskTrackingService {
    #[instrument(level = "trace", skip_all)]
    pub fn new(task_repo: Arc<dyn TaskRepository>) -> Self {
        Self { task_repo }
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn get_all_tasks(&self) -> Result<Vec<TaskOutput>, DomainError> {
        let tasks = self.task_repo.find_all().await?;

        Ok(tasks.into_iter().map(Into::into).collect())
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn create_task(
        &self,
        input: CreateTaskCommandInput,
    ) -> Result<TaskOutput, DomainError> {
        if self.task_repo.find_by_name(&input.name).await?.is_some() {
            return Err(DomainError::TaskAlreadyExists(input.name));
        }

        let new_task = Task::new(input.name);

        let task = self.task_repo.create(&new_task).await?;

        Ok(task.into())
    }
}
