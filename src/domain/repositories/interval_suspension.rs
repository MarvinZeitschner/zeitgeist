use async_trait::async_trait;

use crate::domain::{
    error::DomainError,
    models::interval_suspension::{IntervalSuspension, NewIntervalSuspension},
};

use std::fmt::Debug;

#[async_trait]
pub trait IntervalSuspensionRepository: Send + Sync + Debug {
    async fn create(
        &self,
        interval: NewIntervalSuspension,
    ) -> Result<IntervalSuspension, DomainError>;
    async fn update(
        &self,
        interval: &IntervalSuspension,
    ) -> Result<IntervalSuspension, DomainError>;

    async fn find_by_id(&self, id: i32) -> Result<Option<IntervalSuspension>, DomainError>;
    async fn find_by_interval_id(
        &self,
        task_id: i32,
    ) -> Result<Vec<IntervalSuspension>, DomainError>;
    async fn find_running_suspension(&self) -> Result<Option<IntervalSuspension>, DomainError>;
}
