mod cli;
mod config;
mod mail;
mod notification;

use anyhow::Context;
use clap::Parser;
use cli::Cli;
use figment::providers::{Env, Format, Toml};
use figment::Figment;
use log::{error, info};
use mail::processor::MailProcessor;

use crate::config::Config;
use crate::mail::poller::MailPoller;
use crate::notification::Pushover;
use anyhow::Result;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    // Parse CLI arguments
    let cli = Cli::parse();

    env_logger::builder()
        .filter_level(cli.log_level.into())
        .init();

    let config: Config = Figment::new()
        .merge(Toml::file(&cli.config))
        .merge(Env::prefixed("MAIL2PHONE_").split("__"))
        .extract()
        .context("Fail to parse config")?;

    info!("Configuration loaded: {:#?}", config);

    // Initialize notifier (Pushover)
    let notifier = Pushover::from_config(&config.pushover);

    // Create EnvelopeProcessor
    let processor = MailProcessor::new();

    // Create MailChecker (generic over Notifier and EnvelopeProcessor)
    let poller = MailPoller::new(&config, &notifier, &processor);

    // Start polling loop
    loop {
        if let Err(e) = poller.poll().await {
            error!("error: {:#}", e);
        }
        tokio::time::sleep(Duration::from_secs(config.app.poll_interval_seconds)).await;
    }
}
