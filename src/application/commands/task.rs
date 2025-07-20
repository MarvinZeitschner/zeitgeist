#[derive(Debug)]
pub struct GetTaskByNameCommand {
    pub task_name: String,
}

#[derive(Debug)]
pub struct CreateTaskCommand {
    pub task_name: String,
}

#[derive(Debug)]
pub struct StartTaskCommand {
    pub task_name: String,
}

#[derive(Debug)]
pub struct GetAllIntervalsForTaskCommand {
    pub task_id: i32,
}

#[derive(Debug)]
pub struct SuspendTaskCommand {}

#[derive(Debug)]
pub struct ResumeTaskCommand {}
