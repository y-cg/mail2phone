use redact::Secret;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct ImapConfig {
    pub server: String,
    pub port: u16,
    pub username: Secret<String>,
    pub password: Secret<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct PushoverConfig {
    pub user_key: Secret<String>,
    pub api_token: Secret<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub poll_interval_seconds: u64,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub imap: ImapConfig,
    pub pushover: PushoverConfig,
    pub app: AppConfig,
}
