pub use sea_orm_migration::prelude::*;

mod m20250620_070418_task;
mod m20250625_113708_task_interval;
mod m20250626_161353_suspend;
mod m20250808_143133_space;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20250808_143133_space::Migration),
            Box::new(m20250620_070418_task::Migration),
            Box::new(m20250625_113708_task_interval::Migration),
            Box::new(m20250626_161353_suspend::Migration),
        ]
    }
}
