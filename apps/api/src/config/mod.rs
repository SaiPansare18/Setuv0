use std::env;

// Typed configuration read once at startup.
// The app refuses to start if a required value is missing.
#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub api_port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        // Result is Rust's way of returning either a value or an error.
        let database_url =
            env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is required".to_string())?;
        let api_port = env::var("API_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .map_err(|_| "API_PORT must be a number".to_string())?;
        Ok(Self { database_url, api_port })
    }
}
