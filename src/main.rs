use std::sync::Arc;

use clap::Parser;
use dotenvy::dotenv;
use sea_orm::DatabaseConnection;
use zeitgeist::application::services::space::SpaceService;
use zeitgeist::application::services::task::TaskTrackingService;
use zeitgeist::cli::app::Cli;
use zeitgeist::cli::handlers::{
    handle_list_command, handle_list_task_command, handle_resume_command, handle_space_add_command,
    handle_suspend_command, handle_task_add_command, handle_task_end_command,
    handle_task_start_command,
};
use zeitgeist::error::AppError;
use zeitgeist::infrastructure::db::connection::connect_db;
use zeitgeist::infrastructure::db::interval_suspension::SeaOrmIntervalSuspensionRepository;
use zeitgeist::infrastructure::db::space::SeaOrmSpaceRepository;
use zeitgeist::infrastructure::db::task::SeaOrmTaskRepository;
use zeitgeist::infrastructure::db::task_interval::SeaOrmTaskIntervalRepository;
use zeitgeist::{cli, util};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();
    util::tracing::init();

    let cli = Cli::parse();

    let db: Arc<DatabaseConnection> = Arc::new(connect_db().await?);

    let task_repo = Arc::new(SeaOrmTaskRepository::new(Arc::clone(&db)));
    let task_interval_repo = Arc::new(SeaOrmTaskIntervalRepository::new(Arc::clone(&db)));
    let interval_suspension_repo =
        Arc::new(SeaOrmIntervalSuspensionRepository::new(Arc::clone(&db)));
    let space_repo = Arc::new(SeaOrmSpaceRepository::new(Arc::clone(&db)));

    let task_tracking_service = Arc::new(TaskTrackingService::new(
        space_repo.clone(),
        task_repo,
        task_interval_repo,
        interval_suspension_repo,
    ));
    let space_service = Arc::new(SpaceService::new(space_repo));

    let result = match cli.command {
        cli::app::Commands::AddTask {
            task_name,
            space_name,
        } => handle_task_add_command(task_tracking_service, task_name, space_name).await,
        cli::app::Commands::AddSpace { name } => {
            handle_space_add_command(space_service, name).await
        }
        cli::app::Commands::List(list_args) => match list_args.task {
            Some(task_name) => handle_list_task_command(task_tracking_service, task_name).await,
            None => handle_list_command(task_tracking_service).await,
        },
        cli::app::Commands::Start { task } => {
            handle_task_start_command(task_tracking_service, task).await
        }
        cli::app::Commands::End(end_args) => {
            handle_task_end_command(task_tracking_service, end_args.comment).await
        }
        cli::app::Commands::Suspend => handle_suspend_command(task_tracking_service).await,
        cli::app::Commands::Resume => handle_resume_command(task_tracking_service).await,
    };

    if let Err(e) = result {
        eprintln!("{}", &e.to_string());
        std::process::exit(1);
    }

    Ok(())
}
