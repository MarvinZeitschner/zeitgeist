use std::sync::Arc;

use chrono::Utc;
use tracing::instrument;

use crate::{
    application::commands::task::{
        CreateTaskCommand, GetTaskByNameCommand, ListTaskIntervalsCommand, MoveTaskCommand,
        ResumeTaskCommand, StartTaskCommand, StopTaskCommand, SuspendTaskCommand,
    },
    domain::{
        error::DomainError,
        models::{
            interval_suspension::{IntervalSuspension, NewIntervalSuspension},
            task::{NewTask, Task},
            task_interval::{NewTaskInterval, TaskInterval, TaskIntervalWithNetDuration},
        },
        repositories::{
            interval_suspension::IntervalSuspensionRepository, space::SpaceRepository,
            task::TaskRepository, task_interval::TaskIntervalRepository,
        },
    },
};

#[derive(Debug)]
pub struct TaskTrackingService {
    space_repo: Arc<dyn SpaceRepository>,
    task_repo: Arc<dyn TaskRepository>,
    task_interval_repo: Arc<dyn TaskIntervalRepository>,
    interval_suspension_repo: Arc<dyn IntervalSuspensionRepository>,
}

impl TaskTrackingService {
    #[instrument(level = "trace", skip_all)]
    pub fn new(
        space_repo: Arc<dyn SpaceRepository>,
        task_repo: Arc<dyn TaskRepository>,
        task_interval_repo: Arc<dyn TaskIntervalRepository>,
        interval_suspension_repo: Arc<dyn IntervalSuspensionRepository>,
    ) -> Self {
        Self {
            space_repo,
            task_repo,
            task_interval_repo,
            interval_suspension_repo,
        }
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn get_task_by_name(&self, input: GetTaskByNameCommand) -> Result<Task, DomainError> {
        let task = self
            .task_repo
            .find_by_name(&input.task_name)
            .await?
            .ok_or(DomainError::TaskNameDoesntExists(input.task_name))?;

        Ok(task)
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn create_task(&self, input: CreateTaskCommand) -> Result<Task, DomainError> {
        if self
            .task_repo
            .find_by_name(&input.task_name)
            .await?
            .is_some()
        {
            return Err(DomainError::TaskAlreadyExists(input.task_name));
        }

        let space = match input.space_name {
            Some(space_name) => self
                .space_repo
                .find_by_name(&space_name)
                .await?
                .ok_or_else(|| DomainError::SpaceNotFound(space_name))?,
            None => self
                .space_repo
                .find_by_name("default")
                .await?
                .ok_or_else(|| DomainError::SpaceNotFound("default".to_string()))?,
        };

        let new_task = NewTask::new(input.task_name, space.id);

        let task = self.task_repo.create(new_task).await?;

        Ok(task)
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn start_task(
        &self,
        input: StartTaskCommand,
    ) -> Result<(Task, TaskInterval), DomainError> {
        if (self.task_interval_repo.find_running_interval().await?).is_some() {
            return Err(DomainError::TaskAlreadyRunning());
        }

        let task = match self.task_repo.find_by_name(&input.task_name).await? {
            Some(t) => t,
            None => {
                // TODO: space logic
                let new_task = NewTask::new(input.task_name.clone(), 1);
                self.task_repo.create(new_task).await?
            }
        };

        let new_interval = NewTaskInterval::new(task.id, Utc::now());
        let interval = self.task_interval_repo.create(new_interval).await?;

        Ok((task, interval))
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn get_all_intervals_for_task_with_duration(
        &self,
        input: ListTaskIntervalsCommand,
    ) -> Result<Vec<TaskIntervalWithNetDuration>, DomainError> {
        self.task_interval_repo
            .find_by_task_id_with_net_duration(input.task_id)
            .await
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn stop_task(
        &self,
        input: StopTaskCommand,
    ) -> Result<(Task, TaskIntervalWithNetDuration), DomainError> {
        if let Some(mut running_suspension) = self
            .interval_suspension_repo
            .find_running_suspension()
            .await?
        {
            running_suspension.stop()?;
            self.interval_suspension_repo
                .update(&running_suspension)
                .await?
                .ok_or(DomainError::SuspensionNotFound())?;
        }

        let mut running_interval = self
            .task_interval_repo
            .find_running_interval()
            .await?
            .ok_or(DomainError::TaskNotRunning())?;

        running_interval.stop(Utc::now())?;
        running_interval.set_comment(input.comment);

        let updated_interval = self
            .task_interval_repo
            .update(&running_interval)
            .await?
            .ok_or(DomainError::TaskIntervalNotFound(running_interval.id))?;

        let task_interval_net_duration = self
            .task_interval_repo
            .find_by_id_with_net_duration(updated_interval.id)
            .await?
            .ok_or(DomainError::TaskIntervalNotFound(updated_interval.id))?;

        let task = self
            .task_repo
            .find_by_id(task_interval_net_duration.task_id)
            .await?
            .ok_or_else(|| {
                DomainError::Other(format!(
                    "Task with id '{}' not found, but is associated with a task interval. This indicates a data inconsistency.",
                    task_interval_net_duration.task_id
                ))
            })?;

        Ok((task, task_interval_net_duration))
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn suspend_task(
        &self,
        input: SuspendTaskCommand,
    ) -> Result<IntervalSuspension, DomainError> {
        if self
            .interval_suspension_repo
            .find_running_suspension()
            .await?
            .is_some()
        {
            return Err(DomainError::TaskAlreadySuspended());
        };

        let running_interval = self
            .task_interval_repo
            .find_running_interval()
            .await?
            .ok_or(DomainError::TaskNotRunning())?;

        let suspension = self
            .interval_suspension_repo
            .create(NewIntervalSuspension::new(running_interval.id))
            .await?;

        Ok(suspension)
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn resume_task(
        &self,
        input: ResumeTaskCommand,
    ) -> Result<IntervalSuspension, DomainError> {
        let mut running_suspension = self
            .interval_suspension_repo
            .find_running_suspension()
            .await?
            .ok_or(DomainError::TaskNotSuspended())?;

        running_suspension.stop()?;

        let suspension = self
            .interval_suspension_repo
            .update(&running_suspension)
            .await?
            .ok_or(DomainError::SuspensionNotFound())?;

        Ok(suspension)
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn move_task_to_space(&self, input: MoveTaskCommand) -> Result<Task, DomainError> {
        let mut task = self
            .task_repo
            .find_by_name(&input.task_name)
            .await?
            .ok_or_else(|| DomainError::TaskNameDoesntExists(input.task_name.clone()))?;

        let space = self
            .space_repo
            .find_by_name(&input.space_name)
            .await?
            .ok_or_else(|| DomainError::SpaceNotFound(input.space_name.clone()))?;

        task.move_to_space(space.id);

        self.task_repo
            .update(task)
            .await?
            .ok_or_else(|| DomainError::TaskNameDoesntExists(input.task_name))
    }
}