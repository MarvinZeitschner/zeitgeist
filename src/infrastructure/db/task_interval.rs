use std::sync::Arc;

use async_trait::async_trait;
use entity::task_interval::{
    ActiveModel as IntervalAM, Column as IntervalCol, Entity as IntervalE, Model as IntervalM,
};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{NotSet, Set},
    ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
};
use tracing::instrument;

use crate::domain::{
    error::DomainError, models::task_interval::TaskInterval,
    repositories::task_interval::TaskIntervalRepository,
};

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
            id: Some(model.id),
            task_id: model.task_id,
            start_time: model.start_time,
            end_time: model.end_time,
            comment: model.comment,
        }
    }

    fn from_domain_model(domain: &TaskInterval) -> IntervalAM {
        IntervalAM {
            id: domain.id.map(Set).unwrap_or(sea_orm::NotSet),
            task_id: Set(domain.task_id),
            start_time: Set(domain.start_time),
            end_time: Set(domain.end_time),
            comment: Set(domain.comment.clone()),
        }
    }
}

#[async_trait]
impl TaskIntervalRepository for SeaOrmTaskIntervalRepository {
    #[instrument(level = "debug", skip(self), err)]
    async fn create(&self, interval: &TaskInterval) -> Result<TaskInterval, DomainError> {
        let active_model = IntervalAM {
            id: sea_orm::NotSet,
            task_id: Set(interval.task_id),
            start_time: Set(interval.start_time),
            end_time: Set(interval.end_time),
            comment: NotSet,
        };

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
    async fn update(&self, interval: &TaskInterval) -> Result<TaskInterval, DomainError> {
        let id = interval.id.ok_or(DomainError::Other(
            "TaskInterval ID required for update".to_string(),
        ))?;
        let existing_model = IntervalE::find_by_id(id)
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?
            .ok_or(DomainError::TaskIntervalNotFound(id))?;

        let mut active_model: IntervalAM = existing_model.into();
        active_model.task_id = Set(interval.task_id);
        active_model.start_time = Set(interval.start_time);
        active_model.end_time = Set(interval.end_time);
        active_model.comment = Set(interval.comment.clone());
        let res = active_model
            .update(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;
        Ok(Self::to_domain_model(res))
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
}
