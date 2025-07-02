use chrono::Duration;
use tabled::Tabled;

use crate::util::date::format_duration;

#[derive(Debug, Tabled)]
pub struct ListOutput {
    #[tabled(rename = "Id")]
    pub id: i32,
    #[tabled(rename = "Task")]
    pub name: String,
    #[tabled(rename = "Total Duration", display = "format_duration")]
    pub total_duration: Duration,
}
