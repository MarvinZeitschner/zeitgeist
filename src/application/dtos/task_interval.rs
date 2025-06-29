use tabled::Tabled;

#[derive(Debug, Clone, Tabled)]
pub struct TaskIntervalOutput {
    pub id: i32,
    pub task_name: String,
    pub start_time: String,
    pub end_time: String,
    pub duration: String,
    pub is_running: bool,
}
