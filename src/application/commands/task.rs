#[derive(Debug)]
pub struct GetTaskByNameCommand {
    pub task_name: String,
}

#[derive(Debug)]
pub struct CreateTaskCommand {
    pub task_name: String,
    pub space_name: Option<String>,
}

#[derive(Debug)]
pub struct StartTaskCommand {
    pub task_name: String,
}

#[derive(Debug)]
pub struct StopTaskCommand {
    pub comment: Option<String>,
}

#[derive(Debug)]
pub struct SuspendTaskCommand {}

#[derive(Debug)]
pub struct ResumeTaskCommand {}

#[derive(Debug)]
pub struct ListTaskIntervalsCommand {
    pub task_id: i32,
}

#[derive(Debug)]
pub struct MoveTaskCommand {
    pub task_name: String,
    pub space_name: String,
}
