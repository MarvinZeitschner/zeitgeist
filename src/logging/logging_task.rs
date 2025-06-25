use entity::task::Model as TaskM;
use tabled::Tabled;

#[derive(Tabled)]
pub struct TaskRow {
    #[tabled(rename = "Id")]
    id: i32,
    #[tabled(rename = "Name")]
    name: String,
}

impl From<TaskM> for TaskRow {
    fn from(model: TaskM) -> Self {
        TaskRow {
            id: model.id,
            name: model.name,
        }
    }
}
