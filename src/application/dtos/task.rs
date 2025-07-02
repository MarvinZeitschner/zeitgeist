use tabled::Tabled;

use crate::domain::models::task::Task;

#[derive(Debug, Tabled)]
pub struct TaskOutput {
    #[tabled(skip)]
    pub id: i32,
    pub name: String,
}

impl From<Task> for TaskOutput {
    fn from(value: Task) -> Self {
        TaskOutput {
            id: value.id.unwrap(),
            name: value.name,
        }
    }
}
