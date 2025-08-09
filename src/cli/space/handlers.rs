use std::sync::Arc;

use crate::{
    application::{commands::space::CreateSpaceCommand, services::space::SpaceService},
    error::AppError,
};

pub async fn handle_space_add_command(
    service: Arc<SpaceService>,
    space_name: String,
) -> Result<(), AppError> {
    let input = CreateSpaceCommand { space_name };

    service.create_space(input).await?;

    Ok(())
}
