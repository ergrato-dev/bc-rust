//! PostgreSQL Database Configuration

use sqlx::{postgres::PgPoolOptions, PgPool};

/// PostgreSQL connection pool
pub type DbPool = PgPool;

/// Connect to the database in `DATABASE_URL` and apply pending migrations
pub async fn create_pool() -> Result<DbPool, Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")
        .map_err(|_| "DATABASE_URL is not set (see README.md)")?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    sqlx::migrate!().run(&pool).await?;

    Ok(pool)
}
