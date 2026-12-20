use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::ops::Deref;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Topic {
    #[serde(flatten)]
    pub base: TopicMutationResponse,
    #[serde(rename = "contactsCount")]
    pub contacts_count: i64,
    #[serde(rename = "subscribedContactsCount")]
    pub subscribed_contacts_count: i64,
    #[serde(rename = "broadcastsCount")]
    pub broadcasts_count: i64,
}

impl Deref for Topic {
    type Target = TopicMutationResponse;
    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicMutationResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "audienceId")]
    pub audience_id: String,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt", serialize_with = "super::timestamp::serialize")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateTopicRequest {
    #[serde(rename = "audienceId")]
    pub audience_id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl CreateTopicRequest {
    pub fn new(audience_id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            audience_id: audience_id.into(),
            name: name.into(),
            description: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateTopicRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
