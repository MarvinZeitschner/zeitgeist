use tabled::Tabled;

use crate::domain::models::{task::Task, task_interval::TaskInterval};

#[derive(Debug, Clone, Tabled)]
pub struct TaskIntervalOutput {
    pub id: i32,
    pub task_name: String,
    pub start_time: String,
    pub end_time: String,
    pub duration: String,
    pub is_running: bool,
}

impl From<(TaskInterval, Task)> for TaskIntervalOutput {
    fn from((interval, task): (TaskInterval, Task)) -> Self {
        let duration = interval
            .total_raw_duration()
            .map(|d| {
                let hours = d.num_hours();
                let minutes = d.num_minutes() % 60;
                let seconds = d.num_seconds() % 60;
                format!("{}h {}m {}s", hours, minutes, seconds)
            })
            .unwrap_or_else(|| "Running".to_string());

        let formatted_start_time = interval.start_time.format("%Y-%m-%d %H:%M:%S").to_string();
        let formatted_end_time = interval
            .end_time
            .map(|t| t.format("%H:%M:%S").to_string())
            .unwrap_or_else(|| "N/A".to_string());

        TaskIntervalOutput {
            id: interval.id.unwrap_or_default(),
            task_name: task.name,
            start_time: formatted_start_time,
            end_time: formatted_end_time,
            duration,
            is_running: interval.is_running(),
        }
    }
}