use chrono::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct SummaryReport {
    pub group_key: Option<String>,
    pub id: i32,
    pub task_name: String,
    pub space_name: String,
    pub total_duration: Duration,
}
