use crate::application::dtos::task_with_duration::TaskWithDuration;
use std::sync::Arc;

use chrono::Utc;
use tracing::instrument;

use crate::{
    application::commands::task::{
        CreateTaskCommandInput, GetAllIntervalsForTaskCommandInput, GetTaskByName,
        StartTaskCommandInput,
    },
    domain::{
        error::DomainError,
        models::{
            task::{NewTask, Task},
            task_interval::{NewTaskInterval, TaskInterval},
        },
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

    #[instrument(level = "info", skip(self), err)]
    pub async fn get_task_by_name(&self, input: GetTaskByName) -> Result<Task, DomainError> {
        let task = self
            .task_repo
            .find_by_name(&input.task_name)
            .await?
            .ok_or(DomainError::TaskNameDoesntExists(input.task_name))?;

        Ok(task)
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn get_all_tasks(&self) -> Result<Vec<Task>, DomainError> {
        let tasks = self.task_repo.find_all().await?;

        Ok(tasks)
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn get_all_intervals_for_task(
        &self,
        input: GetAllIntervalsForTaskCommandInput,
    ) -> Result<(Task, Vec<TaskInterval>), DomainError> {
        let task = self
            .task_repo
            .find_by_id(input.task_id)
            .await?
            .ok_or(DomainError::TaskNotFound(input.task_id))?;

        let intervals = self
            .task_interval_repo
            .find_by_task_id(input.task_id)
            .await?;

        Ok((task, intervals))
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn create_task(&self, input: CreateTaskCommandInput) -> Result<Task, DomainError> {
        if self
            .task_repo
            .find_by_name(&input.task_name)
            .await?
            .is_some()
        {
            return Err(DomainError::TaskAlreadyExists(input.task_name));
        }

        let new_task = NewTask::new(input.task_name);

        let task = self.task_repo.create(new_task).await?;

        Ok(task)
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn start_task(
        &self,
        input: StartTaskCommandInput,
    ) -> Result<(Task, TaskInterval), DomainError> {
        if (self.task_interval_repo.find_running_interval().await?).is_some() {
            return Err(DomainError::TaskAlreadyRunning());
        }

        let task = match self.task_repo.find_by_name(&input.task_name).await? {
            Some(t) => t,
            None => {
                let new_task = NewTask::new(input.task_name.clone());
                self.task_repo.create(new_task).await?
            }
        };

        let new_interval = NewTaskInterval::new(task.id, Utc::now());
        let interval = self.task_interval_repo.create(new_interval).await?;

        Ok((task, interval))
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn get_all_tasks_with_duration(
        &self,
    ) -> Result<Vec<TaskWithDuration>, DomainError> {
        self.task_repo.find_all_with_duration().await
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn stop_task(
        &self,
        comment: Option<String>,
    ) -> Result<(Task, TaskInterval), DomainError> {
        let mut running_interval = self
            .task_interval_repo
            .find_running_interval()
            .await?
            .ok_or(DomainError::TaskNotRunning())?;

        running_interval.stop(Utc::now())?;
        running_interval.set_comment(comment);

        let updated_interval = self
            .task_interval_repo
            .update(&running_interval)
            .await
            .map_err(|e| match e {
                DomainError::RepositoryError(_) => DomainError::CommentTooLong(),
                _ => DomainError::Other("Unknown error in stop_task".to_string()),
            })?;

        let task = self
            .task_repo
            .find_by_id(updated_interval.task_id)
            .await?
            .ok_or(DomainError::TaskNotFound(updated_interval.task_id))?;

        Ok((task, updated_interval))
    }
}
