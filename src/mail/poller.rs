use super::processor::Preprocessor;
use crate::config::Config;
use crate::notification::Notifier;
use anyhow::{Context, Result};
use imap::ImapConnection;
use mail_parser::MessageParser;

type Session = imap::Session<Box<dyn ImapConnection>>;

/// Responsible for polling the IMAP server and processing new emails.
pub struct MailPoller<'a, N: Notifier, P: Preprocessor> {
    config: &'a Config,
    notifier: &'a N,
    processor: &'a P,
}

impl<'a, N: Notifier, P: Preprocessor> MailPoller<'a, N, P> {
    pub fn new(config: &'a Config, notifier: &'a N, processor: &'a P) -> Self {
        Self {
            config,
            notifier,
            processor,
        }
    }

    fn session(&self) -> Result<Session> {
        let client = imap::ClientBuilder::new(&self.config.imap.server, self.config.imap.port)
            .connect()
            .context("Failed to connect to IMAP server")?;

        client
            .login(
                &self.config.imap.username.expose_secret(),
                &self.config.imap.password.expose_secret(),
            )
            .map_err(|(e, _)| anyhow::anyhow!("IMAP login failed: {}", e))
    }

    /// Polls the IMAP server and processes new unseen emails.
    pub async fn poll(&self) -> Result<()> {
        let mut session = self.session()?;

        let messages = self
            .unseen_emails(&mut session)
            .context("Failed to fetch unseen emails")?;

        for item in &messages {
            self.notifier
                .send_notification(item)
                .await
                .context("Failed to send notification")?;
        }

        // Ignoring logout errors is fine
        session.logout().ok();
        Ok(())
    }

    fn unseen_emails(&self, session: &mut Session) -> Result<Vec<P::Output>> {
        // Select the inbox
        session.select("INBOX").context("Failed to select INBOX")?;

        // Find all unseen emails and mark them as seen by using the SEARCH command
        // with the UNSEEN criteria, then fetching with the RFC822 format
        let unseen_sequence = session
            .search("UNSEEN")
            .context("Failed to search for unseen emails")?;

        // Convert sequence set to string format for fetch command
        let sequence_set = unseen_sequence
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(",");

        // Fetch messages and mark them as seen
        // (removing the \Seen flag happens automatically when fetching with RFC822)
        let messages = session
            .fetch(&sequence_set, "(RFC822)")
            .context("Failed to fetch unseen emails")?;

        let notifications = messages
            .iter()
            .map(|fetch| {
                let body = fetch
                    .body()
                    .ok_or_else(|| anyhow::anyhow!("No body found in mail"))?;

                let msg = MessageParser::default()
                    .parse(body)
                    .context("Fail to parse mail")?;

                self.processor
                    .preprocess(&msg)
                    .context("Failed to process email")
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(notifications)
    }
}
