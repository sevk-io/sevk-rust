use super::super::{
    WorkflowDateRepeat, WorkflowEntryMode, WorkflowLogicalOperator, WorkflowRuleOperator,
    WorkflowSegmentTransition, WorkflowSplitMetric, WorkflowStepType, WorkflowTriggerType,
    WorkflowWebhookFailure, WorkflowWebhookMethod, WorkflowWeekday,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRule {
    pub field: String,
    pub operator: WorkflowRuleOperator,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
    #[serde(rename = "groupId", skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    #[serde(rename = "groupOperator", skip_serializing_if = "Option::is_none")]
    pub group_operator: Option<WorkflowLogicalOperator>,
}

impl WorkflowRule {
    pub fn new(field: impl Into<String>, operator: WorkflowRuleOperator) -> Self {
        Self {
            field: field.into(),
            operator,
            value: None,
            group_id: None,
            group_operator: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRuleGroup {
    pub id: String,
    pub operator: WorkflowLogicalOperator,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowRuleSet {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<WorkflowRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<WorkflowLogicalOperator>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<WorkflowRuleGroup>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowTrigger {
    #[serde(rename = "type")]
    pub trigger_type: WorkflowTriggerType,
    #[serde(rename = "eventName", skip_serializing_if = "Option::is_none")]
    pub event_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<WorkflowRuleSet>,
    #[serde(rename = "segmentId", skip_serializing_if = "Option::is_none")]
    pub segment_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<WorkflowSegmentTransition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat: Option<WorkflowDateRepeat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub from: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub to: Option<serde_json::Value>,
}

impl WorkflowTrigger {
    pub fn new(trigger_type: WorkflowTriggerType) -> Self {
        Self {
            trigger_type,
            event_name: None,
            filter: None,
            segment_id: None,
            transition: None,
            field: None,
            offset: None,
            repeat: None,
            time: None,
            from: None,
            to: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<WorkflowEntryMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowExitRule {
    #[serde(rename = "eventName", skip_serializing_if = "Option::is_none")]
    pub event_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<WorkflowRuleSet>,
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    pub match_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowTimezone {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowSendWindow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<Vec<WorkflowWeekday>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowLayoutPosition {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowSplitVariant {
    pub key: String,
    pub weight: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowSplitWinner {
    pub metric: WorkflowSplitMetric,
    #[serde(rename = "sampleSize")]
    pub sample_size: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowStepConfig {
    #[serde(rename = "templateId", skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(rename = "replyTo", skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    #[serde(rename = "ignoreSendWindow", skip_serializing_if = "Option::is_none")]
    pub ignore_send_window: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    #[serde(rename = "eventName", skip_serializing_if = "Option::is_none")]
    pub event_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<WorkflowRuleSet>,
    #[serde(rename = "match", skip_serializing_if = "Option::is_none")]
    pub match_path: Option<String>,
    #[serde(rename = "emailStep", skip_serializing_if = "Option::is_none")]
    pub email_step: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<WorkflowRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<WorkflowLogicalOperator>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<WorkflowRuleGroup>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Map<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    #[serde(rename = "audienceId", skip_serializing_if = "Option::is_none")]
    pub audience_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<WorkflowSplitVariant>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winner: Option<WorkflowSplitWinner>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<WorkflowWebhookMethod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, Option<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<serde_json::Value>,
    #[serde(rename = "onFailure", skip_serializing_if = "Option::is_none")]
    pub on_failure: Option<WorkflowWebhookFailure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStep {
    pub key: String,
    #[serde(rename = "type")]
    pub step_type: WorkflowStepType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<WorkflowStepConfig>,
}

impl WorkflowStep {
    pub fn new(key: impl Into<String>, step_type: WorkflowStepType) -> Self {
        Self {
            key: key.into(),
            step_type,
            config: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowEdge {
    pub from: String,
    pub to: String,
    #[serde(rename = "type")]
    pub edge_type: String,
}
