use super::{EmailStatus, EmailType};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Email {
    pub id: String,
    #[serde(rename = "messageId", default)]
    pub message_id: Option<String>,
    #[serde(rename = "providerMessageId", default)]
    pub provider_message_id: Option<String>,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub html: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    pub status: EmailStatus,
    #[serde(rename = "type")]
    pub email_type: EmailType,
    #[serde(rename = "contactId", default)]
    pub contact_id: Option<String>,
    #[serde(rename = "broadcastId", default)]
    pub broadcast_id: Option<String>,
    #[serde(rename = "broadcastVariantId", default)]
    pub broadcast_variant_id: Option<String>,
    #[serde(rename = "workflowId", default)]
    pub workflow_id: Option<String>,
    #[serde(rename = "workflowExecutionId", default)]
    pub workflow_execution_id: Option<String>,
    #[serde(rename = "workflowStepKey", default)]
    pub workflow_step_key: Option<String>,
    #[serde(rename = "projectId")]
    pub project_id: String,
    #[serde(
        rename = "openedAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub opened_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "clickedAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub clicked_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "unsubscribedAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub unsubscribed_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "scheduledAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub scheduled_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "cancelledAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub cancelled_at: Option<DateTime<Utc>>,
    #[serde(rename = "userAgent", default)]
    pub user_agent: Option<String>,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt", serialize_with = "super::timestamp::serialize")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailAttachment {
    pub filename: String,
    pub content: String,
    #[serde(rename = "contentType")]
    pub content_type: String,
    #[serde(rename = "contentId", default, skip_serializing_if = "Option::is_none")]
    pub content_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StringOrList {
    Single(String),
    Multiple(Vec<String>),
}

impl Default for StringOrList {
    fn default() -> Self {
        Self::Single(String::new())
    }
}

impl From<String> for StringOrList {
    fn from(value: String) -> Self {
        Self::Single(value)
    }
}

impl From<&str> for StringOrList {
    fn from(value: &str) -> Self {
        Self::Single(value.to_string())
    }
}

impl From<Vec<String>> for StringOrList {
    fn from(value: Vec<String>) -> Self {
        Self::Multiple(value)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SendEmailRequest {
    pub from: String,
    pub to: StringOrList,
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[cfg(feature = "markup")]
    #[serde(skip)]
    pub markup: Option<String>,
    #[serde(rename = "replyTo", skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<StringOrList>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc: Option<StringOrList>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bcc: Option<StringOrList>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<EmailAttachment>>,
    #[serde(rename = "openTracking", skip_serializing_if = "Option::is_none")]
    pub open_tracking: Option<bool>,
    #[serde(rename = "clickTracking", skip_serializing_if = "Option::is_none")]
    pub click_tracking: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
    #[serde(rename = "scheduledAt", skip_serializing_if = "Option::is_none")]
    pub scheduled_at: Option<String>,
}

impl SendEmailRequest {
    pub fn new(
        from: impl Into<String>,
        to: impl Into<StringOrList>,
        subject: impl Into<String>,
    ) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            subject: subject.into(),
            html: None,
            text: None,
            #[cfg(feature = "markup")]
            markup: None,
            reply_to: None,
            cc: None,
            bcc: None,
            attachments: None,
            open_tracking: None,
            click_tracking: None,
            headers: None,
            scheduled_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateScheduledEmailRequest {
    #[serde(rename = "scheduledAt")]
    pub scheduled_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SendEmailBatchItem {
    pub from: String,
    pub to: String,
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[cfg(feature = "markup")]
    #[serde(skip)]
    pub markup: Option<String>,
    #[serde(rename = "replyTo", skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<StringOrList>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cc: Option<StringOrList>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bcc: Option<StringOrList>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<EmailAttachment>>,
    #[serde(rename = "openTracking", skip_serializing_if = "Option::is_none")]
    pub open_tracking: Option<bool>,
    #[serde(rename = "clickTracking", skip_serializing_if = "Option::is_none")]
    pub click_tracking: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
}

impl SendEmailBatchItem {
    pub fn new(from: impl Into<String>, to: impl Into<String>, subject: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            subject: subject.into(),
            html: None,
            text: None,
            #[cfg(feature = "markup")]
            markup: None,
            reply_to: None,
            cc: None,
            bcc: None,
            attachments: None,
            open_tracking: None,
            click_tracking: None,
            headers: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendEmailResponse {
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SendEmailBatchRequest {
    pub emails: Vec<SendEmailBatchItem>,
}
