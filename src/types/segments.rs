use super::{LogicalOperator, SegmentRuleOperator};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SegmentRule {
    pub field: String,
    pub operator: SegmentRuleOperator,
    pub value: serde_json::Value,
    #[serde(rename = "groupId", default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    #[serde(
        rename = "groupOperator",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub group_operator: Option<LogicalOperator>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentGroup {
    pub id: String,
    pub operator: LogicalOperator,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Segment {
    pub id: String,
    pub name: String,
    pub rules: Vec<SegmentRule>,
    pub operator: LogicalOperator,
    #[serde(rename = "limitToTopics", default)]
    pub limit_to_topics: Vec<String>,
    #[serde(default)]
    pub groups: Option<Vec<SegmentGroup>>,
    #[serde(rename = "audienceId")]
    pub audience_id: String,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt", serialize_with = "super::timestamp::serialize")]
    pub updated_at: DateTime<Utc>,
    #[serde(
        rename = "lastRunAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub last_run_at: Option<DateTime<Utc>>,
    #[serde(rename = "lastRunCount", default)]
    pub last_run_count: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateSegmentRequest {
    #[serde(rename = "audienceId")]
    pub audience_id: String,
    pub name: String,
    pub rules: Vec<SegmentRule>,
    pub operator: LogicalOperator,
    #[serde(rename = "limitToTopics", skip_serializing_if = "Option::is_none")]
    pub limit_to_topics: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<SegmentGroup>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateSegmentRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<SegmentRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<LogicalOperator>,
    #[serde(rename = "limitToTopics", skip_serializing_if = "Option::is_none")]
    pub limit_to_topics: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<SegmentGroup>>,
    #[serde(rename = "triggerWorkflows", skip_serializing_if = "Option::is_none")]
    pub trigger_workflows: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PreviewSegmentRequest {
    #[serde(rename = "audienceId")]
    pub audience_id: String,
    pub rules: Vec<SegmentRule>,
    pub operator: LogicalOperator,
    #[serde(rename = "limitToTopics", skip_serializing_if = "Option::is_none")]
    pub limit_to_topics: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<SegmentGroup>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewSegmentContact {
    pub id: String,
    pub email: String,
    #[serde(rename = "externalId")]
    pub external_id: Option<String>,
    pub subscribed: bool,
    #[serde(default)]
    pub data: Option<serde_json::Map<String, serde_json::Value>>,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PreviewSegmentResponse {
    #[serde(rename = "contactsCount", default)]
    pub contacts_count: i64,
    #[serde(default)]
    pub contacts: Vec<PreviewSegmentContact>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SegmentCalculateResponse {
    #[serde(rename = "contactsCount", default)]
    pub contacts_count: i64,
    #[serde(rename = "segmentId", default)]
    pub segment_id: String,
    #[serde(rename = "segmentName", default)]
    pub segment_name: String,
    #[serde(
        rename = "lastRunAt",
        default,
        serialize_with = "super::timestamp::serialize"
    )]
    pub last_run_at: DateTime<Utc>,
}
