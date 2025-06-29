use entity::task::Model as TaskM;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: Option<i32>,
    pub name: String,
}

impl From<TaskM> for Task {
    fn from(value: TaskM) -> Self {
        Self {
            id: Some(value.id),
            name: value.name,
        }
    }
}

impl Task {
    pub fn new(name: String) -> Self {
        Self { id: None, name }
    }
}
