use crate::client::Client;
use crate::error::Error;
use crate::types::{
    AddContactsRequest, AddContactsResponse, Audience, AudienceMutationResponse,
    AudienceRemoveContactResponse, Contact, CreateAudienceRequest, DeleteResponse,
    ListAudienceContactsParams, ListParams, PaginatedList, UpdateAudienceRequest,
};

pub struct Audiences<'a> {
    client: &'a Client,
}

impl<'a> Audiences<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists audiences.
    pub async fn list(&self, params: Option<ListParams>) -> Result<PaginatedList<Audience>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["audiences"], &query_params)
            .await
    }

    /// Gets an audience.
    pub async fn get(&self, id: &str) -> Result<Audience, Error> {
        self.client.get(&["audiences", id]).await
    }

    /// Creates an audience.
    pub async fn create(
        &self,
        data: CreateAudienceRequest,
    ) -> Result<AudienceMutationResponse, Error> {
        self.client.post(&["audiences"], &data).await
    }

    /// Updates an audience.
    pub async fn update(
        &self,
        id: &str,
        data: UpdateAudienceRequest,
    ) -> Result<AudienceMutationResponse, Error> {
        self.client.put(&["audiences", id], &data).await
    }

    /// Deletes an audience and keeps its contacts.
    pub async fn delete(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client.delete(&["audiences", id]).await
    }

    /// Adds contacts to an audience.
    pub async fn add_contacts(
        &self,
        id: &str,
        data: AddContactsRequest,
    ) -> Result<AddContactsResponse, Error> {
        self.client
            .post(&["audiences", id, "contacts"], &data)
            .await
    }

    /// Removes a contact from an audience.
    pub async fn remove_contact(
        &self,
        audience_id: &str,
        contact_id: &str,
    ) -> Result<AudienceRemoveContactResponse, Error> {
        self.client
            .delete(&["audiences", audience_id, "contacts", contact_id])
            .await
    }

    /// Lists the contacts in an audience.
    pub async fn list_contacts(
        &self,
        audience_id: &str,
        params: Option<ListAudienceContactsParams>,
    ) -> Result<PaginatedList<Contact>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["audiences", audience_id, "contacts"], &query_params)
            .await
    }
}
