use chrono::Duration;
use tabled::Tabled;

use crate::util::date::format_duration;

#[derive(Debug, Clone, Tabled)]
pub struct ReportOutput {
    #[tabled(rename = "Task")]
    pub task_name: String,

    #[tabled(rename = "Space")]
    pub space_name: String,

    #[tabled(rename = "Total", display = "format_duration")]
    pub total_duration: Duration,
}
