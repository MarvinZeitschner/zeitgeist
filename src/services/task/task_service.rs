use entity::task::ActiveModel as TaskAM;
use sea_orm::ActiveModelTrait;
use sea_orm::{
    ActiveValue::{NotSet, Set},
    DatabaseConnection,
};
use tracing::instrument;

use crate::error::AppError;

#[instrument(level = "info", skip(db))]
pub async fn add_task(db: &DatabaseConnection, name: String) -> Result<TaskAM, AppError> {
    tracing::info!("insert task");

    let task = TaskAM {
        id: NotSet,
        name: Set(name),
    }
    .save(db)
    .await?;

    Ok(task)
}
