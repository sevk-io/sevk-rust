use crate::client::Client;
use crate::error::Error;
use crate::types::{
    AddContactsRequest, AddContactsResponse, AudienceScopedListParams, Contact, CreateTopicRequest,
    DeleteResponse, ListTopicContactsParams, PaginatedList, Topic, TopicMutationResponse,
    TopicRemoveContactResponse, UpdateTopicRequest,
};

pub struct Topics<'a> {
    client: &'a Client,
}

impl<'a> Topics<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists topics.
    pub async fn list(
        &self,
        params: Option<AudienceScopedListParams>,
    ) -> Result<PaginatedList<Topic>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["topics"], &query_params)
            .await
    }

    /// Creates a topic.
    pub async fn create(&self, data: CreateTopicRequest) -> Result<TopicMutationResponse, Error> {
        self.client.post(&["topics"], &data).await
    }

    /// Gets a topic.
    pub async fn get(&self, id: &str) -> Result<Topic, Error> {
        self.client.get(&["topics", id]).await
    }

    /// Updates a topic.
    pub async fn update(
        &self,
        id: &str,
        data: UpdateTopicRequest,
    ) -> Result<TopicMutationResponse, Error> {
        self.client.put(&["topics", id], &data).await
    }

    /// Deletes a topic.
    pub async fn delete(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client.delete(&["topics", id]).await
    }

    /// Adds contacts to a topic.
    pub async fn add_contacts(
        &self,
        id: &str,
        data: AddContactsRequest,
    ) -> Result<AddContactsResponse, Error> {
        self.client.post(&["topics", id, "contacts"], &data).await
    }

    /// Removes a contact from a topic.
    pub async fn remove_contact(
        &self,
        id: &str,
        contact_id: &str,
    ) -> Result<TopicRemoveContactResponse, Error> {
        self.client
            .delete(&["topics", id, "contacts", contact_id])
            .await
    }

    /// Lists the contacts in a topic.
    pub async fn list_contacts(
        &self,
        id: &str,
        params: Option<ListTopicContactsParams>,
    ) -> Result<PaginatedList<Contact>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["topics", id, "contacts"], &query_params)
            .await
    }
}
