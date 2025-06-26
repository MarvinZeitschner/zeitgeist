use sea_orm::DatabaseConnection;
use tabled::settings::Panel;
use tabled::{settings::Style, Table};
use tracing::instrument;

use crate::logging::logging_interval::IntervalRow;
use crate::services::task::task_service::{
    get_all_tasks_with_intervals, get_tasks_and_intervals_by_name,
};
use crate::util::date::format_duration;
use crate::{logging::logging_task::TaskRow, services::task::error::TaskError};

#[instrument(level = "info", skip(db))]
pub async fn list_tasks(db: &DatabaseConnection) -> Result<(), TaskError> {
    tracing::info!("list_tasks");

    let tasks = get_all_tasks_with_intervals(db).await?;

    let rows: Vec<TaskRow> = tasks.into_iter().map(TaskRow::from).collect();

    let mut table = Table::new(rows);
    table.with(Style::markdown());

    println!("{table}");

    Ok(())
}

#[instrument(level = "info", skip(db))]
pub async fn list_task_with_intervals_by_name(
    db: &DatabaseConnection,
    name: String,
) -> Result<(), TaskError> {
    tracing::info!("list_task_with_intervals");

    let (task, intervals) = get_tasks_and_intervals_by_name(db, name).await?;

    let total_duration = intervals
        .iter()
        .filter_map(|interval| interval.end_time.map(|end| end - interval.start_time))
        .fold(chrono::Duration::zero(), |acc, d| acc + d);

    let mut rows: Vec<IntervalRow> = intervals
        .into_iter()
        .map(|interval| IntervalRow::from(&interval))
        .collect();

    rows.push(IntervalRow {
        start: String::new(),
        end: String::new(),
        duration: format_duration(total_duration),
        comment: "".to_owned(),
    });

    let mut table = Table::new(rows);
    table.with(Style::markdown());
    table.with(Panel::header(task.name));

    println!("{table}");

    Ok(())
}
