use crate::client::Client;
use crate::error::Error;
use crate::types::{
    AddInboundBlocklistRequest, CreateInboundRouteRequest, DeleteResponse,
    InboundAttachmentDownload, InboundBlocklistEntry, InboundEmail, InboundListResponse,
    InboundQuota, InboundRoute, InboundSecurityConfig, InboundStats, InboundStatsRequest,
    ListInboundRequest, PaginatedList, PaginationParams, UpdateInboundQuotaRequest,
    UpdateInboundRouteRequest, UpdateInboundSecurityRequest,
};

pub struct Inbound<'a> {
    client: &'a Client,
}

impl<'a> Inbound<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists received emails.
    pub async fn list(
        &self,
        params: Option<ListInboundRequest>,
    ) -> Result<InboundListResponse, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["inbound"], &query_params)
            .await
    }

    /// Gets a received email.
    pub async fn get(&self, id: &str) -> Result<InboundEmail, Error> {
        self.client.get(&["inbound", id]).await
    }

    /// Deletes a received email.
    pub async fn delete(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client.delete(&["inbound", id]).await
    }

    /// Gets inbound totals.
    pub async fn stats(&self, params: Option<InboundStatsRequest>) -> Result<InboundStats, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["inbound", "stats"], &query_params)
            .await
    }

    /// Gets a download URL for an attachment.
    pub async fn download_attachment(
        &self,
        email_id: &str,
        attachment_id: &str,
    ) -> Result<InboundAttachmentDownload, Error> {
        self.client
            .get(&[
                "inbound",
                email_id,
                "attachments",
                attachment_id,
                "download",
            ])
            .await
    }

    /// Lists inbound routes.
    pub async fn list_routes(
        &self,
        params: Option<PaginationParams>,
    ) -> Result<PaginatedList<InboundRoute>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["inbound-settings", "routes"], &query_params)
            .await
    }

    /// Gets an inbound route.
    pub async fn get_route(&self, id: &str) -> Result<InboundRoute, Error> {
        self.client.get(&["inbound-settings", "routes", id]).await
    }

    /// Creates an inbound route.
    pub async fn create_route(
        &self,
        opts: CreateInboundRouteRequest,
    ) -> Result<InboundRoute, Error> {
        self.client
            .post(&["inbound-settings", "routes"], &opts)
            .await
    }

    /// Updates an inbound route.
    pub async fn update_route(
        &self,
        id: &str,
        opts: UpdateInboundRouteRequest,
    ) -> Result<InboundRoute, Error> {
        self.client
            .put(&["inbound-settings", "routes", id], &opts)
            .await
    }

    /// Deletes an inbound route.
    pub async fn delete_route(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client
            .delete(&["inbound-settings", "routes", id])
            .await
    }

    /// Lists blocked senders.
    pub async fn list_blocklist(
        &self,
        params: Option<PaginationParams>,
    ) -> Result<PaginatedList<InboundBlocklistEntry>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["inbound-settings", "blocklist"], &query_params)
            .await
    }

    /// Blocks a sender.
    pub async fn add_blocklist_entry(
        &self,
        opts: AddInboundBlocklistRequest,
    ) -> Result<InboundBlocklistEntry, Error> {
        self.client
            .post(&["inbound-settings", "blocklist"], &opts)
            .await
    }

    /// Unblocks a sender.
    pub async fn remove_blocklist_entry(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client
            .delete(&["inbound-settings", "blocklist", id])
            .await
    }

    /// Gets the inbound quota.
    pub async fn get_quota(&self) -> Result<InboundQuota, Error> {
        self.client.get(&["inbound-settings", "quota"]).await
    }

    /// Sets the inbound monthly limit.
    pub async fn update_quota(
        &self,
        opts: UpdateInboundQuotaRequest,
    ) -> Result<InboundQuota, Error> {
        self.client.put(&["inbound-settings", "quota"], &opts).await
    }

    /// Resumes inbound after a quota pause.
    pub async fn resume_quota(&self) -> Result<InboundQuota, Error> {
        self.client
            .post(&["inbound-settings", "quota", "resume"], &())
            .await
    }

    /// Gets the inbound security settings of a domain.
    pub async fn get_security_config(
        &self,
        domain_id: &str,
    ) -> Result<InboundSecurityConfig, Error> {
        self.client
            .get(&["inbound-settings", "security", domain_id])
            .await
    }

    /// Updates the inbound security settings of a domain.
    pub async fn update_security_config(
        &self,
        domain_id: &str,
        opts: UpdateInboundSecurityRequest,
    ) -> Result<InboundSecurityConfig, Error> {
        self.client
            .put(&["inbound-settings", "security", domain_id], &opts)
            .await
    }
}
