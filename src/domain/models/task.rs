use tracing::instrument;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: Option<i32>,
    pub name: String,
}

impl Task {
    #[instrument(level = "trace", skip(name))]
    pub fn new(name: String) -> Self {
        Self { id: None, name }
    }
}
