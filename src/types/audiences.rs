use super::AudienceVisibility;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::ops::Deref;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Audience {
    #[serde(flatten)]
    pub base: AudienceMutationResponse,
    #[serde(rename = "contactsCount")]
    pub contacts_count: i64,
    #[serde(rename = "subscribedContactsCount")]
    pub subscribed_contacts_count: i64,
    #[serde(rename = "broadcastsCount")]
    pub broadcasts_count: i64,
    #[serde(rename = "topicsCount")]
    pub topics_count: i64,
    #[serde(rename = "segmentsCount")]
    pub segments_count: i64,
}

impl Deref for Audience {
    type Target = AudienceMutationResponse;
    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudienceMutationResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub visibility: AudienceVisibility,
    #[serde(rename = "projectId")]
    pub project_id: String,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt", serialize_with = "super::timestamp::serialize")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateAudienceRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<AudienceVisibility>,
}

impl CreateAudienceRequest {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: None,
            visibility: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateAudienceRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<AudienceVisibility>,
}
