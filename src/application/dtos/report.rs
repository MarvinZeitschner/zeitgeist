use chrono::{DateTime, Duration, Utc};
use tabled::Tabled;

use crate::util::date::{format_duration, format_local, format_local_opt};

#[derive(Debug, Clone, Tabled)]
pub struct ReportSummaryOutput {
    #[tabled(rename = "Task")]
    pub task_name: String,

    #[tabled(rename = "Space")]
    pub space_name: String,

    #[tabled(rename = "Total", display = "format_duration")]
    pub total_duration: Duration,
}

#[derive(Debug, Clone, Tabled)]
pub struct GroupedReportSummaryOutput {
    #[tabled(rename = "Date")]
    pub date: String,

    #[tabled(rename = "Task")]
    pub task_name: String,

    #[tabled(rename = "Space")]
    pub space_name: String,

    #[tabled(rename = "Total", display = "format_duration")]
    pub total_duration: Duration,
}

#[derive(Debug, Clone, Tabled)]
#[tabled(display(Option, "tabled::derive::display::option", ""))]
pub struct ReportTaskOutput {
    #[tabled(rename = "Start Time", display = "format_local")]
    pub start_time: DateTime<Utc>,
    #[tabled(rename = "End Time", display = "format_local_opt")]
    pub end_time: Option<DateTime<Utc>>,
    #[tabled(rename = "Duration", display = "format_duration")]
    pub duration: Duration,
    #[tabled(rename = "Comment")]
    pub comment: Option<String>,
}
