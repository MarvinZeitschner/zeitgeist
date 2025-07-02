use tabled::Tabled;

use crate::domain::models::task::Task;

#[derive(Debug, Tabled)]
pub struct ListOutput {
    #[tabled(skip)]
    pub id: i32,
    pub name: String,
}

impl From<Task> for ListOutput {
    fn from(value: Task) -> Self {
        ListOutput {
            id: value.id.unwrap(),
            name: value.name,
        }
    }
}
