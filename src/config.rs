use anyhow::Result;
use dotenv::dotenv;
use std::env;
use thiserror::Error;

#[derive(Debug)]
pub struct Config {
    pub port: u16,
    pub host: String,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Invalid port number")]
    InvalidPort,
    #[error("Environment variable error: {0}")]
    EnvVarError(#[from] std::env::VarError),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        dotenv().ok(); // Load environment variables from .env if exists

        let port = env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse()
            .map_err(|_| ConfigError::InvalidPort)?;

        let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());

        Ok(Config { port, host })
    }
}
