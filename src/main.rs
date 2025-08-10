use std::sync::Arc;

use clap::Parser;
use dotenvy::dotenv;
use sea_orm::DatabaseConnection;
use zeitgeist::application::services::reporting::ReportingService;
use zeitgeist::application::services::space::SpaceService;
use zeitgeist::application::services::task::TaskTrackingService;
use zeitgeist::cli::app::Cli;
use zeitgeist::cli::reporting::handlers::handle_report_command;
use zeitgeist::cli::space::handlers::handle_space_add_command;
use zeitgeist::cli::task::handlers::{
    handle_list_task_command, handle_task_add_command, handle_task_end_command,
    handle_task_move_command, handle_task_resume_command, handle_task_start_command,
    handle_task_suspend_command,
};
use zeitgeist::error::AppError;
use zeitgeist::infrastructure::db::connection::connect_db;
use zeitgeist::infrastructure::db::interval_suspension::SeaOrmIntervalSuspensionRepository;
use zeitgeist::infrastructure::db::reporting::SeaOrmReportingRepository;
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
    let report_repo = Arc::new(SeaOrmReportingRepository::new(Arc::clone(&db)));

    let task_tracking_service = Arc::new(TaskTrackingService::new(
        space_repo.clone(),
        task_repo,
        task_interval_repo,
        interval_suspension_repo,
    ));
    let space_service = Arc::new(SpaceService::new(space_repo));
    let report_service = Arc::new(ReportingService::new(report_repo));

    let result = match cli.command {
        cli::app::Commands::Task(task_commands) => match task_commands {
            cli::app::TaskCommands::Add { name, space } => {
                handle_task_add_command(task_tracking_service, name, space).await
            }
            cli::app::TaskCommands::Start { name } => {
                handle_task_start_command(task_tracking_service, name).await
            }
            cli::app::TaskCommands::End { comment } => {
                handle_task_end_command(task_tracking_service, comment).await
            }
            cli::app::TaskCommands::Suspend => {
                handle_task_suspend_command(task_tracking_service).await
            }
            cli::app::TaskCommands::Resume => {
                handle_task_resume_command(task_tracking_service).await
            }
            cli::app::TaskCommands::Log { name } => {
                handle_list_task_command(task_tracking_service, name).await
            }
            cli::app::TaskCommands::Move { task, space } => {
                handle_task_move_command(task_tracking_service, task, space).await
            }
        },
        cli::app::Commands::Space(space_commands) => match space_commands {
            cli::app::SpaceCommands::Add { name } => {
                handle_space_add_command(space_service, name).await
            }
        },
        cli::app::Commands::Report(report_args) => {
            handle_report_command(report_service, report_args).await
        }
    };

    if let Err(e) = result {
        eprintln!("{}", &e.to_string());
        std::process::exit(1);
    }

    Ok(())
}
