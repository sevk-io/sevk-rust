use super::SendOptions;
use crate::client::Client;
use crate::error::Error;
use crate::types::{
    ActiveBroadcast, Broadcast, BroadcastAnalytics, BroadcastCostEstimate, BroadcastEmail,
    BroadcastRecipientEstimate, BroadcastRecipientEstimateRequest, BroadcastStatus,
    BroadcastSummary, BroadcastWithVariants, CreateBroadcastRequest, DeleteResponse,
    ListBroadcastsParams, PaginatedList, PaginationParams, SendTestRequest, SendTestResponse,
    UpdateBroadcastRequest,
};

pub struct Broadcasts<'a> {
    client: &'a Client,
}

impl<'a> Broadcasts<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists broadcasts.
    pub async fn list(
        &self,
        params: Option<ListBroadcastsParams>,
    ) -> Result<PaginatedList<BroadcastSummary>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["broadcasts"], &query_params)
            .await
    }

    /// Gets a broadcast.
    pub async fn get(&self, id: &str) -> Result<Broadcast, Error> {
        self.client.get(&["broadcasts", id]).await
    }

    /// Creates a draft broadcast.
    pub async fn create(
        &self,
        data: CreateBroadcastRequest,
    ) -> Result<BroadcastWithVariants, Error> {
        self.client.post(&["broadcasts"], &data).await
    }

    /// Updates a draft broadcast.
    pub async fn update(
        &self,
        id: &str,
        data: UpdateBroadcastRequest,
    ) -> Result<BroadcastWithVariants, Error> {
        self.client.put(&["broadcasts", id], &data).await
    }

    /// Deletes a broadcast.
    pub async fn delete(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client.delete(&["broadcasts", id]).await
    }

    /// Sends a broadcast now or at its scheduled time.
    pub async fn send(&self, id: &str) -> Result<BroadcastSummary, Error> {
        self.client.post(&["broadcasts", id, "send"], &()).await
    }

    /// Cancels a scheduled, starting or sending broadcast.
    pub async fn cancel(&self, id: &str) -> Result<BroadcastSummary, Error> {
        self.client.post(&["broadcasts", id, "cancel"], &()).await
    }

    /// Sends a test copy of a broadcast.
    pub async fn test(&self, id: &str, data: SendTestRequest) -> Result<SendTestResponse, Error> {
        self.test_with_options(id, data, &SendOptions::default())
            .await
    }

    /// Sends a test copy of a broadcast with an optional idempotency key.
    pub async fn test_with_options(
        &self,
        id: &str,
        data: SendTestRequest,
        options: &SendOptions,
    ) -> Result<SendTestResponse, Error> {
        self.client
            .post_with_options(&["broadcasts", id, "test"], &data, options)
            .await
    }

    /// Gets the analytics of a broadcast.
    pub async fn analytics(&self, id: &str) -> Result<BroadcastAnalytics, Error> {
        self.client.get(&["broadcasts", id, "analytics"]).await
    }

    /// Gets the sending progress of a broadcast.
    pub async fn status(&self, id: &str) -> Result<BroadcastStatus, Error> {
        self.client.get(&["broadcasts", id, "status"]).await
    }

    /// Lists the emails a broadcast produced.
    pub async fn emails(
        &self,
        id: &str,
        params: Option<PaginationParams>,
    ) -> Result<PaginatedList<BroadcastEmail>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["broadcasts", id, "emails"], &query_params)
            .await
    }

    /// Estimates the cost of sending a broadcast.
    pub async fn estimate_cost(&self, id: &str) -> Result<BroadcastCostEstimate, Error> {
        self.client.get(&["broadcasts", id, "estimate-cost"]).await
    }

    /// Counts the recipients a broadcast target resolves to.
    pub async fn estimate_recipients(
        &self,
        data: BroadcastRecipientEstimateRequest,
    ) -> Result<BroadcastRecipientEstimate, Error> {
        self.client
            .post(&["broadcasts", "estimate-recipients"], &data)
            .await
    }

    /// Lists the broadcasts that are starting, sending or cancelling.
    pub async fn active(
        &self,
        params: Option<PaginationParams>,
    ) -> Result<PaginatedList<ActiveBroadcast>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["broadcasts", "active"], &query_params)
            .await
    }
}
