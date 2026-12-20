use crate::client::Client;
use crate::error::Error;
use crate::types::{
    CreateDomainRequest, DeleteResponse, DnsRecordsResponse, DomainListParams, DomainRead,
    DomainsListResponse, InboundVerifyResult, ItemsList, UpdateDomainRequest,
};

pub struct Domains<'a> {
    client: &'a Client,
}

impl<'a> Domains<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists domains.
    pub async fn list(
        &self,
        params: Option<DomainListParams>,
    ) -> Result<DomainsListResponse, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["domains"], &query_params)
            .await
    }

    /// Gets a domain.
    pub async fn get(&self, id: &str) -> Result<DomainRead, Error> {
        self.client.get(&["domains", id]).await
    }

    /// Adds a sending or receiving domain.
    pub async fn create(&self, params: CreateDomainRequest) -> Result<DomainRead, Error> {
        self.client.post(&["domains"], &params).await
    }

    /// Updates a domain.
    pub async fn update(&self, id: &str, data: UpdateDomainRequest) -> Result<DomainRead, Error> {
        self.client.put(&["domains", id], &data).await
    }

    /// Deletes a domain.
    pub async fn delete(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client.delete(&["domains", id]).await
    }

    /// Verifies the sending DNS records of a domain.
    pub async fn verify(&self, id: &str) -> Result<DomainRead, Error> {
        self.client.post(&["domains", id, "verify"], &()).await
    }

    /// Verifies the inbound MX record and the ownership TXT record of a domain.
    pub async fn verify_inbound(&self, id: &str) -> Result<InboundVerifyResult, Error> {
        self.client
            .post(&["domains", id, "inbound", "verify"], &())
            .await
    }

    /// Gets the DNS records a domain needs.
    pub async fn dns_records(&self, id: &str) -> Result<DnsRecordsResponse, Error> {
        self.client.get(&["domains", id, "dns-records"]).await
    }

    /// Lists the regions available for sending.
    pub async fn regions(&self) -> Result<ItemsList<String>, Error> {
        self.client.get(&["domains", "regions"]).await
    }
}
