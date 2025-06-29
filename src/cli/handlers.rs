use std::sync::Arc;

use crate::{
    application::{commands::task::CreateTaskCommandInput, services::task::TaskTrackingService},
    cli::formatter::format_tasks_list,
    error::AppError,
};

pub async fn handle_task_add_command(
    service: Arc<TaskTrackingService>,
    name: String,
) -> Result<(), AppError> {
    let input = CreateTaskCommandInput { name };

    let task = service.create_task(input).await?;

    println!("Task created: Id: {}, Name: {}", task.id, task.name);

    Ok(())
}

pub async fn handle_list_command(service: Arc<TaskTrackingService>) -> Result<(), AppError> {
    let tasks = service.get_all_tasks().await?;

    println!("{}", format_tasks_list(&tasks));

    Ok(())
}
