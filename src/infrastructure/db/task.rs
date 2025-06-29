use std::sync::Arc;

use async_trait::async_trait;
use entity::task::{ActiveModel as TaskAM, Column as TaskCol, Entity as TaskE, Model as TaskM};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{NotSet, Set},
    ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
};
use tracing::instrument;

use crate::domain::{error::DomainError, models::task::Task, repositories::task::TaskRepository};

#[derive(Debug)]
pub struct SeaOrmTaskRepository {
    db: Arc<DatabaseConnection>,
}

impl SeaOrmTaskRepository {
    #[instrument(level = "debug", skip(db))]
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    fn to_domain_model(model: TaskM) -> Task {
        Task {
            id: Some(model.id),
            name: model.name,
        }
    }

    fn from_domain_model(domain: &Task) -> TaskAM {
        TaskAM {
            id: domain.id.map(Set).unwrap_or(NotSet),
            name: Set(domain.name.clone()),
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
    async fn create(&self, task: &Task) -> Result<Task, DomainError> {
        let active_model = TaskAM {
            id: NotSet,
            name: Set(task.name.clone()),
        };

        let res = active_model
            .insert(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(Self::to_domain_model(res))
    }
}
