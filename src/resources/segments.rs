use crate::client::Client;
use crate::error::Error;
use crate::types::{
    AudienceScopedListParams, CreateSegmentRequest, DeleteResponse, PaginatedList,
    PreviewSegmentRequest, PreviewSegmentResponse, Segment, SegmentCalculateResponse,
    UpdateSegmentRequest,
};

pub struct Segments<'a> {
    client: &'a Client,
}

impl<'a> Segments<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists segments.
    pub async fn list(
        &self,
        params: Option<AudienceScopedListParams>,
    ) -> Result<PaginatedList<Segment>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["segments"], &query_params)
            .await
    }

    /// Creates a segment.
    pub async fn create(&self, data: CreateSegmentRequest) -> Result<Segment, Error> {
        self.client.post(&["segments"], &data).await
    }

    /// Previews the contacts a set of rules matches without saving a segment.
    pub async fn preview(
        &self,
        data: PreviewSegmentRequest,
    ) -> Result<PreviewSegmentResponse, Error> {
        self.client.post(&["segments", "preview"], &data).await
    }

    /// Gets a segment.
    pub async fn get(&self, id: &str) -> Result<Segment, Error> {
        self.client.get(&["segments", id]).await
    }

    /// Updates a segment.
    pub async fn update(&self, id: &str, data: UpdateSegmentRequest) -> Result<Segment, Error> {
        self.client.put(&["segments", id], &data).await
    }

    /// Deletes a segment.
    pub async fn delete(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client.delete(&["segments", id]).await
    }

    /// Recounts the contacts in a segment.
    pub async fn calculate(&self, id: &str) -> Result<SegmentCalculateResponse, Error> {
        self.client.post(&["segments", id, "calculate"], &()).await
    }
}
