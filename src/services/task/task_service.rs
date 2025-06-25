use entity::task::{self, ActiveModel as TaskAM, Entity as TaskE, Model as TaskM};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter};
use sea_orm::{
    ActiveValue::{NotSet, Set},
    DatabaseConnection,
};
use tracing::instrument;

use crate::services::task::error::TaskError;

#[instrument(level = "info", skip(db))]
pub async fn add_task(db: &DatabaseConnection, name: String) -> Result<TaskAM, TaskError> {
    tracing::info!("insert task");

    if (find_task_by_name(db, name.clone()).await).is_ok() {
        return Err(TaskError::DuplicateName(name.clone()));
    }

    let task = TaskAM {
        id: NotSet,
        name: Set(name),
    }
    .save(db)
    .await?;

    Ok(task)
}

#[instrument(level = "info", skip(db))]
pub async fn find_task_by_name(db: &DatabaseConnection, name: String) -> Result<TaskM, TaskError> {
    tracing::info!("select task by name");

    let task_res = task::Entity::find()
        .filter(task::Column::Name.eq(name.clone()))
        .one(db)
        .await?;

    match task_res {
        Some(task) => Ok(task),
        None => Err(TaskError::NotFound(name)),
    }
}

#[instrument(level = "info", skip(db))]
pub async fn remove_task(db: &DatabaseConnection, name: String) -> Result<TaskM, TaskError> {
    tracing::info!("deleting task");

    let task = find_task_by_name(db, name.clone())
        .await
        .map_err(|_| TaskError::NotFound(name.clone()))?;

    TaskE::delete_by_id(task.id).exec(db).await?;
    Ok(task)
}
