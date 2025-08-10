use std::sync::Arc;

use async_trait::async_trait;
use chrono::Duration;
use entity::{
    interval_suspension::Entity as SuspensionE,
    space::{Column as SpaceCol, Entity as SpaceE},
    task::{Column as TaskCol, Entity as TaskE},
    task_interval::{Column as IntervalCol, Entity as IntervalE},
};
use sea_orm::{
    entity::prelude::*, sea_query::Expr, DatabaseConnection, EntityTrait, FromQueryResult,
    QuerySelect,
};
use tracing::instrument;

use crate::domain::{
    error::DomainError,
    models::reports::summary_report::SummaryReport,
    repositories::reporting::{GroupBy, ReportFilter, ReportingRepository},
};

#[derive(Debug, FromQueryResult)]
struct TaskWithDurationQueryResult {
    group_key: Option<String>,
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
    async fn get_summary_report(
        &self,
        filter: ReportFilter,
        group_by: GroupBy,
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

        let (date_format, date_group_key) = match group_by {
            GroupBy::Daily => ("%Y-%m-%d", "group_key"),
            GroupBy::Weekly => ("%Y-%W", "group_key"),
            GroupBy::Monthly => ("%Y-%m", "group_key"),
            GroupBy::None => ("", ""),
        };

        if !date_format.is_empty() {
            let table_and_column = format!(
                "\"{}\".\"{}\"",
                IntervalE.table_name(),
                IntervalCol::StartTime.to_string()
            );
            query = query
                .column_as(
                    Expr::cust(format!("strftime('{}', {})", date_format, table_and_column)),
                    date_group_key,
                )
                .group_by(Expr::cust(date_group_key));
        } else {
            query = query.column_as(Expr::value(None::<String>), "group_key");
        }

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
                group_key: m.group_key,
                id: m.id,
                task_name: m.name,
                space_name: m.space_name.map_or("default".to_string(), |m| m),
                total_duration: Duration::seconds(m.total_duration.unwrap_or(0)),
            })
            .collect();

        Ok(reports)
    }
}

