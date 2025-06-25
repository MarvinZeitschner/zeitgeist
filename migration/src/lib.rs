pub use sea_orm_migration::prelude::*;

mod m20250620_070418_task;
mod m20250625_113708_task_interval;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20250620_070418_task::Migration),
            Box::new(m20250625_113708_task_interval::Migration),
        ]
    }
}
