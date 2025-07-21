use chrono::{DateTime, Duration, Utc};
use sea_orm::DeriveIntoActiveModel;
use tracing::instrument;

use crate::domain::error::DomainError;

use entity::task_interval::ActiveModel;

#[derive(Debug, Clone, PartialEq, DeriveIntoActiveModel)]
pub struct NewTaskInterval {
    pub task_id: i32,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub comment: Option<String>,
}

impl NewTaskInterval {
    #[instrument(level = "trace")]
    pub fn new(task_id: i32, start_time: DateTime<Utc>) -> Self {
        Self {
            task_id,
            start_time,
            end_time: None,
            comment: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TaskInterval {
    pub id: i32,
    pub task_id: i32,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub comment: Option<String>,
}

impl TaskInterval {
    #[instrument(level = "info")]
    pub fn stop(&mut self, stop_time: DateTime<Utc>) -> Result<(), DomainError> {
        if self.end_time.is_some() {
            return Err(DomainError::TaskNotRunning());
        }

        self.end_time = Some(stop_time);

        Ok(())
    }

    #[instrument(level = "info")]
    pub fn is_running(&self) -> bool {
        self.end_time.is_none()
    }

    #[instrument(level = "info")]
    pub fn duration(&self) -> Option<Duration> {
        self.end_time.map(|end_time| end_time - self.start_time)
    }

    #[instrument(level = "info")]
    pub fn duration_with_default(&self) -> Duration {
        self.end_time
            .map_or(Utc::now() - self.start_time, |end_time| {
                end_time - self.start_time
            })
    }

    #[instrument(level = "info")]
    pub fn set_comment(&mut self, comment: Option<String>) {
        self.comment = comment;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TaskIntervalWithNetDuration {
    pub id: i32,
    pub task_id: i32,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub comment: Option<String>,
    pub net_duration: Duration,
}
