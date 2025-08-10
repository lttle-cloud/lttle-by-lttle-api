use std::sync::Arc;

use anyhow::Result;
use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

pub struct DatabseConfig {
    pub database_url: String,
}

pub type Db = Pool<Postgres>;

pub async fn init_db(config: &DatabseConfig) -> Result<Arc<Db>> {
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .connect(&config.database_url)
        .await?;

    sqlx::migrate!().run(&pool).await?;

    Ok(pool.into())
}
