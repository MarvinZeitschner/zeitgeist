use entity::task::{self, ActiveModel as TaskAM, Entity as TaskE, Model as TaskM};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter};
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

#[instrument(level = "info", skip(db))]
pub async fn find_task_by_name(
    db: &DatabaseConnection,
    name: String,
) -> Result<Option<TaskM>, AppError> {
    tracing::info!("select task by name");

    let task = task::Entity::find()
        .filter(task::Column::Name.eq(name))
        .one(db)
        .await?;

    Ok(task)
}

#[instrument(level = "info", skip(db))]
pub async fn remove_task(db: &DatabaseConnection, name: String) -> Result<TaskM, AppError> {
    tracing::info!("deleting task");

    let task = find_task_by_name(db, name.clone()).await?;

    match task {
        Some(task) => {
            TaskE::delete_by_id(task.id).exec(db).await?;
            Ok(task)
        }
        None => Err(AppError::Db(sea_orm::DbErr::RecordNotFound(name))),
    }
}
