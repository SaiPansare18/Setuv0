mod config;
mod database;
mod middleware;
mod modules;
mod routes;

// Integration tests. Compiled only when running `cargo test`.
#[cfg(test)]
mod api_tests;

use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    // Load apps/api/.env if present (development only).
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let config = config::Config::from_env().expect("invalid configuration");

    let pool = database::connect(&config.database_url)
        .await
        .expect("could not connect to the database");

    // Apply pending migrations from apps/api/migrations at startup.
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("migrations failed");

    let app = routes::router().with_state(pool);

    let addr = format!("0.0.0.0:{}", config.api_port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("could not bind port");
    tracing::info!("setuva-api listening on {}", addr);

    axum::serve(listener, app).await.expect("server error");
}
