use crate::client::Client;
use crate::error::Error;
use crate::types::{OutboundQuota, UpdateOutboundQuotaRequest};

pub struct Outbound<'a> {
    client: &'a Client,
}

impl<'a> Outbound<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Gets the outbound quota.
    pub async fn get_quota(&self) -> Result<OutboundQuota, Error> {
        self.client.get(&["outbound-settings", "quota"]).await
    }

    /// Sets the outbound monthly limit.
    pub async fn update_quota(
        &self,
        opts: UpdateOutboundQuotaRequest,
    ) -> Result<OutboundQuota, Error> {
        self.client
            .put(&["outbound-settings", "quota"], &opts)
            .await
    }

    /// Resumes sending after a pause.
    pub async fn resume_quota(&self) -> Result<OutboundQuota, Error> {
        self.client
            .post(&["outbound-settings", "quota", "resume"], &())
            .await
    }

    /// Resets the usage counted against the custom limit.
    pub async fn reset_limit(&self) -> Result<OutboundQuota, Error> {
        self.client
            .post(&["outbound-settings", "quota", "reset-limit"], &())
            .await
    }

    /// Pauses transactional sending.
    pub async fn pause_quota(&self) -> Result<OutboundQuota, Error> {
        self.client
            .post(&["outbound-settings", "quota", "pause"], &())
            .await
    }
}
