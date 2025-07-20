use chrono::{DateTime, Duration, Utc};
use tabled::Tabled;

use crate::util::date::{format_duration_opt, format_local, format_local_opt};

#[derive(Debug, Clone, Tabled)]
#[tabled(display(Option, "tabled::derive::display::option", ""))]
pub struct TaskExecutionOutput {
    #[tabled(rename = "Task")]
    pub task_name: String,
    #[tabled(rename = "Start Time", display = "format_local")]
    pub start_time: DateTime<Utc>,
    #[tabled(rename = "End Time", display = "format_local_opt")]
    pub end_time: Option<DateTime<Utc>>,
    #[tabled(rename = "Duration", display = "format_duration_opt")]
    pub duration: Option<Duration>,
    #[tabled(rename = "Comment")]
    pub comment: Option<String>,
}
