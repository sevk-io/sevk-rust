use super::super::{EmailType, WorkflowStatus};
use super::{
    WorkflowEdge, WorkflowEntry, WorkflowExitRule, WorkflowLayoutPosition, WorkflowSendWindow,
    WorkflowStep, WorkflowTimezone, WorkflowTrigger,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    pub id: String,
    #[serde(rename = "projectId")]
    pub project_id: String,
    pub name: String,
    pub status: WorkflowStatus,
    #[serde(rename = "emailType")]
    pub email_type: EmailType,
    #[serde(rename = "ignoreFrequencyLimit")]
    pub ignore_frequency_limit: bool,
    pub trigger: WorkflowTrigger,
    #[serde(default)]
    pub entry: Option<WorkflowEntry>,
    #[serde(rename = "exitRules")]
    pub exit_rules: Vec<WorkflowExitRule>,
    #[serde(default)]
    pub timezone: Option<WorkflowTimezone>,
    #[serde(rename = "sendWindow", default)]
    pub send_window: Option<WorkflowSendWindow>,
    pub steps: Vec<WorkflowStep>,
    pub edges: Vec<WorkflowEdge>,
    #[serde(default)]
    pub layout: Option<HashMap<String, WorkflowLayoutPosition>>,
    #[serde(rename = "audienceId", default)]
    pub audience_id: Option<String>,
    #[serde(rename = "topicId", default)]
    pub topic_id: Option<String>,
    #[serde(rename = "publishedVersionId", default)]
    pub published_version_id: Option<String>,
    #[serde(
        rename = "firstExecutionAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub first_execution_at: Option<DateTime<Utc>>,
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

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowSummary {
    #[serde(flatten)]
    pub workflow: Workflow,
    #[serde(rename = "blockedExecutionCount")]
    pub blocked_execution_count: i64,
    #[serde(rename = "publishedEmailType", default)]
    pub published_email_type: Option<EmailType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowPublishedVersion {
    pub id: String,
    pub number: i64,
    #[serde(rename = "emailType")]
    pub email_type: EmailType,
    pub trigger: WorkflowTrigger,
    #[serde(default)]
    pub entry: Option<WorkflowEntry>,
    #[serde(rename = "exitRules")]
    pub exit_rules: Vec<WorkflowExitRule>,
    #[serde(default)]
    pub timezone: Option<WorkflowTimezone>,
    #[serde(rename = "sendWindow", default)]
    pub send_window: Option<WorkflowSendWindow>,
    pub steps: Vec<WorkflowStep>,
    pub edges: Vec<WorkflowEdge>,
    #[serde(default)]
    pub layout: Option<HashMap<String, WorkflowLayoutPosition>>,
    #[serde(
        rename = "createdAt",
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowDetail {
    #[serde(flatten)]
    pub summary: WorkflowSummary,
    #[serde(rename = "hasUnpublishedChanges")]
    pub has_unpublished_changes: bool,
    #[serde(rename = "publishedVersion", default)]
    pub published_version: Option<WorkflowPublishedVersion>,
}
