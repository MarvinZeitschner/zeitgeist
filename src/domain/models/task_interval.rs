use chrono::{DateTime, Duration, Utc};
use tracing::instrument;

use crate::domain::error::DomainError;

#[derive(Debug, Clone, PartialEq)]
pub struct TaskInterval {
    pub id: Option<i32>,
    pub task_id: i32,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub comment: Option<String>,
}

impl TaskInterval {
    #[instrument(level = "trace")]
    pub fn new(task_id: i32, start_time: DateTime<Utc>) -> Self {
        Self {
            id: None,
            task_id,
            start_time,
            end_time: None,
            comment: None,
        }
    }

    #[instrument(level = "info")]
    pub fn stop(&mut self, stop_time: DateTime<Utc>) -> Result<(), DomainError> {
        if self.end_time.is_some() {
            return Err(DomainError::TaskNotRunning());
        }

        self.end_time = Some(Utc::now());

        Ok(())
    }

    #[instrument(level = "info")]
    pub fn is_running(&self) -> bool {
        self.end_time.is_none()
    }

    #[instrument(level = "info")]
    pub fn total_raw_duration(&self) -> Option<Duration> {
        let end_time = self.end_time.unwrap_or(Utc::now());

        Some(end_time - self.start_time)
    }
}
