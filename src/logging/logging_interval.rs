use entity::task_interval::Model as IntervalM;
use tabled::Tabled;

use crate::util::date::{format_duration, format_local, format_local_opt};

#[derive(Tabled)]
pub struct IntervalRow {
    #[tabled(rename = "Start")]
    pub start: String,
    #[tabled(rename = "End")]
    pub end: String,
    #[tabled(rename = "Duration")]
    pub duration: String,
    #[tabled(rename = "Comment")]
    pub comment: String,
}

impl<'a> From<&'a IntervalM> for IntervalRow {
    fn from(interval: &'a IntervalM) -> Self {
        let start = format_local(interval.start_time);
        let end = format_local_opt(interval.end_time, "-");
        let duration = interval
            .end_time
            .map(|end| format_duration(end - interval.start_time))
            .unwrap_or_else(|| "-".to_string());

        IntervalRow {
            start,
            end,
            duration,
            comment: interval.comment.clone().unwrap_or_default(),
        }
    }
}
