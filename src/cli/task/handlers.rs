use std::sync::Arc;

use chrono::Duration;

use crate::{
    application::{
        commands::{
            space::CreateSpaceCommand,
            task::{
                CreateTaskCommand, GetTaskByNameCommand, ListTaskIntervalsCommand,
                ResumeTaskCommand, StartTaskCommand, StopTaskCommand, SuspendTaskCommand,
            },
        },
        dtos::{
            list_output::ListOutput, list_task_output::ListTaskOutput,
            task_execution_output::TaskExecutionOutput,
        },
        services::{space::SpaceService, task::TaskTrackingService},
    },
    cli::formatter::format_list_as_table,
    error::AppError,
};

pub async fn handle_task_add_command(
    service: Arc<TaskTrackingService>,
    task_name: String,
    space_name: Option<String>,
) -> Result<(), AppError> {
    let input = CreateTaskCommand {
        task_name,
        space_name,
    };

    let task = service.create_task(input).await?;

    let output = ListOutput {
        id: task.id,
        name: task.name,
        total_duration: Duration::zero(),
    };

    println!("{}", format_list_as_table(&[output], "Task created"));

    Ok(())
}

pub async fn handle_task_start_command(
    service: Arc<TaskTrackingService>,
    task_name: String,
) -> Result<(), AppError> {
    let input = StartTaskCommand { task_name };

    let (task, interval) = service.start_task(input).await?;

    let output = TaskExecutionOutput {
        task_name: task.name,
        start_time: interval.start_time,
        end_time: None,
        duration: None,
        comment: None,
    };

    println!("{}", format_list_as_table(&[output], "Task started"));

    Ok(())
}

pub async fn handle_task_end_command(
    service: Arc<TaskTrackingService>,
    comment: Option<String>,
) -> Result<(), AppError> {
    let input = StopTaskCommand { comment };

    let (task, task_interval_with_net_duration) = service.stop_task(input).await?;

    let output = TaskExecutionOutput {
        task_name: task.name,
        start_time: task_interval_with_net_duration.start_time,
        end_time: task_interval_with_net_duration.end_time,
        duration: Some(task_interval_with_net_duration.net_duration),
        comment: task_interval_with_net_duration.comment,
    };

    println!("{}", format_list_as_table(&[output], "Task stopped"));

    Ok(())
}

pub async fn handle_list_command(service: Arc<TaskTrackingService>) -> Result<(), AppError> {
    let tasks = service.get_all_tasks_with_duration().await?;

    let mut list_outputs: Vec<ListOutput> = Vec::new();

    for task in tasks {
        let output = ListOutput {
            id: task.id,
            name: task.name,
            total_duration: task.total_duration,
        };

        list_outputs.push(output);
    }

    println!("{}", format_list_as_table(&list_outputs, "No tasks found"));

    Ok(())
}

pub async fn handle_list_task_command(
    service: Arc<TaskTrackingService>,
    task_name: String,
) -> Result<(), AppError> {
    let input = GetTaskByNameCommand { task_name };

    let task = service.get_task_by_name(input).await?;

    let input = ListTaskIntervalsCommand { task_id: task.id };

    let intervals_with_net_duration = service
        .get_all_intervals_for_task_with_duration(input)
        .await?;

    let mut outputs: Vec<ListTaskOutput> =
        Vec::with_capacity(intervals_with_net_duration.capacity());

    for interval in intervals_with_net_duration {
        let output = ListTaskOutput {
            start_time: interval.start_time,
            end_time: interval.end_time,
            comment: interval.comment,
            duration: interval.net_duration,
        };

        outputs.push(output);
    }

    println!("{}", format_list_as_table(&outputs, "No Intervals found"));

    Ok(())
}

pub async fn handle_task_suspend_command(
    service: Arc<TaskTrackingService>,
) -> Result<(), AppError> {
    let input = SuspendTaskCommand {};

    service.suspend_task(input).await?;

    Ok(())
}

pub async fn handle_task_resume_command(service: Arc<TaskTrackingService>) -> Result<(), AppError> {
    let input = ResumeTaskCommand {};

    service.resume_task(input).await?;

    Ok(())
}

pub async fn handle_space_add_command(
    service: Arc<SpaceService>,
    space_name: String,
) -> Result<(), AppError> {
    let input = CreateSpaceCommand { space_name };

    service.create_space(input).await?;

    Ok(())
}
