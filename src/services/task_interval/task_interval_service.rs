use chrono::Utc;
use entity::task_interval::{
    ActiveModel as IntervalAM, Column as IntervalCol, Entity as IntervalE,
};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{NotSet, Set},
    ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
};
use tracing::instrument;

use crate::services::task_interval::error::TaskIntervalError;

#[instrument(level = "info", skip(db))]
pub async fn start_interval(
    db: &DatabaseConnection,
    task_id: i32,
) -> Result<IntervalAM, TaskIntervalError> {
    tracing::info!("start_interval");

    let running = IntervalE::find()
        .filter(IntervalCol::TaskId.eq(task_id))
        .filter(IntervalCol::EndTime.is_null())
        .one(db)
        .await?;

    if running.is_some() {
        return Err(TaskIntervalError::AlreadyRunning(task_id));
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
