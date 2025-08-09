use std::sync::Arc;

use tracing::instrument;

use crate::{
    application::commands::reporting::GenerateReportCommand,
    domain::{
        error::DomainError,
        models::task_report::TaskReport,
        repositories::reporting::{GroupBy, ReportFilter, ReportingRepository},
    },
};

#[derive(Debug)]
pub struct ReportingService {
    reporting_repo: Arc<dyn ReportingRepository>,
}

impl ReportingService {
    #[instrument(level = "trace", skip_all)]
    pub fn new(reporting_repo: Arc<dyn ReportingRepository>) -> Self {
        Self { reporting_repo }
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn generate_report(
        &self,
        input: GenerateReportCommand,
    ) -> Result<Vec<TaskReport>, DomainError> {
        let filter = ReportFilter {
            space: input.space,
            task: input.task,
            from: input.from,
            to: input.to,
        };

        let group_by = match input.group_by.as_deref() {
            Some("daily") => GroupBy::Daily,
            Some("weekly") => GroupBy::Weekly,
            Some("monthly") => GroupBy::Monthly,
            _ => GroupBy::None,
        };

        self.reporting_repo
            .get_task_time_report(filter, group_by)
            .await
    }
}
