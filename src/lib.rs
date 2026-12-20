pub mod client;
pub mod error;
#[cfg(feature = "markup")]
pub mod markup;
pub mod resources;
pub mod types;
pub mod webhook_verifier;

pub use chrono::{DateTime, Utc};
pub use client::{Client, SevkOptions};
pub use error::Error;
#[cfg(feature = "markup")]
pub use markup::{render, EmailHeadSettings, RenderError};
pub use types::*;
pub use webhook_verifier::{WebhookVerificationError, WebhookVerifier};

pub struct Sevk {
    client: Client,
}

impl Sevk {
    /// Creates a client for the sevk API.
    ///
    /// # Panics
    ///
    /// Panics when the TLS backend or the system resolver cannot be initialised.
    pub fn new(api_key: &str) -> Self {
        Self {
            client: Client::new(api_key, SevkOptions::default()),
        }
    }

    /// Creates a client for the sevk API with custom options.
    ///
    /// # Panics
    ///
    /// Panics when the base URL is not an absolute http or https URL or the TLS backend or the system resolver cannot be initialised.
    pub fn with_options(api_key: &str, options: SevkOptions) -> Self {
        Self {
            client: Client::new(api_key, options),
        }
    }

    pub fn contacts(&self) -> resources::Contacts<'_> {
        resources::Contacts::new(&self.client)
    }

    pub fn audiences(&self) -> resources::Audiences<'_> {
        resources::Audiences::new(&self.client)
    }

    pub fn templates(&self) -> resources::Templates<'_> {
        resources::Templates::new(&self.client)
    }

    pub fn broadcasts(&self) -> resources::Broadcasts<'_> {
        resources::Broadcasts::new(&self.client)
    }

    pub fn domains(&self) -> resources::Domains<'_> {
        resources::Domains::new(&self.client)
    }

    pub fn topics(&self) -> resources::Topics<'_> {
        resources::Topics::new(&self.client)
    }

    pub fn segments(&self) -> resources::Segments<'_> {
        resources::Segments::new(&self.client)
    }

    pub fn subscriptions(&self) -> resources::Subscriptions<'_> {
        resources::Subscriptions::new(&self.client)
    }

    pub fn emails(&self) -> resources::Emails<'_> {
        resources::Emails::new(&self.client)
    }

    pub fn webhooks(&self) -> resources::Webhooks<'_> {
        resources::Webhooks::new(&self.client)
    }

    pub fn activity(&self) -> resources::Activity<'_> {
        resources::Activity::new(&self.client)
    }

    pub fn inbound(&self) -> resources::Inbound<'_> {
        resources::Inbound::new(&self.client)
    }

    pub fn outbound(&self) -> resources::Outbound<'_> {
        resources::Outbound::new(&self.client)
    }

    pub fn usage(&self) -> resources::Usage<'_> {
        resources::Usage::new(&self.client)
    }

    pub fn events(&self) -> resources::Events<'_> {
        resources::Events::new(&self.client)
    }

    pub fn workflows(&self) -> resources::Workflows<'_> {
        resources::Workflows::new(&self.client)
    }
}
