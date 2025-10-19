use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct ImapConfig {
    pub server: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PushoverConfig {
    pub user_key: String,
    pub api_token: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub poll_interval_seconds: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub imap: ImapConfig,
    pub pushover: PushoverConfig,
    pub app: AppConfig,
}
