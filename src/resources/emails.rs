use crate::client::Client;
use crate::error::Error;
#[cfg(feature = "markup")]
use crate::markup;
use crate::types::{
    Email, SendBatchResponse, SendEmailBatchItem, SendEmailBatchRequest, SendEmailRequest,
    SendEmailResponse, UpdateScheduledEmailRequest,
};

pub struct Emails<'a> {
    client: &'a Client,
}

#[cfg(feature = "markup")]
fn apply_markup(req: &mut SendEmailRequest) -> Result<(), markup::RenderError> {
    if let Some(src) = req.markup.take() {
        if !src.is_empty() {
            req.html = Some(markup::render(&src)?);
        }
    }
    Ok(())
}

#[cfg(not(feature = "markup"))]
fn apply_markup(_req: &mut SendEmailRequest) -> Result<(), Error> {
    Ok(())
}

#[cfg(feature = "markup")]
fn apply_batch_markup(req: &mut SendEmailBatchItem) -> Result<(), markup::RenderError> {
    if let Some(src) = req.markup.take() {
        if !src.is_empty() {
            req.html = Some(markup::render(&src)?);
        }
    }
    Ok(())
}

#[cfg(not(feature = "markup"))]
fn apply_batch_markup(_req: &mut SendEmailBatchItem) -> Result<(), Error> {
    Ok(())
}

#[derive(Debug, Default, Clone)]
pub struct SendOptions {
    pub idempotency_key: Option<String>,
}

impl<'a> Emails<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Sends an email.
    pub async fn send(&self, mut data: SendEmailRequest) -> Result<SendEmailResponse, Error> {
        apply_markup(&mut data)?;

        self.client.post(&["emails"], &data).await
    }

    /// Sends an email with an optional idempotency key.
    pub async fn send_with_options(
        &self,
        mut data: SendEmailRequest,
        options: &SendOptions,
    ) -> Result<SendEmailResponse, Error> {
        apply_markup(&mut data)?;
        self.client
            .post_with_options(&["emails"], &data, options)
            .await
    }

    /// Sends up to 100 emails in one request.
    pub async fn send_batch(
        &self,
        mut data: SendEmailBatchRequest,
    ) -> Result<SendBatchResponse, Error> {
        for email in &mut data.emails {
            apply_batch_markup(email)?;
        }
        self.client.post(&["emails", "batch"], &data).await
    }

    /// Sends up to 100 emails in one request with an optional idempotency key.
    pub async fn send_batch_with_options(
        &self,
        mut data: SendEmailBatchRequest,
        options: &SendOptions,
    ) -> Result<SendBatchResponse, Error> {
        for email in &mut data.emails {
            apply_batch_markup(email)?;
        }
        self.client
            .post_with_options(&["emails", "batch"], &data, options)
            .await
    }

    /// Gets an email.
    pub async fn get(&self, id: &str) -> Result<Email, Error> {
        self.client.get(&["emails", id]).await
    }

    /// Reschedules a scheduled email.
    pub async fn update(
        &self,
        id: &str,
        data: UpdateScheduledEmailRequest,
    ) -> Result<Email, Error> {
        self.client.put(&["emails", id], &data).await
    }

    /// Cancels a scheduled email.
    pub async fn cancel(&self, id: &str) -> Result<Email, Error> {
        self.client.post(&["emails", id, "cancel"], &()).await
    }
}
