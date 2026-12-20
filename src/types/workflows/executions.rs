use super::super::{WorkflowExecutionStatus, WorkflowExecutionStepStatus};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowExecution {
    pub id: String,
    #[serde(rename = "workflowId")]
    pub workflow_id: String,
    #[serde(rename = "workflowVersionId", default)]
    pub workflow_version_id: Option<String>,
    #[serde(rename = "contactId")]
    pub contact_id: String,
    #[serde(rename = "contactEmail", default)]
    pub contact_email: Option<String>,
    #[serde(rename = "triggerEventId", default)]
    pub trigger_event_id: Option<String>,
    pub status: WorkflowExecutionStatus,
    #[serde(rename = "currentStepKey", default)]
    pub current_step_key: Option<String>,
    #[serde(
        rename = "resumeAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub resume_at: Option<DateTime<Utc>>,
    #[serde(rename = "waitEventName", default)]
    pub wait_event_name: Option<String>,
    #[serde(rename = "pendingEdge", default)]
    pub pending_edge: Option<String>,
    #[serde(rename = "entryKey")]
    pub entry_key: String,
    #[serde(rename = "isTest")]
    pub is_test: bool,
    pub context: serde_json::Map<String, serde_json::Value>,
    pub depth: i64,
    #[serde(rename = "blockedReason", default)]
    pub blocked_reason: Option<String>,
    #[serde(
        rename = "blockedAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub blocked_at: Option<DateTime<Utc>>,
    #[serde(rename = "exitReason", default)]
    pub exit_reason: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(
        rename = "startedAt",
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub started_at: DateTime<Utc>,
    #[serde(
        rename = "completedAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub completed_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "createdAt",
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub created_at: DateTime<Utc>,
    #[serde(
        rename = "updatedAt",
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowExecutionStep {
    pub id: String,
    #[serde(rename = "executionId")]
    pub execution_id: String,
    #[serde(rename = "stepKey")]
    pub step_key: String,
    #[serde(rename = "type")]
    pub step_type: String,
    pub status: WorkflowExecutionStepStatus,
    #[serde(rename = "skipReason", default)]
    pub skip_reason: Option<String>,
    #[serde(rename = "attemptCount")]
    pub attempt_count: i64,
    #[serde(
        rename = "startedAt",
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub started_at: DateTime<Utc>,
    #[serde(
        rename = "completedAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub completed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub output: serde_json::Value,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowExecutionDetail {
    #[serde(flatten)]
    pub execution: WorkflowExecution,
    pub steps: Vec<WorkflowExecutionStep>,
}
