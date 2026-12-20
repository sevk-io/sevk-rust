use crate::client::Client;
use crate::error::Error;
use crate::types::{
    ListWorkflowExecutionsParams, PaginatedList, WorkflowExecution, WorkflowExecutionDetail,
};

pub struct WorkflowExecutions<'a> {
    client: &'a Client,
}

impl<'a> WorkflowExecutions<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists the executions of a workflow.
    pub async fn list(
        &self,
        workflow_id: &str,
        params: Option<ListWorkflowExecutionsParams>,
    ) -> Result<PaginatedList<WorkflowExecution>, Error> {
        let params = params.unwrap_or_default();
        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["workflows", workflow_id, "executions"], &query_params)
            .await
    }

    /// Gets an execution.
    pub async fn get(
        &self,
        workflow_id: &str,
        execution_id: &str,
    ) -> Result<WorkflowExecutionDetail, Error> {
        self.client
            .get(&["workflows", workflow_id, "executions", execution_id])
            .await
    }

    /// Cancels an execution.
    pub async fn cancel(
        &self,
        workflow_id: &str,
        execution_id: &str,
    ) -> Result<WorkflowExecution, Error> {
        self.client
            .post(
                &[
                    "workflows",
                    workflow_id,
                    "executions",
                    execution_id,
                    "cancel",
                ],
                &(),
            )
            .await
    }

    /// Retries a failed execution.
    pub async fn retry(
        &self,
        workflow_id: &str,
        execution_id: &str,
    ) -> Result<WorkflowExecution, Error> {
        self.client
            .post(
                &[
                    "workflows",
                    workflow_id,
                    "executions",
                    execution_id,
                    "retry",
                ],
                &(),
            )
            .await
    }
}
