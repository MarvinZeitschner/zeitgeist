use async_trait::async_trait;

use crate::domain::{
    error::DomainError,
    models::space::{NewSpace, Space},
};

use std::fmt::Debug;

#[async_trait]
pub trait SpaceRepository: Send + Sync + Debug {
    async fn find_by_id(&self, id: i32) -> Result<Option<Space>, DomainError>;
    async fn find_by_name(&self, name: &str) -> Result<Option<Space>, DomainError>;
    async fn find_all(&self) -> Result<Vec<Space>, DomainError>;

    async fn create(&self, space: NewSpace) -> Result<Space, DomainError>;
}
