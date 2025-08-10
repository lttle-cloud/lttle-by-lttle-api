pub mod api;
pub mod db;
pub mod device;
pub mod model;
pub mod print_proto;
pub mod repository;

use std::env;

use anyhow::Result;

use crate::{
    api::{ApiServerConfig, start_api_server},
    db::DatabseConfig,
    repository::Repository,
};

#[tokio::main]
async fn main() -> Result<()> {
    #[cfg(debug_assertions)]
    {
        dotenvy::dotenv().ok();
    }

    let api_config = ApiServerConfig {
        address: "0.0.0.0:4477".to_string(),
        api_key: env::var("API_KEY").expect("API_KEY env must be set"),
    };

    let db_config = DatabseConfig {
        database_url: env::var("DATABASE_URL").expect("DATABASE_URL env must be set"),
    };

    let db = db::init_db(&db_config)
        .await
        .expect("Failed to initialize database");
    let repository = Repository::new(db);

    start_api_server(&api_config, repository.clone()).await?;

    Ok(())
}
