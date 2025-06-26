use clap::Parser;
use dotenvy::dotenv;
use migration::{Migrator, MigratorTrait};
use zeitgeist::{
    cli::Cli,
    database,
    error::AppError,
    logging,
    presentation::task::presentation_task::{list_task_with_intervals_by_name, list_tasks},
    services::task::task_service::{add_task, end_task_by_name, remove_task, start_task_by_name},
};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();
    #[cfg(debug_assertions)]
    {
        logging::tracing::init();
    }

    if let Err(e) = cli().await {
        tracing::error!("{}", e);
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    Ok(())
}

async fn cli() -> Result<(), AppError> {
    let cli = Cli::parse();

    let db = database::connect_db().await?;
    Migrator::up(&db, None).await.unwrap();

    match cli.cmd {
        zeitgeist::cli::Commands::Add { name } => {
            add_task(&db, name).await?;
        }
        zeitgeist::cli::Commands::Rm { name } => {
            remove_task(&db, name).await?;
        }
        zeitgeist::cli::Commands::Start { name } => {
            start_task_by_name(&db, name).await?;
        }
        zeitgeist::cli::Commands::End(args) => {
            end_task_by_name(&db, args.name, args.comment).await?;
        }
        zeitgeist::cli::Commands::List(args) => {
            if let Some(name) = args.task {
                list_task_with_intervals_by_name(&db, name).await?;
            } else {
                list_tasks(&db).await?;
            }
        }
    };

    Ok(())
}
