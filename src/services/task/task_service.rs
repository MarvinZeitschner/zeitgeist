use entity::task::{ActiveModel as TaskAM, Column as TaskCol, Entity as TaskE, Model as TaskM};
use entity::task_interval::{Entity as IntervalE, Model as IntervalM};
use sea_orm::{
    ActiveValue::{NotSet, Set},
    ColumnTrait, DatabaseConnection, EntityTrait, ModelTrait, QueryFilter, QueryOrder,
};
use tracing::instrument;

use crate::services::{
    task::error::TaskError,
    task_interval::task_interval_service::{end_interval, start_interval},
};

#[instrument(level = "info", skip(db))]
pub async fn add_task(db: &DatabaseConnection, name: String) -> Result<i32, TaskError> {
    tracing::info!("add_task");

    if (find_task_by_name(db, name.clone()).await).is_ok() {
        return Err(TaskError::DuplicateName(name.clone()));
    }

    let task_am = TaskAM {
        id: NotSet,
        name: Set(name),
    };
    let task_res = TaskE::insert(task_am).exec(db).await?;

    Ok(task_res.last_insert_id)
}

#[instrument(level = "info", skip(db))]
pub async fn find_task_by_name(db: &DatabaseConnection, name: String) -> Result<TaskM, TaskError> {
    tracing::info!("find_task_by_name");

    let task_res = TaskE::find()
        .filter(TaskCol::Name.eq(name.clone()))
        .one(db)
        .await?;

    match task_res {
        Some(task) => Ok(task),
        None => Err(TaskError::NotFoundName(name)),
    }
}

#[instrument(level = "info", skip(db))]
pub async fn find_task_by_id(db: &DatabaseConnection, task_id: i32) -> Result<TaskM, TaskError> {
    tracing::info!("find_task_by_id");

    let task_res = TaskE::find_by_id(task_id).one(db).await?;

    match task_res {
        Some(task) => Ok(task),
        None => Err(TaskError::NotFoundId(task_id)),
    }
}

#[instrument(level = "info", skip(db))]
pub async fn remove_task(db: &DatabaseConnection, name: String) -> Result<TaskM, TaskError> {
    tracing::info!("remove_task");

    let task = find_task_by_name(db, name.clone())
        .await
        .map_err(|_| TaskError::NotFoundName(name.clone()))?;

    TaskE::delete_by_id(task.id).exec(db).await?;
    Ok(task)
}

#[instrument(level = "info", skip(db))]
pub async fn start_task_by_name(db: &DatabaseConnection, name: String) -> Result<TaskM, TaskError> {
    tracing::info!("start_task_by_name");

    let task: TaskM = match add_task(db, name.clone()).await {
        Ok(task_id) => find_task_by_id(db, task_id).await?,
        Err(TaskError::DuplicateName(_)) => find_task_by_name(db, name.clone()).await?,
        Err(e) => return Err(e),
    };

    if start_interval(db, task.id).await.is_err() {
        return Err(TaskError::AlreadyRunning(name));
    }

    Ok(task)
}

#[instrument(level = "info", skip(db))]
pub async fn end_task_by_name(
    db: &DatabaseConnection,
    name: String,
    comment: Option<String>,
) -> Result<TaskM, TaskError> {
    tracing::info!("end_task_by_name");

    let task = find_task_by_name(db, name.clone()).await?;

    let interval_res = end_interval(db, task.id, comment).await;

    match interval_res {
        Ok(_) => Ok(task),
        Err(err) => match err {
            crate::services::task_interval::error::IntervalError::NotRunning(_) => {
                Err(TaskError::NotRunning(task.name))
            }
            _ => Err(TaskError::Interval(err)),
        },
    }
}

#[instrument(level = "info", skip(db))]
pub async fn get_all_tasks(db: &DatabaseConnection) -> Result<Vec<TaskM>, TaskError> {
    tracing::info!("get_all_tasks");

    let tasks = TaskE::find().order_by_asc(TaskCol::Id).all(db).await?;

    Ok(tasks)
}

#[instrument(level = "info", skip(db))]
pub async fn get_all_tasks_with_intervals(
    db: &DatabaseConnection,
) -> Result<Vec<(TaskM, Vec<IntervalM>)>, TaskError> {
    tracing::info!("get_all_tasks");

    let tasks = TaskE::find()
        .order_by_asc(TaskCol::Id)
        .find_with_related(IntervalE)
        .all(db)
        .await?;

    Ok(tasks)
}

#[instrument(level = "info", skip(db))]
pub async fn get_tasks_and_intervals_by_name(
    db: &DatabaseConnection,
    name: String,
) -> Result<(TaskM, Vec<IntervalM>), TaskError> {
    tracing::info!("get_tasks_and_intervals_by_name");

    let task = find_task_by_name(db, name).await?;

    let intervals = task.find_related(IntervalE).all(db).await?;

    Ok((task, intervals))
}
