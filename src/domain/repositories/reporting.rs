use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::domain::{error::DomainError, models::reports::summary_report::SummaryReport};

use std::fmt::Debug;

#[derive(Debug, Clone)]
pub struct ReportFilter {
    pub space: Option<String>,
    pub task: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub enum GroupBy {
    Daily,
    Weekly,
    Monthly,
    None,
}

#[async_trait]
pub trait ReportingRepository: Send + Sync + Debug {
    async fn get_summary_report(
        &self,
        filter: ReportFilter,
        group_by: GroupBy,
    ) -> Result<Vec<SummaryReport>, DomainError>;
}
