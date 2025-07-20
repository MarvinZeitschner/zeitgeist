use std::sync::Arc;

use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, DatabaseConnection, IntoActiveModel};

use entity::interval_suspension::Model as IntervalSuspensionM;
use tracing::instrument;

use crate::domain::{
    error::DomainError,
    models::interval_suspension::{IntervalSuspension, NewIntervalSuspension},
    repositories::interval_suspension::IntervalSuspensionRepository,
};

#[derive(Debug)]
pub struct SeaOrmIntervalSuspensionRepository {
    db: Arc<DatabaseConnection>,
}

impl SeaOrmIntervalSuspensionRepository {
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    pub fn to_domain_model(model: IntervalSuspensionM) -> IntervalSuspension {
        IntervalSuspension {
            id: model.id,
            interval_id: model.interval_id,
            start_time: model.start_time,
            end_time: model.end_time,
        }
    }
}

#[async_trait]
impl IntervalSuspensionRepository for SeaOrmIntervalSuspensionRepository {
    #[instrument(level = "debug", skip(self), err)]
    async fn create(
        &self,
        interval: NewIntervalSuspension,
    ) -> Result<IntervalSuspension, DomainError> {
        let active_model = interval.into_active_model();

        let res = active_model
            .insert(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(Self::to_domain_model(res))
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn update(
        &self,
        interval: &IntervalSuspension,
    ) -> Result<IntervalSuspension, DomainError> {
        todo!()
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_by_id(&self, _id: i32) -> Result<Option<IntervalSuspension>, DomainError> {
        todo!()
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_by_interval_id(
        &self,
        _task_id: i32,
    ) -> Result<Vec<IntervalSuspension>, DomainError> {
        todo!()
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_running_suspension(&self) -> Result<Option<IntervalSuspension>, DomainError> {
        todo!()
    }
}
