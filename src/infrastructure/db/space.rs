use std::sync::Arc;

use async_trait::async_trait;
use sea_orm::{DatabaseConnection, EntityTrait};
use tracing::instrument;

use entity::space::{Column as SpaceCol, Entity as SpaceE, Model as SpaceM};

use sea_orm::{entity::prelude::*, ColumnTrait, IntoActiveModel, QueryFilter};

use crate::domain::{
    error::DomainError,
    models::space::{NewSpace, Space},
    repositories::space::SpaceRepository,
};

#[derive(Debug)]
pub struct SeaOrmSpaceRepository {
    db: Arc<DatabaseConnection>,
}

impl SeaOrmSpaceRepository {
    #[instrument(level = "trace", skip(db))]
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    fn to_domain_model(model: SpaceM) -> Space {
        Space {
            id: model.id,
            name: model.name,
        }
    }
}

#[async_trait]
impl SpaceRepository for SeaOrmSpaceRepository {
    async fn find_by_id(&self, id: i32) -> Result<Option<Space>, DomainError> {
        let model = SpaceE::find_by_id(id)
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(model.map(Self::to_domain_model))
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Space>, DomainError> {
        let model = SpaceE::find()
            .filter(SpaceCol::Name.eq(name))
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(model.map(Self::to_domain_model))
    }

    async fn find_all(&self) -> Result<Vec<Space>, DomainError> {
        let model = SpaceE::find()
            .all(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(model.into_iter().map(Self::to_domain_model).collect())
    }

    async fn create(&self, space: NewSpace) -> Result<Space, DomainError> {
        let active_model = space.into_active_model();

        let res = active_model
            .insert(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(Self::to_domain_model(res))
    }
}
