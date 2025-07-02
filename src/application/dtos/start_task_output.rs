use chrono::{DateTime, Utc};
use tabled::Tabled;

use crate::domain::models::{task::Task, task_interval::TaskInterval};
use crate::util::date::format_local;

#[derive(Debug, Clone, Tabled)]
pub struct StartTaskOutput {
    #[tabled(rename = "Task")]
    pub task_name: String,
    #[tabled(rename = "Start Time", display = "format_local")]
    pub start_time: DateTime<Utc>,
}

impl From<(TaskInterval, Task)> for StartTaskOutput {
    fn from((interval, task): (TaskInterval, Task)) -> Self {
        StartTaskOutput {
            task_name: task.name,
            start_time: interval.start_time,
        }
    }
}
