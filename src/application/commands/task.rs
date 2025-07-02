#[derive(Debug)]
pub struct GetTaskByName {
    pub task_name: String,
}

#[derive(Debug)]
pub struct CreateTaskCommandInput {
    pub task_name: String,
}

#[derive(Debug)]
pub struct StartTaskCommandInput {
    pub task_name: String,
}

#[derive(Debug)]
pub struct GetAllIntervalsForTaskByName {
    pub task_name: String,
}

#[derive(Debug)]
pub struct GetAllIntervalsForTaskCommandInput {
    pub task_id: i32,
}
