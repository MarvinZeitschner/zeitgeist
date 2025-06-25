use chrono::Utc;
use entity::task_interval::{
    ActiveModel as IntervalAM, Column as IntervalCol, Entity as IntervalE, Model as IntervalM,
};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{NotSet, Set},
    ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
};
use tracing::instrument;

use crate::services::task_interval::error::IntervalError;

#[instrument(level = "info", skip(db))]
pub async fn get_running_interval_by_task_id(
    db: &DatabaseConnection,
    task_id: i32,
) -> Result<IntervalM, IntervalError> {
    tracing::info!("get_running_interval_by_task_id");

    let running = IntervalE::find()
        .filter(IntervalCol::TaskId.eq(task_id))
        .filter(IntervalCol::EndTime.is_null())
        .one(db)
        .await?;

    match running {
        Some(interval) => Ok(interval),
        None => Err(IntervalError::NotFoundTaskId(task_id)),
    }
}

#[instrument(level = "info", skip(db))]
pub async fn start_interval(
    db: &DatabaseConnection,
    task_id: i32,
) -> Result<IntervalAM, IntervalError> {
    tracing::info!("start_interval");

    let running = get_running_interval_by_task_id(db, task_id).await;

    if running.is_ok() {
        return Err(IntervalError::AlreadyRunning(task_id));
    }

    let interval = IntervalAM {
        id: NotSet,
        task_id: Set(task_id),
        start_time: Set(Utc::now()),
        end_time: Set(None),
        note: Set(None),
    }
    .save(db)
    .await?;

    Ok(interval)
}

#[instrument(level = "info", skip(db))]
pub async fn end_interval(
    db: &DatabaseConnection,
    task_id: i32,
) -> Result<IntervalM, IntervalError> {
    tracing::info!("end_interval");

    let running = get_running_interval_by_task_id(db, task_id).await;

    let mut interval: IntervalAM = match running {
        Ok(interval) => interval.into(),
        Err(_) => return Err(IntervalError::NotRunning(task_id)),
    };

    interval.end_time = Set(Some(Utc::now()));

    let updated_interval = interval.update(db).await?;

    Ok(updated_interval)
}
