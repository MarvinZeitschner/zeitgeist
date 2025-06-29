use std::sync::Arc;

use crate::{
    application::{commands::task::CreateTaskCommandInput, services::task::TaskTrackingService},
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
