use crate::domain::repositories::reporting::GroupBy;
use chrono::{DateTime, Utc};

#[derive(Debug)]
pub struct GenerateReportCommand {
    pub space: Option<String>,
    pub task: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub group_by: Option<GroupBy>,
}
