use crate::domain::models::task::Task;

#[derive(Debug)]
pub struct TaskOutput {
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
