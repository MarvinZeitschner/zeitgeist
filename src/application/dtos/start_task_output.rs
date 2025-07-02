use chrono::{DateTime, Utc};
use tabled::Tabled;

use crate::util::date::format_local;

#[derive(Debug, Clone, Tabled)]
pub struct StartTaskOutput {
    #[tabled(rename = "Task")]
    pub task_name: String,
    #[tabled(rename = "Start Time", display = "format_local")]
    pub start_time: DateTime<Utc>,
}
