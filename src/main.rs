use clap::Parser;
use dotenvy::dotenv;
use migration::{Migrator, MigratorTrait};
use zeitgeist::{cli::Cli, database, error::AppError, logging};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();
    logging::init();

    let _cli = Cli::parse();

    let conn = database::connect_db().await?;
    Migrator::up(&conn, None).await.unwrap();

    Ok(())
}
