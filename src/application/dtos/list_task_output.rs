use chrono::{DateTime, Duration, Utc};
use tabled::Tabled;

use crate::util::date::{format_duration, format_local, format_local_opt};

#[derive(Debug, Clone, Tabled)]
#[tabled(display(Option, "tabled::derive::display::option", ""))]
pub struct ListTaskOutput {
    #[tabled(rename = "Start Time", display = "format_local")]
    pub start_time: DateTime<Utc>,
    #[tabled(rename = "End Time", display = "format_local_opt")]
    pub end_time: Option<DateTime<Utc>>,
    #[tabled(rename = "Duration", display = "format_duration")]
    pub duration: Duration,
    #[tabled(rename = "Comment")]
    pub comment: Option<String>,
}
