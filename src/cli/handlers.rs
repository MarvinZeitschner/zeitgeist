use std::sync::Arc;

use crate::{
    application::{
        commands::task::{
            CreateTaskCommandInput, ListTaskCommandInput, StartTaskCommandInput,
            StopTaskCommandInput,
        },
        services::task::TaskTrackingService,
    },
    cli::formatter::format_list_as_table,
    error::AppError,
};

pub async fn handle_task_add_command(
    service: Arc<TaskTrackingService>,
    name: String,
) -> Result<(), AppError> {
    let input = CreateTaskCommandInput { name };

    let task = service.create_task(input).await?;

    println!("{}", format_list_as_table(&[task], "Task created"));

    Ok(())
}

pub async fn handle_task_start_command(
    service: Arc<TaskTrackingService>,
    task_name: String,
) -> Result<(), AppError> {
    let input = StartTaskCommandInput { task_name };

    let interval = service.start_task(input).await?;

    println!("{}", format_list_as_table(&[interval], "Task started"));

    Ok(())
}

pub async fn handle_task_end_command(service: Arc<TaskTrackingService>) -> Result<(), AppError> {
    let input = StopTaskCommandInput {};

    let interval = service.stop_task(input).await?;

    println!("{}", format_list_as_table(&[interval], "Task stopped"));

    Ok(())
}

pub async fn handle_list_command(service: Arc<TaskTrackingService>) -> Result<(), AppError> {
    let tasks = service.get_all_tasks().await?;

    println!("{}", format_list_as_table(&tasks, "No tasks found"));

    Ok(())
}

pub async fn handle_list_task_command(
    service: Arc<TaskTrackingService>,
    task_name: String,
) -> Result<(), AppError> {
    let input = ListTaskCommandInput { task_name };

    let tasks = service.get_all_intervals_for_task(input).await?;

    println!("{}", format_list_as_table(&tasks, "No tasks found"));

    Ok(())
}
