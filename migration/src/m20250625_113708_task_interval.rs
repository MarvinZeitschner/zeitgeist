use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(TaskInterval::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(TaskInterval::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(TaskInterval::TaskId).integer().not_null())
                    .col(
                        ColumnDef::new(TaskInterval::StartTime)
                            .timestamp()
                            .not_null(),
                    )
                    .col(ColumnDef::new(TaskInterval::EndTime).timestamp().null())
                    .col(
                        ColumnDef::new(TaskInterval::Comment)
                            .string()
                            .check(Expr::cust("LENGTH(comment) <= 127"))
                            .null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(TaskInterval::Table, TaskInterval::TaskId)
                            .to(Task::Table, Task::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(TaskInterval::Table).to_owned())
            .await?;

        Ok(())
    }
}

#[derive(DeriveIden)]
enum TaskInterval {
    Table,
    Id,
    TaskId,
    StartTime,
    EndTime,
    Comment,
}

#[derive(DeriveIden)]
enum Task {
    Table,
    Id,
}
