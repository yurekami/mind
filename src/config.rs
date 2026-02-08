use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub openai_api_key: Option<String>,
    pub data_dir: String,
    pub version: &'static str,
}

impl Config {
    pub fn load() -> Self {
        // Load .env file if present
        let _ = dotenvy::dotenv();

        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());

        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(3000);

        let openai_api_key = env::var("OPENAI_API_KEY").ok();

        let data_dir = env::var("DATA_DIR").unwrap_or_else(|_| "./data".to_string());

        let version = env!("CARGO_PKG_VERSION");

        Self {
            host,
            port,
            openai_api_key,
            data_dir,
            version,
        }
    }
}
