use chrono::Local;
use entity::task_interval::Model as IntervalM;
use tabled::Tabled;

use crate::util::date::format_duration;

#[derive(Tabled)]
pub struct IntervalRow {
    #[tabled(rename = "Start")]
    pub start: String,
    #[tabled(rename = "End")]
    pub end: String,
    #[tabled(rename = "Duration")]
    pub duration: String,
}

impl<'a> From<&'a IntervalM> for IntervalRow {
    fn from(interval: &'a IntervalM) -> Self {
        let start_local = interval.start_time.with_timezone(&Local);
        let end_local = interval.end_time.map(|dt| dt.with_timezone(&Local));

        let start = start_local.format("%Y-%m-%d %H:%M:%S").to_string();
        let end = end_local
            .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_else(|| "-".to_string());

        let duration = interval
            .end_time
            .map(|end| {
                let d = end - interval.start_time;
                format_duration(d)
            })
            .unwrap_or_else(|| "-".to_string());

        IntervalRow {
            start,
            end,
            duration,
        }
    }
}
