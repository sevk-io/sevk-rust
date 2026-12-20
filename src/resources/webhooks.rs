use crate::client::Client;
use crate::error::Error;
use crate::types::{
    CreateWebhookRequest, CreatedWebhook, DeleteResponse, PaginatedList, PaginationParams,
    RotateWebhookResponse, UpdateWebhookRequest, Webhook, WebhookEventsResponse,
    WebhookTestResponse,
};

pub struct Webhooks<'a> {
    client: &'a Client,
}

impl<'a> Webhooks<'a> {
    /// Rotates the signing secret of a webhook.
    pub async fn rotate(&self, id: &str) -> Result<RotateWebhookResponse, Error> {
        self.client.post(&["webhooks", id, "rotate"], &()).await
    }

    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists webhooks.
    pub async fn list(
        &self,
        params: Option<PaginationParams>,
    ) -> Result<PaginatedList<Webhook>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["webhooks"], &query_params)
            .await
    }

    /// Gets a webhook.
    pub async fn get(&self, id: &str) -> Result<Webhook, Error> {
        self.client.get(&["webhooks", id]).await
    }

    /// Creates a webhook.
    pub async fn create(&self, data: CreateWebhookRequest) -> Result<CreatedWebhook, Error> {
        self.client.post(&["webhooks"], &data).await
    }

    /// Updates a webhook.
    pub async fn update(&self, id: &str, data: UpdateWebhookRequest) -> Result<Webhook, Error> {
        self.client.put(&["webhooks", id], &data).await
    }

    /// Deletes a webhook.
    pub async fn delete(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client.delete(&["webhooks", id]).await
    }

    /// Sends a test delivery to a webhook.
    pub async fn test(&self, id: &str) -> Result<WebhookTestResponse, Error> {
        self.client.post(&["webhooks", id, "test"], &()).await
    }

    /// Lists the event types a webhook can subscribe to.
    pub async fn events(&self) -> Result<WebhookEventsResponse, Error> {
        self.client.get(&["webhooks", "events"]).await
    }
}
