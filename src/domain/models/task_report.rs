use chrono::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct TaskReport {
    pub id: i32,
    pub name: String,
    pub total_duration: Duration,
}
