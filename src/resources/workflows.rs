use crate::client::Client;
use crate::error::Error;
use crate::resources::WorkflowExecutions;
use crate::types::{
    CreateWorkflowRequest, DeleteResponse, DuplicateWorkflowRequest, ListWorkflowsParams,
    PaginatedList, ResumeWorkflowRequest, UpdateWorkflowRequest, Workflow, WorkflowDetail,
    WorkflowStats, WorkflowSummary,
};

pub struct Workflows<'a> {
    client: &'a Client,
}

impl<'a> Workflows<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub fn executions(&self) -> WorkflowExecutions<'a> {
        WorkflowExecutions::new(self.client)
    }

    /// Lists workflows.
    pub async fn list(
        &self,
        params: Option<ListWorkflowsParams>,
    ) -> Result<PaginatedList<WorkflowSummary>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["workflows"], &query_params)
            .await
    }

    /// Gets a workflow.
    pub async fn get(&self, id: &str) -> Result<WorkflowDetail, Error> {
        self.client.get(&["workflows", id]).await
    }

    /// Creates a draft workflow.
    pub async fn create(&self, data: CreateWorkflowRequest) -> Result<Workflow, Error> {
        self.client.post(&["workflows"], &data).await
    }

    /// Updates the draft of a workflow.
    pub async fn update(&self, id: &str, data: UpdateWorkflowRequest) -> Result<Workflow, Error> {
        self.client.put(&["workflows", id], &data).await
    }

    /// Deletes a workflow.
    pub async fn delete(&self, id: &str) -> Result<DeleteResponse, Error> {
        self.client.delete(&["workflows", id]).await
    }

    /// Duplicates a workflow into a new draft.
    pub async fn duplicate(
        &self,
        id: &str,
        data: Option<DuplicateWorkflowRequest>,
    ) -> Result<Workflow, Error> {
        self.client
            .post(&["workflows", id, "duplicate"], &data)
            .await
    }

    /// Publishes the draft of a workflow.
    pub async fn publish(&self, id: &str) -> Result<Workflow, Error> {
        self.client.post(&["workflows", id, "publish"], &()).await
    }

    /// Pauses a workflow.
    pub async fn pause(&self, id: &str) -> Result<Workflow, Error> {
        self.client.post(&["workflows", id, "pause"], &()).await
    }

    /// Resumes a paused workflow.
    pub async fn resume(&self, id: &str, data: ResumeWorkflowRequest) -> Result<Workflow, Error> {
        self.client.post(&["workflows", id, "resume"], &data).await
    }

    /// Archives a workflow.
    pub async fn archive(&self, id: &str) -> Result<Workflow, Error> {
        self.client.post(&["workflows", id, "archive"], &()).await
    }

    /// Gets the counters of a workflow.
    pub async fn stats(&self, id: &str) -> Result<WorkflowStats, Error> {
        self.client.get(&["workflows", id, "stats"]).await
    }
}
