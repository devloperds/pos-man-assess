use sqlx::{postgres::PgPoolOptions, PgPool};
use anyhow::Result;

pub async fn init_pool(database_url: &str) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(2)
        .connect(database_url)
        .await?;

    Ok(pool)
}
