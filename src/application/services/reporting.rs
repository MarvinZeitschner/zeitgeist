use std::sync::Arc;

use tracing::instrument;

use crate::{
    application::commands::reporting::GenerateReportCommand,
    domain::{
        error::DomainError,
        models::reports::summary_report::SummaryReport,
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
    ) -> Result<Vec<SummaryReport>, DomainError> {
        let filter = ReportFilter {
            space: input.space,
            task: input.task,
            from: input.from,
            to: input.to,
        };

        let group_by = input.group_by.unwrap_or(GroupBy::None);

        self.reporting_repo
            .get_summary_report(filter, group_by)
            .await
    }
}
