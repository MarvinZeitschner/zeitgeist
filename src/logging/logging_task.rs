use chrono::Duration;
use entity::task::Model as TaskM;
use entity::task_interval::Model as IntervalM;
use tabled::Tabled;

use crate::util::date::format_duration;

#[derive(Tabled)]
pub struct TaskRow {
    #[tabled(rename = "Id")]
    id: i32,
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Total Duration")]
    total_duration: String,
}

impl From<(TaskM, Vec<IntervalM>)> for TaskRow {
    fn from((task, intervals): (TaskM, Vec<IntervalM>)) -> Self {
        let total_duration: Duration = intervals
            .iter()
            .filter_map(|interval| {
                interval
                    .end_time
                    .map(|end_time| end_time - interval.start_time)
            })
            .sum();

        TaskRow {
            id: task.id,
            name: task.name,
            total_duration: format_duration(total_duration),
        }
    }
}
