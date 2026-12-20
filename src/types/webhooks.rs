use super::{WebhookEventCategory, WebhookEventType};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::Deref;

#[derive(Clone, Serialize, Deserialize)]
pub struct RotateWebhookResponse {
    pub id: String,
    pub secret: String,
}

impl fmt::Debug for RotateWebhookResponse {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RotateWebhookResponse")
            .field("id", &self.id)
            .field("secret", &"[REDACTED]")
            .finish()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Webhook {
    pub id: String,
    #[serde(rename = "projectId")]
    pub project_id: String,
    pub url: String,
    #[serde(default)]
    pub events: Vec<WebhookEventType>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(rename = "hasSecret", default)]
    pub has_secret: bool,
    #[serde(rename = "failureCount", default)]
    pub failure_count: i64,
    #[serde(
        rename = "lastFailureAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub last_failure_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "lastDeliveryAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub last_delivery_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "disabledAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub disabled_at: Option<DateTime<Utc>>,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt", serialize_with = "super::timestamp::serialize")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CreatedWebhook {
    #[serde(flatten)]
    pub webhook: Webhook,
    pub secret: String,
}

impl Deref for CreatedWebhook {
    type Target = Webhook;
    fn deref(&self) -> &Self::Target {
        &self.webhook
    }
}

impl fmt::Debug for CreatedWebhook {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CreatedWebhook")
            .field("webhook", &self.webhook)
            .field("secret", &"[REDACTED]")
            .finish()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateWebhookRequest {
    pub url: String,
    pub events: Vec<WebhookEventType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl CreateWebhookRequest {
    pub fn new(url: impl Into<String>, events: Vec<WebhookEventType>) -> Self {
        Self {
            url: url.into(),
            events,
            enabled: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateWebhookRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<WebhookEventType>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookTestResponse {
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub status: i64,
    #[serde(rename = "statusText", default)]
    pub status_text: String,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookEventDefinition {
    pub name: WebhookEventType,
    pub category: WebhookEventCategory,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookEventsResponse {
    pub items: Vec<WebhookEventDefinition>,
}
