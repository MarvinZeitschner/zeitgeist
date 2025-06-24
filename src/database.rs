use std::env;

use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use crate::error::AppError;

pub async fn connect_db() -> Result<DatabaseConnection, AppError> {
    let url = env::var("DATABASE_URL")?.to_owned();
    let mut opt = ConnectOptions::new(url);
    opt.max_connections(5);
    Ok(Database::connect(opt).await?)
}
