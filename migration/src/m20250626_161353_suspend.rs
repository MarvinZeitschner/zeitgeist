use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(IntervalSuspension::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(IntervalSuspension::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(IntervalSuspension::IntervalId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(IntervalSuspension::StartTime)
                            .timestamp()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(IntervalSuspension::EndTime)
                            .timestamp()
                            .null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(IntervalSuspension::Table, IntervalSuspension::IntervalId)
                            .to(TaskInterval::Table, TaskInterval::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(IntervalSuspension::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum IntervalSuspension {
    Table,
    Id,
    IntervalId,
    StartTime,
    EndTime,
}

#[derive(DeriveIden)]
enum TaskInterval {
    Table,
    Id,
}
