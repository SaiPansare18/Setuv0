use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

// Create a connection pool with sane limits and a timeout.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(database_url)
        .await
}
