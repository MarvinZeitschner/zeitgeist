use std::sync::Arc;

use async_trait::async_trait;
use chrono::Duration;
use entity::{
    interval_suspension::Entity as SuspensionE,
    space::{Column as SpaceCol, Entity as SpaceE},
    task::{Column as TaskCol, Entity as TaskE},
    task_interval::Entity as IntervalE,
};
use sea_orm::{
    entity::prelude::*, sea_query::Expr, DatabaseConnection, EntityTrait, FromQueryResult,
    QuerySelect,
};
use tracing::instrument;

use crate::domain::{
    error::DomainError,
    models::task_report::TaskReport,
    repositories::reporting::{GroupBy, ReportFilter, ReportingRepository},
};

#[derive(Debug, FromQueryResult)]
struct TaskWithDurationQueryResult {
    id: i32,
    name: String,
    space_name: Option<String>,
    total_duration: Option<i64>,
}

#[derive(Debug)]
pub struct SeaOrmReportingRepository {
    db: Arc<DatabaseConnection>,
}

impl SeaOrmReportingRepository {
    #[instrument(level = "trace", skip(db))]
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }
}

#[async_trait]
impl ReportingRepository for SeaOrmReportingRepository {
    async fn get_task_time_report(
        &self,
        _filter: ReportFilter,
        _group_by: GroupBy,
    ) -> Result<Vec<TaskReport>, DomainError> {
        let models = TaskE::find()
            .left_join(IntervalE)
            .left_join(SpaceE)
            .select_only()
            .column(TaskCol::Id)
            .column(TaskCol::Name)
            .column_as(SpaceCol::Name, "space_name")
            .column_as(
        Expr::cust(format!(
                    "CAST(SUM(
                        (JULIANDAY(COALESCE({i}.end_time, CURRENT_TIMESTAMP)) - JULIANDAY({i}.start_time)) * 86400
                        -
                        COALESCE((
                            SELECT SUM((JULIANDAY(COALESCE(s.end_time, CURRENT_TIMESTAMP)) - JULIANDAY(s.start_time)) * 86400)
                            FROM {s} s
                            WHERE s.interval_id = {i}.id
                        ), 0)
                    ) AS INTEGER)",
                    i = IntervalE.table_name(),
                    s = SuspensionE.table_name()
                )),
        "total_duration",
            )
            .group_by(TaskCol::Id)
            .group_by(TaskCol::Name)
            .group_by(SpaceCol::Name)
            .into_model::<TaskWithDurationQueryResult>()
            .all(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        let reports = models
            .into_iter()
            .map(|m| TaskReport {
                id: m.id,
                task_name: m.name,
                space_name: m.space_name.map_or("default".to_string(), |m| m),
                total_duration: Duration::seconds(m.total_duration.unwrap_or(0)),
            })
            .collect();

        Ok(reports)
    }
}
