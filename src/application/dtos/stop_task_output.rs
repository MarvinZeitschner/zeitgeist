use chrono::{DateTime, Duration, Utc};
use tabled::Tabled;

use crate::domain::models::{task::Task, task_interval::TaskInterval};
use crate::util::date::{format_duration_opt, format_local, format_local_opt};

#[derive(Debug, Clone, Tabled)]
pub struct StopTaskOutput {
    #[tabled(rename = "Task")]
    pub task_name: String,
    #[tabled(rename = "Start Time", display = "format_local")]
    pub start_time: DateTime<Utc>,
    #[tabled(rename = "End Time", display = "format_local_opt")]
    pub end_time: Option<DateTime<Utc>>,
    #[tabled(rename = "Duration", display = "format_duration_opt")]
    pub duration: Option<Duration>,
}

impl From<(TaskInterval, Task)> for StopTaskOutput {
    fn from((interval, task): (TaskInterval, Task)) -> Self {
        StopTaskOutput {
            task_name: task.name,
            start_time: interval.start_time,
            end_time: interval.end_time,
            duration: interval.end_time.map(|t| t - interval.start_time),
        }
    }
}
