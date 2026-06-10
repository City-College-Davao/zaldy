use anyhow::{Context, Result};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::env;

pub async fn init_db_pool() -> Result<PgPool> {
    let database_url = env::var("DATABASE_URL")
        .context("DATABASE_URL is not set. Please configure it in backend/.env or in your environment.")?;

    if database_url.contains("[YOUR-PASSWORD]") {
        anyhow::bail!(
            "DATABASE_URL contains a placeholder password. Update backend/.env with a valid password or set a proper DATABASE_URL environment variable."
        );
    }

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .context("Failed to connect to the database. Verify that DATABASE_URL is correct and the database accepts your credentials.")?;

    create_contacts_table(&pool).await?;
    Ok(pool)
}

async fn create_contacts_table(pool: &PgPool) -> Result<()> {
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS contacts (
            id BIGSERIAL PRIMARY KEY,
            name TEXT NOT NULL,
            email TEXT NOT NULL,
            message TEXT NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )"#,
    )
    .execute(pool)
    .await
    .context("Failed to create contacts table in the database.")?;

    Ok(())
}
