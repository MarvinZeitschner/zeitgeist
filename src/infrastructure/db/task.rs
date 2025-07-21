use std::sync::Arc;

use async_trait::async_trait;
use chrono::Duration;
use entity::{
    interval_suspension::Entity as SuspensionE,
    task::{Column as TaskCol, Entity as TaskE, Model as TaskM},
    task_interval::Entity as IntervalE,
};
use sea_orm::{
    entity::prelude::*, sea_query::Expr, ActiveModelTrait, ColumnTrait, DatabaseConnection,
    EntityTrait, FromQueryResult, IntoActiveModel, QueryFilter, QuerySelect,
};

use tracing::instrument;

use crate::domain::{
    error::DomainError,
    models::{
        task::{NewTask, Task},
        task_report::TaskReport,
    },
    repositories::task::TaskRepository,
};

#[derive(Debug, FromQueryResult)]
struct TaskWithDurationQueryResult {
    id: i32,
    name: String,
    total_duration: Option<i64>,
}

#[derive(Debug)]
pub struct SeaOrmTaskRepository {
    db: Arc<DatabaseConnection>,
}

impl SeaOrmTaskRepository {
    #[instrument(level = "trace", skip(db))]
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    fn to_domain_model(model: TaskM) -> Task {
        Task {
            id: model.id,
            name: model.name,
        }
    }
}

#[async_trait]
impl TaskRepository for SeaOrmTaskRepository {
    #[instrument(level = "debug", skip(self), err)]
    async fn find_by_id(&self, id: i32) -> Result<Option<Task>, DomainError> {
        let model = TaskE::find_by_id(id)
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(model.map(Self::to_domain_model))
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_by_name(&self, name: &str) -> Result<Option<Task>, DomainError> {
        let model = TaskE::find()
            .filter(TaskCol::Name.eq(name))
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(model.map(Self::to_domain_model))
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_all(&self) -> Result<Vec<Task>, DomainError> {
        let model = TaskE::find()
            .all(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(model.into_iter().map(Self::to_domain_model).collect())
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_all_with_duration(&self) -> Result<Vec<TaskReport>, DomainError> {
        let models = TaskE::find()
            .left_join(IntervalE)
            .select_only()
            .column(TaskCol::Id)
            .column(TaskCol::Name)
            .column_as(
                Expr::cust(
                    format!(
                        "CAST(SUM(
                            (JULIANDAY(COALESCE({interval_table}.end_time, CURRENT_TIMESTAMP)) - JULIANDAY({interval_table}.start_time)) * 86400
                            -
                            COALESCE((
                                SELECT SUM((JULIANDAY(COALESCE(s.end_time, CURRENT_TIMESTAMP)) - JULIANDAY(s.start_time)) * 86400)
                                FROM {suspension_table} s
                                WHERE s.interval_id = {interval_table}.id
                            ), 0)
                        ) AS INTEGER)",
                        interval_table = IntervalE.table_name(),
                        suspension_table = SuspensionE.table_name()
                    )
                ),
                "total_duration",
            )
            .group_by(TaskCol::Id)
            .group_by(TaskCol::Name)
            .into_model::<TaskWithDurationQueryResult>()
            .all(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        let reports = models
            .into_iter()
            .map(|m| TaskReport {
                id: m.id,
                name: m.name,
                total_duration: Duration::seconds(m.total_duration.unwrap_or(0)),
            })
            .collect();

        Ok(reports)
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn create(&self, task: NewTask) -> Result<Task, DomainError> {
        let active_model = task.into_active_model();

        let res = active_model
            .insert(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(Self::to_domain_model(res))
    }
}
