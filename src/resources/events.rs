use crate::client::Client;
use crate::error::Error;
use crate::resources::{EventNames, SendOptions};
use crate::types::{
    ContactEvent, ListEventsParams, PaginatedList, SendBatchResponse, SendEventBatchRequest,
    SendEventRequest, SendEventResponse, SimulateEventResponse,
};

pub struct Events<'a> {
    client: &'a Client,
}

impl<'a> Events<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub fn names(&self) -> EventNames<'a> {
        EventNames::new(self.client)
    }

    /// Records an event.
    pub async fn send(&self, data: SendEventRequest) -> Result<SendEventResponse, Error> {
        self.client.post(&["events"], &data).await
    }

    /// Records an event with an optional idempotency key.
    pub async fn send_with_options(
        &self,
        data: SendEventRequest,
        options: &SendOptions,
    ) -> Result<SendEventResponse, Error> {
        self.client
            .post_with_options(&["events"], &data, options)
            .await
    }

    /// Shows what workflows would do with an event without recording it.
    pub async fn simulate(&self, data: SendEventRequest) -> Result<SimulateEventResponse, Error> {
        self.client.post(&["events", "simulate"], &data).await
    }

    /// Records up to 500 events in one request.
    pub async fn send_batch(
        &self,
        data: SendEventBatchRequest,
    ) -> Result<SendBatchResponse, Error> {
        self.client.post(&["events", "batch"], &data).await
    }

    /// Records up to 500 events in one request with an optional idempotency key.
    pub async fn send_batch_with_options(
        &self,
        data: SendEventBatchRequest,
        options: &SendOptions,
    ) -> Result<SendBatchResponse, Error> {
        self.client
            .post_with_options(&["events", "batch"], &data, options)
            .await
    }

    /// Lists events.
    pub async fn list(
        &self,
        params: Option<ListEventsParams>,
    ) -> Result<PaginatedList<ContactEvent>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["events"], &query_params)
            .await
    }

    /// Gets an event.
    pub async fn get(&self, id: &str) -> Result<ContactEvent, Error> {
        self.client.get(&["events", id]).await
    }
}
