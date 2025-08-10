use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use entity::{
    interval_suspension::Entity as IntervalSuspensionE,
    task_interval::{
        ActiveModel as IntervalAM, Column as IntervalCol, Entity as IntervalE, Model as IntervalM,
    },
};
use sea_orm::{
    sea_query::Expr, ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection,
    EntityName, EntityTrait, FromQueryResult, IntoActiveModel, QueryFilter, QuerySelect,
};
use tracing::instrument;

use crate::domain::{
    error::DomainError,
    models::task_interval::{NewTaskInterval, TaskInterval, TaskIntervalWithNetDuration},
    repositories::task_interval::TaskIntervalRepository,
};

#[derive(Debug, Clone, PartialEq, FromQueryResult)]
struct TaskIntervalWithNetDurationQueryResult {
    pub id: i32,
    pub task_id: i32,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub comment: Option<String>,
    pub net_duration: i64,
}

#[derive(Debug)]
pub struct SeaOrmTaskIntervalRepository {
    db: Arc<DatabaseConnection>,
}

impl SeaOrmTaskIntervalRepository {
    #[instrument(level = "trace", skip(db))]
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    fn to_domain_model(model: IntervalM) -> TaskInterval {
        TaskInterval {
            id: model.id,
            task_id: model.task_id,
            start_time: model.start_time,
            end_time: model.end_time,
            comment: model.comment,
        }
    }
}

#[async_trait]
impl TaskIntervalRepository for SeaOrmTaskIntervalRepository {
    #[instrument(level = "debug", skip(self), err)]
    async fn create(&self, interval: NewTaskInterval) -> Result<TaskInterval, DomainError> {
        let active_model = interval.into_active_model();

        let res = active_model
            .insert(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(Self::to_domain_model(res))
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_by_id(&self, id: i32) -> Result<Option<TaskInterval>, DomainError> {
        let model = IntervalE::find_by_id(id)
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(model.map(Self::to_domain_model))
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_running_interval(&self) -> Result<Option<TaskInterval>, DomainError> {
        let model = IntervalE::find()
            .filter(IntervalCol::EndTime.is_null())
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(model.map(Self::to_domain_model))
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn update(&self, interval: &TaskInterval) -> Result<Option<TaskInterval>, DomainError> {
        let id = interval.id;
        let existing_model = match IntervalE::find_by_id(id)
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?
        {
            Some(model) => model,
            None => return Ok(None),
        };

        let mut active_model: IntervalAM = existing_model.into();
        active_model.task_id = Set(interval.task_id);
        active_model.start_time = Set(interval.start_time);
        active_model.end_time = Set(interval.end_time);
        active_model.comment = Set(interval.comment.clone());

        let res = active_model
            .update(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(Some(Self::to_domain_model(res)))
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_by_task_id(&self, task_id: i32) -> Result<Vec<TaskInterval>, DomainError> {
        let models = IntervalE::find()
            .filter(IntervalCol::TaskId.eq(task_id))
            .all(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(models.into_iter().map(Self::to_domain_model).collect())
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_by_task_id_with_net_duration(
        &self,
        task_id: i32,
    ) -> Result<Vec<TaskIntervalWithNetDuration>, DomainError> {
        let models = IntervalE::find()
            .select_only()
            .column(IntervalCol::Id)
            .column(IntervalCol::TaskId)
            .column(IntervalCol::StartTime)
            .column(IntervalCol::EndTime)
            .column(IntervalCol::Comment)
            .column_as(
                Expr::cust(
                    format!(
                        "CAST(
                            (JULIANDAY(COALESCE({interval_table}.end_time, CURRENT_TIMESTAMP)) - JULIANDAY({interval_table}.start_time)) * 86400
                            -
                            COALESCE((
                                SELECT SUM((JULIANDAY(COALESCE(s.end_time, CURRENT_TIMESTAMP)) - JULIANDAY(s.start_time)) * 86400)
                                FROM {suspension_table} s
                                WHERE s.interval_id = {interval_table}.id
                            ), 0)
                        AS INTEGER)",
                        interval_table = IntervalE.table_name(),
                        suspension_table = IntervalSuspensionE.table_name()
                    )
                ),
                "net_duration",
            )
            .filter(IntervalCol::TaskId.eq(task_id))
            .into_model::<TaskIntervalWithNetDurationQueryResult>()
            .all(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        let results = models
            .into_iter()
            .map(|m| TaskIntervalWithNetDuration {
                id: m.id,
                task_id: m.task_id,
                start_time: m.start_time,
                end_time: m.end_time,
                comment: m.comment,
                net_duration: Duration::seconds(m.net_duration),
            })
            .collect();

        Ok(results)
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_by_id_with_net_duration(
        &self,
        id: i32,
    ) -> Result<Option<TaskIntervalWithNetDuration>, DomainError> {
        let model = IntervalE::find()
            .select_only()
            .column(IntervalCol::Id)
            .column(IntervalCol::TaskId)
            .column(IntervalCol::StartTime)
            .column(IntervalCol::EndTime)
            .column(IntervalCol::Comment)
            .column_as(
                Expr::cust(
                    format!(
                        "CAST(
                            (JULIANDAY(COALESCE({interval_table}.end_time, CURRENT_TIMESTAMP)) - JULIANDAY({interval_table}.start_time)) * 86400
                            -
                            COALESCE((
                                SELECT SUM((JULIANDAY(COALESCE(s.end_time, CURRENT_TIMESTAMP)) - JULIANDAY(s.start_time)) * 86400)
                                FROM {suspension_table} s
                                WHERE s.interval_id = {interval_table}.id
                            ), 0)
                        AS INTEGER)",
                        interval_table = IntervalE.table_name(),
                        suspension_table = IntervalSuspensionE.table_name()
                    )
                ),
                "net_duration",
            )
            .filter(IntervalCol::Id.eq(id))
            .into_model::<TaskIntervalWithNetDurationQueryResult>()
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        let result = model.map(|m| TaskIntervalWithNetDuration {
            id: m.id,
            task_id: m.task_id,
            start_time: m.start_time,
            end_time: m.end_time,
            comment: m.comment,
            net_duration: Duration::seconds(m.net_duration),
        });

        Ok(result)
    }
}
