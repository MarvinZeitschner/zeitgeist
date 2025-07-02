#[derive(Debug)]
pub struct CreateTaskCommandInput {
    pub name: String,
}

#[derive(Debug)]
pub struct StartTaskCommandInput {
    pub task_name: String,
}

#[derive(Debug)]
pub struct StopTaskCommandInput {}

#[derive(Debug)]
pub struct ListTaskCommandInput {
    pub task_name: String,
}
