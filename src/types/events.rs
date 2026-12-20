use super::{EventDataType, EventIdentity, EventSource, PaginatedList};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendEventRequest {
    pub name: String,
    #[serde(flatten)]
    pub identity: EventIdentity,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Map<String, serde_json::Value>>,
    #[serde(rename = "contactData", skip_serializing_if = "Option::is_none")]
    pub contact_data: Option<serde_json::Map<String, serde_json::Value>>,
    #[serde(rename = "occurredAt", skip_serializing_if = "Option::is_none")]
    pub occurred_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backfill: Option<bool>,
}

impl SendEventRequest {
    pub fn new(name: impl Into<String>, identity: EventIdentity) -> Self {
        Self {
            name: name.into(),
            identity,
            data: None,
            contact_data: None,
            occurred_at: None,
            backfill: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendEventResponse {
    pub id: String,
    pub name: String,
    #[serde(rename = "contactId")]
    pub contact_id: String,
    #[serde(rename = "occurredAt", serialize_with = "super::timestamp::serialize")]
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendEventBatchRequest {
    pub events: Vec<SendEventRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventOutcome {
    #[serde(rename = "workflowId")]
    pub workflow_id: String,
    #[serde(rename = "workflowName", default)]
    pub workflow_name: Option<String>,
    #[serde(rename = "executionId", default)]
    pub execution_id: Option<String>,
    pub outcome: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulateEventResponse {
    pub outcomes: Vec<EventOutcome>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactEvent {
    pub id: String,
    pub name: String,
    #[serde(rename = "contactId")]
    pub contact_id: String,
    #[serde(rename = "contactEmail", default)]
    pub contact_email: Option<String>,
    pub data: serde_json::Map<String, serde_json::Value>,
    pub source: EventSource,
    pub backfill: bool,
    pub depth: i64,
    #[serde(default)]
    pub outcomes: Option<Vec<EventOutcome>>,
    #[serde(rename = "occurredAt", serialize_with = "super::timestamp::serialize")]
    pub occurred_at: DateTime<Utc>,
    #[serde(
        rename = "dispatchedAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub dispatched_at: Option<DateTime<Utc>>,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventDefinition {
    pub name: String,
    #[serde(default)]
    pub schema: Option<HashMap<String, EventDataType>>,
    #[serde(rename = "dataKeys")]
    pub data_keys: Vec<String>,
    #[serde(
        rename = "lastSeenAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub last_seen_at: Option<DateTime<Utc>>,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
}

pub type EventDefinitionListResponse = PaginatedList<EventDefinition>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEventDefinitionRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<HashMap<String, EventDataType>>,
}

impl CreateEventDefinitionRequest {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            schema: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEventDefinitionRequest {
    pub schema: Option<HashMap<String, EventDataType>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteEventDefinitionResponse {
    pub name: String,
    pub deleted: bool,
}
