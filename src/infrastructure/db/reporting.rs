use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use entity::{
    interval_suspension::Entity as SuspensionE,
    space::{Column as SpaceCol, Entity as SpaceE},
    task::{Column as TaskCol, Entity as TaskE},
    task_interval::{Column as IntervalCol, Entity as IntervalE, Relation as IntevalRel},
};
use sea_orm::{
    entity::prelude::*, sea_query::Expr, DatabaseConnection, EntityTrait, FromQueryResult,
    JoinType, QuerySelect,
};
use tracing::instrument;

use crate::domain::{
    error::DomainError,
    models::reports::{summary_report::SummaryReport, task_report::TaskReport},
    repositories::reporting::{GroupBy, ReportFilter, ReportingRepository},
};

#[derive(Debug, FromQueryResult)]
struct TaskWithDurationQueryResult {
    id: i32,
    name: String,
    space_name: Option<String>,
    total_duration: Option<i64>,
}

#[derive(Debug, FromQueryResult)]
struct IntervalQueryResult {
    id: i32,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub comment: Option<String>,
    pub duration: i64,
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
    async fn get_summary_report(
        &self,
        filter: ReportFilter,
        _group_by: GroupBy,
    ) -> Result<Vec<SummaryReport>, DomainError> {
        let mut query = TaskE::find()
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
            .group_by(SpaceCol::Name);

        if let Some(space) = filter.space {
            query = query.filter(SpaceCol::Name.eq(space));
        }

        // Shouldn't happen
        if let Some(task) = filter.task {
            query = query.filter(TaskCol::Name.eq(task));
        }

        if let Some(from) = filter.from {
            query = query.filter(IntervalCol::StartTime.gte(from));
        }
        if let Some(to) = filter.to {
            query = query.filter(IntervalCol::EndTime.lte(to));
        }

        let reports = query
            .into_model::<TaskWithDurationQueryResult>()
            .all(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?
            .into_iter()
            .map(|m| SummaryReport {
                id: m.id,
                task_name: m.name,
                space_name: m.space_name.map_or("default".to_string(), |m| m),
                total_duration: Duration::seconds(m.total_duration.unwrap_or(0)),
            })
            .collect();

        Ok(reports)
    }

    async fn get_task_report(
        &self,
        from: Option<DateTime<Utc>>,
        to: Option<DateTime<Utc>>,
        task_name: &str,
    ) -> Result<Vec<TaskReport>, DomainError> {
        let mut query = IntervalE::find()
            .join(JoinType::InnerJoin, IntevalRel::Task.def())
            .filter(TaskCol::Name.eq(task_name))
            .select_only()
            .column(IntervalCol::Id)
            .column(IntervalCol::StartTime)
            .column(IntervalCol::EndTime)
            .column(IntervalCol::Comment)
            .column_as(
                Expr::cust(format!(
                    "CAST(
                        (JULIANDAY(COALESCE({i}.end_time, CURRENT_TIMESTAMP)) - JULIANDAY({i}.start_time)) * 86400
                        -
                        COALESCE((
                            SELECT SUM((JULIANDAY(COALESCE(s.end_time, CURRENT_TIMESTAMP)) - JULIANDAY(s.start_time)) * 86400)
                            FROM {s} s
                            WHERE s.interval_id = {i}.id
                        ), 0)
                    AS INTEGER)",
                    i = IntervalE.table_name(),
                    s = SuspensionE.table_name()
                )),
                "duration",
            );

        if let Some(from) = from {
            query = query.filter(IntervalCol::StartTime.gte(from));
        }
        if let Some(to) = to {
            query = query.filter(IntervalCol::EndTime.lte(to));
        }

        let models = query
            .into_model::<IntervalQueryResult>()
            .all(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(models
            .into_iter()
            .map(|m| TaskReport {
                id: m.id,
                start_time: m.start_time,
                end_time: m.end_time,
                comment: m.comment,
                duration: chrono::Duration::seconds(m.duration),
            })
            .collect())
    }
}
