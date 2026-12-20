use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemsList<T> {
    pub items: Vec<T>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchItemError {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<HashMap<String, Vec<String>>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SendBatchResult {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub error: Option<BatchItemError>,
}

impl Serialize for SendBatchResult {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut row = serializer.serialize_map(None)?;

        match &self.error {
            Some(error) => row.serialize_entry("error", error)?,
            None => row.serialize_entry("id", &self.id)?,
        }

        row.end()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendBatchResponse {
    pub results: Vec<SendBatchResult>,
    #[serde(rename = "successCount")]
    pub success_count: u32,
    #[serde(rename = "failedCount")]
    pub failed_count: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PaginatedList<T> {
    pub items: Vec<T>,
    #[serde(default)]
    pub total: Option<i64>,
    #[serde(default)]
    pub page: Option<i64>,
    #[serde(rename = "totalPages", default)]
    pub total_pages: Option<i64>,
    #[serde(rename = "hasMore", default)]
    pub has_more: Option<bool>,
    #[serde(rename = "nextCursor", default)]
    pub next_cursor: Option<String>,
    #[serde(rename = "prevCursor", default)]
    pub prev_cursor: Option<String>,
}

impl<T: Serialize> Serialize for PaginatedList<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut page = serializer.serialize_map(None)?;
        page.serialize_entry("items", &self.items)?;

        if self.has_more.is_some() {
            page.serialize_entry("hasMore", &self.has_more)?;
            page.serialize_entry("nextCursor", &self.next_cursor)?;
            page.serialize_entry("prevCursor", &self.prev_cursor)?;
        } else {
            page.serialize_entry("total", &self.total)?;
            page.serialize_entry("page", &self.page)?;
            page.serialize_entry("totalPages", &self.total_pages)?;
        }

        page.end()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteResponse {
    pub id: String,
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudienceRemoveContactResponse {
    #[serde(rename = "audienceId")]
    pub audience_id: String,
    #[serde(rename = "contactId")]
    pub contact_id: String,
    pub removed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicRemoveContactResponse {
    #[serde(rename = "topicId")]
    pub topic_id: String,
    #[serde(rename = "contactId")]
    pub contact_id: String,
    pub removed: bool,
}
