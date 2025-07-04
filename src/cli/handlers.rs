use std::sync::Arc;

use chrono::Duration;

use crate::{
    application::{
        commands::task::{
            CreateTaskCommandInput, GetAllIntervalsForTaskCommandInput, GetTaskByName,
            StartTaskCommandInput,
        },
        dtos::{
            list_output::ListOutput, list_task_output::ListTaskOutput,
            start_task_output::StartTaskOutput, stop_task_output::StopTaskOutput,
        },
        services::task::TaskTrackingService,
    },
    cli::formatter::format_list_as_table,
    domain::error::DomainError,
    error::AppError,
};

pub async fn handle_task_add_command(
    service: Arc<TaskTrackingService>,
    task_name: String,
) -> Result<(), AppError> {
    let input = CreateTaskCommandInput { task_name };

    let task = service.create_task(input).await?;

    let output = ListOutput {
        id: task.id.unwrap(),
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
    let input = StartTaskCommandInput { task_name };

    let (task, interval) = service.start_task(input).await?;

    let output = StartTaskOutput {
        task_name: task.name,
        start_time: interval.start_time,
    };

    println!("{}", format_list_as_table(&[output], "Task started"));

    Ok(())
}

pub async fn handle_task_end_command(
    service: Arc<TaskTrackingService>,
    comment: Option<String>,
) -> Result<(), AppError> {
    let (task, interval) = service.stop_task(comment).await?;

    let output = StopTaskOutput {
        task_name: task.name,
        start_time: interval.start_time,
        end_time: interval.end_time,
        duration: interval.duration(),
        comment: interval.comment,
    };

    println!("{}", format_list_as_table(&[output], "Task stopped"));

    Ok(())
}

pub async fn handle_list_command(service: Arc<TaskTrackingService>) -> Result<(), AppError> {
    let tasks = service.get_all_tasks().await?;

    let mut list_outputs: Vec<ListOutput> = Vec::new();

    for task in tasks {
        let task_id = task.id.ok_or_else(|| {
            DomainError::Other(format!("Task with name '{}' has no ID", task.name))
        })?;

        let input = GetAllIntervalsForTaskCommandInput { task_id };

        let (_, intervals) = service.get_all_intervals_for_task(input).await?;

        let total_duration = intervals.iter().fold(Duration::zero(), |acc, interval| {
            acc + interval.duration_with_default()
        });

        let output = ListOutput {
            id: task.id.unwrap(),
            name: task.name,
            total_duration,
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
    let input = GetTaskByName { task_name };

    let task = service.get_task_by_name(input).await?;

    let input = GetAllIntervalsForTaskCommandInput {
        task_id: task.id.unwrap(),
    };

    let (_, intervals) = service.get_all_intervals_for_task(input).await?;

    let mut outputs: Vec<ListTaskOutput> = Vec::with_capacity(intervals.capacity());

    for interval in intervals {
        let output = ListTaskOutput {
            start_time: interval.start_time,
            end_time: interval.end_time,
            duration: interval.duration_with_default(),
            comment: interval.comment,
        };

        outputs.push(output);
    }

    println!("{}", format_list_as_table(&outputs, "No Intervals found"));

    Ok(())
}
