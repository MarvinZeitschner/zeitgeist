use std::sync::Arc;

use tracing::instrument;

use crate::{
    application::commands::space::CreateSpaceCommand,
    domain::{
        error::DomainError,
        models::space::{NewSpace, Space},
        repositories::space::SpaceRepository,
    },
};

#[derive(Debug)]
pub struct SpaceService {
    space_repo: Arc<dyn SpaceRepository>,
}

impl SpaceService {
    #[instrument(level = "trace", skip_all)]
    pub fn new(space_repo: Arc<dyn SpaceRepository>) -> Self {
        Self { space_repo }
    }

    #[instrument(level = "info", skip(self), err)]
    pub async fn create_space(&self, input: CreateSpaceCommand) -> Result<Space, DomainError> {
        if self
            .space_repo
            .find_by_name(&input.space_name)
            .await?
            .is_some()
        {
            return Err(DomainError::SpaceAlreadyExists(input.space_name));
        }

        let new_space = NewSpace::new(input.space_name);

        let space = self.space_repo.create(new_space).await?;

        Ok(space)
    }
}
