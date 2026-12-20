use crate::client::Client;
use crate::error::Error;
use crate::types::{
    ActivityItem, Contact, ContactBatchResponse, ContactEvent, CreateContactBatchRequest,
    CreateContactRequest, DeleteResponse, ListContactActivityParams, ListContactEventsParams,
    ListContactsParams, PaginatedList, UpdateContactBatchRequest, UpdateContactRequest,
};

pub struct Contacts<'a> {
    client: &'a Client,
}

impl<'a> Contacts<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists contacts.
    pub async fn list(
        &self,
        params: Option<ListContactsParams>,
    ) -> Result<PaginatedList<Contact>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["contacts"], &query_params)
            .await
    }

    /// Gets a contact.
    pub async fn get(&self, id: &str) -> Result<Contact, Error> {
        self.client.get(&["contacts", id]).await
    }

    /// Creates a contact.
    pub async fn create(&self, data: impl Into<CreateContactRequest>) -> Result<Contact, Error> {
        self.client.post(&["contacts"], &data.into()).await
    }

    /// Updates a contact.
    pub async fn update(&self, id: &str, data: UpdateContactRequest) -> Result<Contact, Error> {
        self.client.put(&["contacts", id], &data).await
    }

    /// Deletes a contact.
    pub async fn delete(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client.delete(&["contacts", id]).await
    }

    /// Creates many contacts in one request.
    pub async fn create_batch(
        &self,
        params: CreateContactBatchRequest,
    ) -> Result<ContactBatchResponse, Error> {
        self.client.post(&["contacts", "batch"], &params).await
    }

    /// Updates many contacts in one request, matched by email.
    pub async fn update_batch(
        &self,
        params: UpdateContactBatchRequest,
    ) -> Result<ContactBatchResponse, Error> {
        self.client.put(&["contacts", "batch"], &params).await
    }

    /// Lists the activity of a contact.
    pub async fn activity(
        &self,
        id: &str,
        params: Option<ListContactActivityParams>,
    ) -> Result<PaginatedList<ActivityItem>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["contacts", id, "activity"], &query_params)
            .await
    }

    /// Lists the events of a contact.
    pub async fn events(
        &self,
        id: &str,
        params: Option<ListContactEventsParams>,
    ) -> Result<PaginatedList<ContactEvent>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["contacts", id, "events"], &query_params)
            .await
    }
}
