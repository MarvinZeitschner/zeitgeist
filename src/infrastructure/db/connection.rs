use std::{env, path::PathBuf};

use directories::ProjectDirs;
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use crate::error::AppError;

pub async fn connect_db() -> Result<DatabaseConnection, AppError> {
    let url = get_db_url();

    if let Some(path) = url.strip_prefix("sqlite://") {
        if let Some(parent) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let mut opt = ConnectOptions::new(url);
    opt.max_connections(5);

    let db = Database::connect(opt).await?;
    Migrator::up(&db, None).await?;

    Ok(db)
}

pub fn get_default_db_path() -> PathBuf {
    let proj_dirs = ProjectDirs::from("com", "zeitgeist", "zeitgeist")
        .expect("Could not determine config directory");
    let config_dir = proj_dirs.config_dir();
    config_dir.join("zeitgeist.db?mode=rwc")
}

pub fn get_db_url() -> String {
    env::var("DATABASE_URL").unwrap_or_else(|_| {
        let db_path = get_default_db_path();
        format!("sqlite://{}", db_path.display())
    })
}
