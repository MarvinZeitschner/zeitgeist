use sea_orm::DeriveIntoActiveModel;
use tracing::instrument;

use entity::task::ActiveModel;

#[derive(Debug, Clone, PartialEq, Eq, DeriveIntoActiveModel)]
pub struct NewTask {
    pub name: String,
    pub space_id: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: i32,
    pub name: String,
}

impl NewTask {
    #[instrument(level = "trace", skip(name))]
    pub fn new(name: String, space_id: i32) -> Self {
        Self { name, space_id }
    }
}
