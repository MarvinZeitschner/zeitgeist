use chrono::{DateTime, Local, Utc};

pub fn format_duration(d: chrono::Duration) -> String {
    let secs = d.num_seconds();
    let hours = secs / 3600;
    let mins = (secs % 3600) / 60;
    let secs = secs % 60;
    format!("{:02}:{:02}:{:02}", hours, mins, secs)
}

pub fn format_local(dt: DateTime<Utc>) -> String {
    dt.with_timezone(&Local)
        .format("%Y-%m-%d %H:%M:%S")
        .to_string()
}

pub fn format_local_opt(dt: Option<DateTime<Utc>>, fallback: &str) -> String {
    dt.map(format_local).unwrap_or_else(|| fallback.to_string())
}
