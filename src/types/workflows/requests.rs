use super::super::{EmailType, WorkflowPendingAction};
use super::{
    WorkflowEdge, WorkflowEntry, WorkflowExitRule, WorkflowLayoutPosition, WorkflowSendWindow,
    WorkflowStep, WorkflowTimezone, WorkflowTrigger,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWorkflowRequest {
    pub name: String,
    #[serde(rename = "emailType", skip_serializing_if = "Option::is_none")]
    pub email_type: Option<EmailType>,
    #[serde(
        rename = "ignoreFrequencyLimit",
        skip_serializing_if = "Option::is_none"
    )]
    pub ignore_frequency_limit: Option<bool>,
    pub trigger: WorkflowTrigger,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry: Option<WorkflowEntry>,
    #[serde(rename = "exitRules", skip_serializing_if = "Option::is_none")]
    pub exit_rules: Option<Vec<WorkflowExitRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<WorkflowTimezone>,
    #[serde(rename = "sendWindow", skip_serializing_if = "Option::is_none")]
    pub send_window: Option<WorkflowSendWindow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<WorkflowStep>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edges: Option<Vec<WorkflowEdge>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<HashMap<String, WorkflowLayoutPosition>>,
    #[serde(rename = "audienceId", skip_serializing_if = "Option::is_none")]
    pub audience_id: Option<String>,
    #[serde(rename = "topicId", skip_serializing_if = "Option::is_none")]
    pub topic_id: Option<String>,
}

impl CreateWorkflowRequest {
    pub fn new(name: impl Into<String>, trigger: WorkflowTrigger) -> Self {
        Self {
            name: name.into(),
            email_type: None,
            ignore_frequency_limit: None,
            trigger,
            entry: None,
            exit_rules: None,
            timezone: None,
            send_window: None,
            steps: None,
            edges: None,
            layout: None,
            audience_id: None,
            topic_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateWorkflowRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "emailType", skip_serializing_if = "Option::is_none")]
    pub email_type: Option<EmailType>,
    #[serde(
        rename = "ignoreFrequencyLimit",
        skip_serializing_if = "Option::is_none"
    )]
    pub ignore_frequency_limit: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<WorkflowTrigger>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub entry: Option<Option<WorkflowEntry>>,
    #[serde(rename = "exitRules", skip_serializing_if = "Option::is_none")]
    pub exit_rules: Option<Vec<WorkflowExitRule>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub timezone: Option<Option<WorkflowTimezone>>,
    #[serde(
        rename = "sendWindow",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub send_window: Option<Option<WorkflowSendWindow>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<WorkflowStep>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edges: Option<Vec<WorkflowEdge>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub layout: Option<Option<HashMap<String, WorkflowLayoutPosition>>>,
    #[serde(
        rename = "audienceId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub audience_id: Option<Option<String>>,
    #[serde(rename = "topicId", default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub topic_id: Option<Option<String>>,
    #[serde(rename = "expectedUpdatedAt", skip_serializing_if = "Option::is_none")]
    pub expected_updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DuplicateWorkflowRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumeWorkflowRequest {
    pub pending: WorkflowPendingAction,
}
