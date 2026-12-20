use super::{BatchItemError, ContactUnsubscribeActor};
use chrono::{DateTime, Utc};
use serde::de::Error;
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub email: String,
    #[serde(rename = "externalId", default)]
    pub external_id: Option<String>,
    #[serde(default)]
    pub subscribed: bool,
    #[serde(default)]
    pub data: Option<serde_json::Map<String, serde_json::Value>>,
    #[serde(
        rename = "createdAt",
        default,
        serialize_with = "super::timestamp::serialize"
    )]
    pub created_at: DateTime<Utc>,
    #[serde(
        rename = "updatedAt",
        default,
        serialize_with = "super::timestamp::serialize"
    )]
    pub updated_at: DateTime<Utc>,
    #[serde(rename = "projectId", default)]
    pub project_id: String,
    #[serde(
        rename = "lastEventAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub last_event_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "unsubscribedAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub unsubscribed_at: Option<DateTime<Utc>>,
    #[serde(rename = "unsubscribedBy", default)]
    pub unsubscribed_by: Option<ContactUnsubscribeActor>,
    #[serde(rename = "resubscriptionLocked")]
    pub resubscription_locked: bool,
    #[serde(rename = "bounceCount")]
    pub bounce_count: i64,
    #[serde(
        rename = "lastBouncedAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub last_bounced_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateContactRequest {
    pub email: String,
    #[serde(rename = "externalId", skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Map<String, serde_json::Value>>,
}

impl CreateContactRequest {
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            external_id: None,
            subscribed: None,
            data: None,
        }
    }
}

impl From<&str> for CreateContactRequest {
    fn from(email: &str) -> Self {
        Self::new(email)
    }
}

impl From<String> for CreateContactRequest {
    fn from(email: String) -> Self {
        Self::new(email)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum ContactDataUpdate {
    Object(serde_json::Map<String, serde_json::Value>),
    Null,
}

impl<'de> Deserialize<'de> for ContactDataUpdate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match serde_json::Value::deserialize(deserializer)? {
            serde_json::Value::Object(fields) => Ok(Self::Object(fields)),
            serde_json::Value::Null => Ok(Self::Null),
            _ => Err(D::Error::custom("contact data must be an object or null")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateContactRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(
        rename = "externalId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[serde(deserialize_with = "super::patch::deserialize_present")]
    pub external_id: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default, deserialize_with = "super::patch::deserialize_present")]
    pub data: Option<ContactDataUpdate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactSummary {
    pub id: String,
    pub email: String,
    #[serde(rename = "externalId")]
    pub external_id: Option<String>,
    pub subscribed: bool,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddContactsRequest {
    #[serde(rename = "contactIds")]
    pub contact_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddContactsResponse {
    #[serde(rename = "addedCount")]
    pub added_count: i64,
    #[serde(default)]
    pub contacts: Vec<ContactSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateContactBatchEntry {
    pub email: String,
    #[serde(
        rename = "externalId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[serde(deserialize_with = "super::patch::deserialize_present")]
    pub external_id: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default, deserialize_with = "super::patch::deserialize_present")]
    pub data: Option<ContactDataUpdate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateContactBatchRequest {
    pub contacts: Vec<UpdateContactBatchEntry>,
    #[serde(rename = "triggerWorkflows", skip_serializing_if = "Option::is_none")]
    pub trigger_workflows: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContactBatchResult {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(rename = "externalId", default)]
    pub external_id: Option<String>,
    #[serde(default)]
    pub subscribed: Option<bool>,
    #[serde(rename = "createdAt", default)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub error: Option<BatchItemError>,
}

impl Serialize for ContactBatchResult {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut row = serializer.serialize_map(None)?;

        if let Some(error) = &self.error {
            row.serialize_entry("error", error)?;
            return row.end();
        }
        row.serialize_entry("id", &self.id)?;
        row.serialize_entry("email", &self.email)?;
        row.serialize_entry("externalId", &self.external_id)?;
        row.serialize_entry("subscribed", &self.subscribed)?;
        row.serialize_entry(
            "createdAt",
            &self.created_at.as_ref().map(super::timestamp::Timestamp),
        )?;

        row.end()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactBatchResponse {
    pub results: Vec<ContactBatchResult>,
    #[serde(rename = "successCount")]
    pub success_count: u32,
    #[serde(rename = "failedCount")]
    pub failed_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateContactBatchRequest {
    pub contacts: Vec<CreateContactRequest>,
    #[serde(rename = "audienceId", skip_serializing_if = "Option::is_none")]
    pub audience_id: Option<String>,
    #[serde(rename = "topicId", skip_serializing_if = "Option::is_none")]
    pub topic_id: Option<String>,
    #[serde(rename = "triggerWorkflows", skip_serializing_if = "Option::is_none")]
    pub trigger_workflows: Option<bool>,
}
