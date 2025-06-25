use clap::Parser;
use dotenvy::dotenv;
use zeitgeist::{
    cli::Cli,
    database,
    error::AppError,
    logging,
    services::task::task_service::{
        add_task, end_task_by_name, list_tasks_paginated, remove_task, start_task_by_name,
    },
};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();
    logging::tracing::init();

    if let Err(e) = cli().await {
        tracing::error!("{}", e);
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    // Migrator::up(&conn, None).await.unwrap();

    Ok(())
}

async fn cli() -> Result<(), AppError> {
    let cli = Cli::parse();

    let db = database::connect_db().await?;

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
        zeitgeist::cli::Commands::End { name } => {
            end_task_by_name(&db, name).await?;
        }
        zeitgeist::cli::Commands::List(_) => {
            list_tasks_paginated(&db).await?;
        }
    };

    Ok(())
}
