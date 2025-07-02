use chrono::{DateTime, Duration, Utc};
use tabled::Tabled;

use crate::{
    domain::models::{task::Task, task_interval::TaskInterval},
    util::date::{format_duration_opt, format_local, format_local_opt},
};

#[derive(Debug, Clone, Tabled)]
pub struct TaskIntervalOutput {
    #[tabled(skip)]
    pub id: i32,
    #[tabled(rename = "Task")]
    pub task_name: String,
    #[tabled(rename = "Start Time", display = "format_local")]
    pub start_time: DateTime<Utc>,
    #[tabled(rename = "End Time", display = "format_local_opt")]
    pub end_time: Option<DateTime<Utc>>,
    #[tabled(rename = "Duration", display = "format_duration_opt")]
    pub duration: Option<Duration>,
    #[tabled(skip)]
    pub is_running: bool,
}

impl From<(TaskInterval, Task)> for TaskIntervalOutput {
    fn from((interval, task): (TaskInterval, Task)) -> Self {
        TaskIntervalOutput {
            id: interval.id.unwrap_or_default(),
            task_name: task.name,
            start_time: interval.start_time,
            end_time: interval.end_time,
            duration: interval.duration(),
            is_running: interval.is_running(),
        }
    }
}

impl TaskIntervalOutput {
    pub fn start_task_output() {}
}
