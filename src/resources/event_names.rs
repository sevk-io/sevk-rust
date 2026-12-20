use crate::client::Client;
use crate::error::Error;
use crate::types::{
    CreateEventDefinitionRequest, DeleteEventDefinitionResponse, EventDefinition,
    EventDefinitionListResponse, PaginationParams, UpdateEventDefinitionRequest,
};

pub struct EventNames<'a> {
    client: &'a Client,
}

impl<'a> EventNames<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists event definitions.
    pub async fn list(
        &self,
        params: Option<PaginationParams>,
    ) -> Result<EventDefinitionListResponse, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["events", "names"], &query_params)
            .await
    }

    /// Gets an event definition.
    pub async fn get(&self, name: &str) -> Result<EventDefinition, Error> {
        self.client.get(&["events", "names", name]).await
    }

    /// Creates an event definition.
    pub async fn create(
        &self,
        data: CreateEventDefinitionRequest,
    ) -> Result<EventDefinition, Error> {
        self.client.post(&["events", "names"], &data).await
    }

    /// Replaces the schema of an event definition.
    pub async fn update(
        &self,
        name: &str,
        data: UpdateEventDefinitionRequest,
    ) -> Result<EventDefinition, Error> {
        self.client.put(&["events", "names", name], &data).await
    }

    /// Deletes an event definition.
    pub async fn delete(&self, name: &str) -> Result<DeleteEventDefinitionResponse, Error> {
        self.client.delete(&["events", "names", name]).await
    }
}
