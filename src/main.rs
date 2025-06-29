use std::sync::Arc;

use clap::Parser;
use dotenvy::dotenv;
use sea_orm::DatabaseConnection;
use zeitgeist::application::services::task::TaskTrackingService;
use zeitgeist::cli::app::Cli;
use zeitgeist::cli::handlers::{handle_list_command, handle_task_add_command};
use zeitgeist::error::AppError;
use zeitgeist::infrastructure::db::task::SeaOrmTaskRepository;
use zeitgeist::util::database::connect_db;
use zeitgeist::{cli, util};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();
    util::tracing::init();

    let cli = Cli::parse();

    let db: Arc<DatabaseConnection> = Arc::new(connect_db().await?);

    // if let Cli {
    //     command: cli::app::Commands::InitDb {},
    // } = &cli
    // {
    //     cli_io::print_success("Running database migrations...");
    //     migrations::Migrator::up(&*db, None).await?;
    //     cli_io::print_success("Database migrations completed.");
    //     return Ok(());
    // }

    let task_repo = Arc::new(SeaOrmTaskRepository::new(Arc::clone(&db)));

    let task_tracking_service = Arc::new(TaskTrackingService::new(task_repo));

    let result = match cli.command {
        cli::app::Commands::AddTask { name } => {
            handle_task_add_command(task_tracking_service, name).await
        }
        cli::app::Commands::List {} => handle_list_command(task_tracking_service).await,
    };

    if let Err(e) = result {
        eprintln!("{}", &e.to_string());
        std::process::exit(1);
    }

    Ok(())
}
