use std::sync::Arc;

use chrono::{Duration, Utc};
use tracing::instrument;

use crate::{
    application::{
        commands::task::{
            CreateTaskCommandInput, ListTaskCommandInput, StartTaskCommandInput,
            StopTaskCommandInput,
        },
        dtos::{
            list_output::ListOutput, list_task_output::ListTaskOutput,
            start_task_output::StartTaskOutput, stop_task_output::StopTaskOutput,
        },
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

    #[instrument(level = "info", skip(self), err)]
    pub async fn get_all_tasks(&self) -> Result<Vec<ListOutput>, DomainError> {
        let tasks = self.task_repo.find_all().await?;
        let mut list_outputs = Vec::new();

        for task in tasks {
            let task_id = task.id.ok_or_else(|| {
                DomainError::Other(format!("Task with name '{}' has no ID", task.name))
            })?;

            let intervals = self.task_interval_repo.find_by_task_id(task_id).await?;

            let total_duration = intervals.iter().fold(Duration::zero(), |acc, interval| {
                acc + interval.duration().unwrap_or_else(Duration::zero)
            });

            list_outputs.push((task, total_duration).into());
        }

        Ok(list_outputs)
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn get_all_intervals_for_task(
        &self,
        input: ListTaskCommandInput,
    ) -> Result<Vec<ListTaskOutput>, DomainError> {
        let task = self
            .task_repo
            .find_by_name(&input.task_name)
            .await?
            .ok_or(DomainError::TaskNameDoesntExists(input.task_name))?;

        let intervals = self
            .task_interval_repo
            .find_by_task_id(task.id.unwrap())
            .await?;

        let mut list_output: Vec<ListTaskOutput> = Vec::with_capacity(intervals.capacity());

        for interval in intervals {
            list_output.push(interval.into());
        }

        Ok(list_output)
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn create_task(
        &self,
        input: CreateTaskCommandInput,
    ) -> Result<ListOutput, DomainError> {
        if self.task_repo.find_by_name(&input.name).await?.is_some() {
            return Err(DomainError::TaskAlreadyExists(input.name));
        }

        let new_task = Task::new(input.name);

        let task = self.task_repo.create(&new_task).await?;

        Ok((task, Duration::zero()).into())
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn start_task(
        &self,
        input: StartTaskCommandInput,
    ) -> Result<StartTaskOutput, DomainError> {
        if (self.task_interval_repo.find_running_interval().await?).is_some() {
            return Err(DomainError::TaskAlreadyRunning());
        }

        let task = match self.task_repo.find_by_name(&input.task_name).await? {
            Some(t) => t,
            None => {
                let new_task = Task::new(input.task_name.clone());
                self.task_repo.create(&new_task).await?
            }
        };

        let new_interval = TaskInterval::new(task.id.unwrap(), Utc::now());
        let interval = self.task_interval_repo.create(&new_interval).await?;

        Ok((interval, task).into())
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn stop_task(
        &self,
        _input: StopTaskCommandInput,
    ) -> Result<StopTaskOutput, DomainError> {
        let mut running_interval = self
            .task_interval_repo
            .find_running_interval()
            .await?
            .ok_or(DomainError::TaskNotRunning())?;

        running_interval.stop(Utc::now())?;

        let updated_interval = self.task_interval_repo.update(&running_interval).await?;
        let task = self
            .task_repo
            .find_by_id(updated_interval.task_id)
            .await?
            .ok_or(DomainError::TaskNotFound(updated_interval.task_id))?;

        Ok((updated_interval, task).into())
    }
}
