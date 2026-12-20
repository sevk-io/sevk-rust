use crate::client::Client;
use crate::error::Error;
use crate::types::{
    CreateTemplateRequest, DeleteResponse, DuplicateTemplateRequest, ListParams, PaginatedList,
    Template, UpdateTemplateRequest,
};

pub struct Templates<'a> {
    client: &'a Client,
}

impl<'a> Templates<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists templates.
    pub async fn list(&self, params: Option<ListParams>) -> Result<PaginatedList<Template>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["templates"], &query_params)
            .await
    }

    /// Gets a template.
    pub async fn get(&self, id: &str) -> Result<Template, Error> {
        self.client.get(&["templates", id]).await
    }

    /// Creates a template.
    pub async fn create(&self, data: CreateTemplateRequest) -> Result<Template, Error> {
        self.client.post(&["templates"], &data).await
    }

    /// Updates a template.
    pub async fn update(&self, id: &str, data: UpdateTemplateRequest) -> Result<Template, Error> {
        self.client.put(&["templates", id], &data).await
    }

    /// Deletes a template.
    pub async fn delete(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client.delete(&["templates", id]).await
    }

    /// Duplicates a template.
    pub async fn duplicate(
        &self,
        id: &str,
        data: Option<DuplicateTemplateRequest>,
    ) -> Result<Template, Error> {
        self.client
            .post(&["templates", id, "duplicate"], &data)
            .await
    }
}
