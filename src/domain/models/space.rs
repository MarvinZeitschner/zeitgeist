use sea_orm::DeriveIntoActiveModel;
use tracing::instrument;

use entity::space::ActiveModel;

#[derive(Debug, Clone, PartialEq, Eq, DeriveIntoActiveModel)]
pub struct NewSpace {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    pub id: i32,
    pub name: String,
}

impl NewSpace {
    #[instrument(level = "trace", skip(name))]
    pub fn new(name: String) -> Self {
        Self { name }
    }
}
