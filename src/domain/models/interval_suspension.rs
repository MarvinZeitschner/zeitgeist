use chrono::{DateTime, Duration, Utc};
use sea_orm::DeriveIntoActiveModel;
use tracing::instrument;

use ::entity::interval_suspension::ActiveModel;

use crate::domain::error::DomainError;

#[derive(Debug, Clone, PartialEq, DeriveIntoActiveModel)]
pub struct NewIntervalSuspension {
    pub interval_id: i32,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
}

impl NewIntervalSuspension {
    #[instrument(level = "trace")]
    pub fn new(interval_id: i32, start_time: DateTime<Utc>) -> Self {
        Self {
            interval_id,
            start_time,
            end_time: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IntervalSuspension {
    pub id: i32,
    pub interval_id: i32,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
}

impl IntervalSuspension {
    // #[instrument(level = "trace")]
    // pub fn new(interval_id: i32, start_time: DateTime<Utc>) -> Self {
    //     Self {
    //         id: None,
    //         interval_id,
    //         start_time,
    //         end_time: None,
    //     }
    // }

    #[instrument(level = "info")]
    pub fn stop(&mut self) -> Result<(), DomainError> {
        if self.end_time.is_some() {
            return Err(DomainError::TaskAlreadySuspended());
        }

        self.end_time = Some(Utc::now());

        Ok(())
    }

    #[instrument(level = "info")]
    pub fn is_suspended(&self) -> bool {
        self.end_time.is_some()
    }

    #[instrument(level = "info")]
    pub fn duration(&self) -> Option<Duration> {
        self.end_time.map(|e| e - self.start_time)
    }

    #[instrument(level = "info")]
    pub fn duration_with_default(&self) -> Duration {
        self.end_time
            .map_or(Utc::now() - self.start_time, |e| e - self.start_time)
    }
}
