use std::sync::Arc;

use async_trait::async_trait;
use entity::task::{Column as TaskCol, Entity as TaskE, Model as TaskM};
use sea_orm::{
    entity::prelude::*, ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection,
    EntityTrait, IntoActiveModel, QueryFilter,
};

use tracing::instrument;

use crate::domain::{
    error::DomainError,
    models::task::{NewTask, Task},
    repositories::task::TaskRepository,
};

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
            space_id: model.space_id,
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
    async fn create(&self, task: NewTask) -> Result<Task, DomainError> {
        let active_model = task.into_active_model();

        let res = active_model
            .insert(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(Self::to_domain_model(res))
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn update(&self, task: Task) -> Result<Option<Task>, DomainError> {
        let existing_model = match TaskE::find_by_id(task.id)
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?
        {
            Some(model) => model,
            None => return Ok(None),
        };

        let mut active_model = existing_model.into_active_model();
        active_model.space_id = Set(task.space_id);

        let res = active_model
            .update(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(Some(Self::to_domain_model(res)))
    }
}
