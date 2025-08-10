use std::sync::Arc;

use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait,
    IntoActiveModel, QueryFilter,
};

use entity::interval_suspension::{
    ActiveModel as IntervalSuspensionAM, Column as IntervalSuspensionCol,
    Entity as IntervalSuspensionE, Model as IntervalSuspensionM,
};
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

    fn to_domain_model(model: IntervalSuspensionM) -> IntervalSuspension {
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
    ) -> Result<Option<IntervalSuspension>, DomainError> {
        let suspension_m = match IntervalSuspensionE::find_by_id(interval.id)
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?
        {
            Some(model) => model,
            None => return Ok(None),
        };

        let mut suspension_am: IntervalSuspensionAM = suspension_m.into();

        suspension_am.end_time = Set(interval.end_time);

        let suspension = suspension_am
            .update(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(Some(Self::to_domain_model(suspension)))
    }

    #[instrument(level = "debug", skip(self), err)]
    async fn find_running_suspension(&self) -> Result<Option<IntervalSuspension>, DomainError> {
        let running_suspension = IntervalSuspensionE::find()
            .filter(IntervalSuspensionCol::EndTime.is_null())
            .one(&*self.db)
            .await
            .map_err(|e| DomainError::RepositoryError(e.into()))?;

        Ok(running_suspension.map(Self::to_domain_model))
    }
}
