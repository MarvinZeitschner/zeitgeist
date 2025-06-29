use std::sync::Arc;

use chrono::Utc;
use tracing::instrument;

use crate::{
    application::{
        commands::{task::CreateTaskCommandInput, task_interval::StartTaskCommandInput},
        dtos::{task::TaskOutput, task_interval::TaskIntervalOutput},
    },
    domain::{
        error::DomainError,
        models::{task::Task, task_interval::TaskInterval},
        repositories::{task::TaskRepository, task_interval::TaskIntervalRepository},
    },
};

#[derive(Debug)]
pub struct TaskTrackingService {
    task_repo: Arc<dyn TaskRepository>,
    task_interval_repo: Arc<dyn TaskIntervalRepository>,
}

impl TaskTrackingService {
    #[instrument(level = "trace", skip_all)]
    pub fn new(
        task_repo: Arc<dyn TaskRepository>,
        task_interval_repo: Arc<dyn TaskIntervalRepository>,
    ) -> Self {
        Self {
            task_repo,
            task_interval_repo,
        }
    }

    #[instrument(level = "trace", skip(self, interval), ret)]
    async fn map_interval_to_output(
        &self,
        interval: TaskInterval,
    ) -> Result<TaskIntervalOutput, DomainError> {
        let task = self
            .task_repo
            .find_by_id(interval.task_id)
            .await?
            .ok_or(DomainError::TaskNotFound(interval.task_id))?;

        let duration = interval
            .total_raw_duration()
            .map(|d| {
                let hours = d.num_hours();
                let minutes = d.num_minutes() % 60;
                let seconds = d.num_seconds() % 60;
                format!("{}h {}m {}s", hours, minutes, seconds)
            })
            .unwrap_or_else(|| "Running".to_string());

        let formatted_start_time = interval.start_time.format("%Y-%m-%d %H:%M:%S").to_string();
        let formatted_end_time = interval
            .end_time
            .map(|t| t.format("%H:%M:%S").to_string())
            .unwrap_or_else(|| "N/A".to_string());

        Ok(TaskIntervalOutput {
            id: interval.id.unwrap_or_default(),
            task_name: task.name,
            start_time: formatted_start_time,
            end_time: formatted_end_time,
            duration,
            is_running: interval.is_running(),
        })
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

    #[instrument(level = "info", skip(self), err)]
    pub async fn start_task(
        &self,
        input: StartTaskCommandInput,
    ) -> Result<TaskIntervalOutput, DomainError> {
        if (self.task_interval_repo.find_running_interval().await?).is_some() {
            return Err(DomainError::TaskAlreadyRunning());
        }

        let task = match self.task_repo.find_by_name(&input.task_name).await? {
            Some(t) => t,
            None => {
                let new_task = Task::new(input.task_name);
                self.task_repo.create(&new_task).await?
            }
        };

        let mut new_interval = TaskInterval::new(task.id.unwrap(), Utc::now());
        new_interval = self.task_interval_repo.create(&new_interval).await?;

        self.map_interval_to_output(new_interval).await
    }
}
