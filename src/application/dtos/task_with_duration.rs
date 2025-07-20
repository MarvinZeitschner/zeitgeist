use sea_orm::FromQueryResult;

#[derive(Debug, FromQueryResult)]
pub struct TaskWithDuration {
    pub id: i32,
    pub name: String,
    pub total_duration: i64,
}
