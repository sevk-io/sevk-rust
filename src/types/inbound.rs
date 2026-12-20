use super::params::search_query;
use super::{
    BroadcastLifecycleStatus, EmailStatus, FreeAllowance, InboundBlocklistType, InboundEmailStatus,
    PaginatedList,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundAttachment {
    pub id: String,
    pub filename: String,
    #[serde(rename = "contentType")]
    pub content_type: String,
    #[serde(rename = "contentId")]
    pub content_id: Option<String>,
    pub size: i64,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundReplyToEmailRef {
    pub id: String,
    #[serde(rename = "messageId", default)]
    pub message_id: Option<String>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub from: Option<String>,
    pub status: EmailStatus,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "broadcastId", default)]
    pub broadcast_id: Option<String>,
    #[serde(rename = "contactId", default)]
    pub contact_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundReplyToBroadcastRef {
    pub id: String,
    pub name: String,
    pub subject: String,
    pub status: BroadcastLifecycleStatus,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundReplyEmailSummary {
    pub id: String,
    pub subject: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundReplyBroadcastSummary {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundEmailSummary {
    pub id: String,
    #[serde(rename = "messageId")]
    pub message_id: Option<String>,
    pub from: String,
    pub to: String,
    pub subject: Option<String>,
    pub status: InboundEmailStatus,
    #[serde(rename = "isSpam")]
    pub is_spam: bool,
    #[serde(rename = "isVirus")]
    pub is_virus: bool,
    #[serde(rename = "spamScore")]
    pub spam_score: Option<f64>,
    #[serde(rename = "rawSize")]
    pub raw_size: i64,
    #[serde(rename = "domainId")]
    pub domain_id: Option<String>,
    #[serde(rename = "replyToEmailId")]
    pub reply_to_email_id: Option<String>,
    #[serde(rename = "replyToBroadcastId")]
    pub reply_to_broadcast_id: Option<String>,
    #[serde(rename = "receivedAt", serialize_with = "super::timestamp::serialize")]
    pub received_at: DateTime<Utc>,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "replyToEmail")]
    pub reply_to_email: Option<InboundReplyEmailSummary>,
    #[serde(rename = "replyToBroadcast")]
    pub reply_to_broadcast: Option<InboundReplyBroadcastSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundEmail {
    pub id: String,
    #[serde(rename = "messageId", default)]
    pub message_id: Option<String>,
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub cc: Vec<String>,
    #[serde(default)]
    pub subject: Option<String>,
    pub status: InboundEmailStatus,
    #[serde(rename = "isSpam", default)]
    pub is_spam: bool,
    #[serde(rename = "isVirus", default)]
    pub is_virus: bool,
    #[serde(rename = "spamScore", default)]
    pub spam_score: Option<f64>,
    #[serde(rename = "rawSize", default)]
    pub raw_size: i64,
    #[serde(rename = "domainId", default)]
    pub domain_id: Option<String>,
    #[serde(rename = "receivedAt", serialize_with = "super::timestamp::serialize")]
    pub received_at: DateTime<Utc>,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "inReplyTo", default)]
    pub in_reply_to: Option<String>,
    #[serde(default)]
    pub references: Vec<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub html: Option<String>,
    #[serde(default)]
    pub headers: Option<serde_json::Value>,
    #[serde(rename = "projectId")]
    pub project_id: String,
    #[serde(
        rename = "processedAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub processed_at: Option<DateTime<Utc>>,
    #[serde(rename = "updatedAt", serialize_with = "super::timestamp::serialize")]
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub attachments: Vec<InboundAttachment>,
    #[serde(rename = "replyToEmailId", default)]
    pub reply_to_email_id: Option<String>,
    #[serde(rename = "replyToBroadcastId", default)]
    pub reply_to_broadcast_id: Option<String>,
    #[serde(rename = "replyToEmail", default)]
    pub reply_to_email: Option<InboundReplyToEmailRef>,
    #[serde(rename = "replyToBroadcast", default)]
    pub reply_to_broadcast: Option<InboundReplyToBroadcastRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InboundStats {
    #[serde(rename = "totalCount")]
    pub total_count: i64,
    #[serde(rename = "countsByStatus")]
    pub counts_by_status: InboundStatsCounts,
    #[serde(rename = "spamCount")]
    pub spam_count: i64,
    #[serde(rename = "blocklistRejectedCount")]
    pub blocklist_rejected_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InboundStatsCounts {
    #[serde(rename = "RECEIVED")]
    pub received: i64,
    #[serde(rename = "PROCESSED")]
    pub processed: i64,
    #[serde(rename = "BOUNCED")]
    pub bounced: i64,
    #[serde(rename = "BLOCKED")]
    pub blocked: i64,
    #[serde(rename = "FAILED")]
    pub failed: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundRoute {
    pub id: String,
    #[serde(rename = "projectId", default)]
    pub project_id: String,
    pub name: String,
    pub pattern: String,
    pub target: String,
    pub priority: i32,
    pub enabled: bool,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt", serialize_with = "super::timestamp::serialize")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateInboundRouteRequest {
    pub name: String,
    pub pattern: String,
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl CreateInboundRouteRequest {
    pub fn new(
        name: impl Into<String>,
        pattern: impl Into<String>,
        target: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            pattern: pattern.into(),
            target: target.into(),
            priority: None,
            enabled: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateInboundRouteRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundBlocklistEntry {
    pub id: String,
    #[serde(rename = "projectId", default)]
    pub project_id: String,
    #[serde(rename = "type")]
    pub entry_type: InboundBlocklistType,
    pub value: String,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AddInboundBlocklistRequest {
    #[serde(rename = "type")]
    pub entry_type: InboundBlocklistType,
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundQuota {
    #[serde(rename = "projectId", default)]
    pub project_id: String,
    #[serde(rename = "monthlyEmailLimit", default)]
    pub monthly_email_limit: Option<i64>,
    #[serde(rename = "monthlyEmailsUsed", default)]
    pub monthly_emails_used: i64,
    #[serde(rename = "monthlyRemaining", default)]
    pub monthly_remaining: Option<i64>,
    #[serde(rename = "freeEmails")]
    pub free_emails: FreeAllowance,
    #[serde(rename = "emailPrice")]
    pub email_price: String,
    #[serde(rename = "resetAt", serialize_with = "super::timestamp::serialize")]
    pub reset_at: DateTime<Utc>,
    #[serde(
        rename = "pausedAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub paused_at: Option<DateTime<Utc>>,
    #[serde(rename = "pausedReason", default)]
    pub paused_reason: Option<String>,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInboundQuotaRequest {
    #[serde(rename = "monthlyEmailLimit")]
    pub monthly_email_limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundSecurityConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "domainId")]
    pub domain_id: String,
    #[serde(rename = "dmarcStrict")]
    pub dmarc_strict: bool,
    #[serde(rename = "spfRequired")]
    pub spf_required: bool,
    #[serde(rename = "spamThreshold", deserialize_with = "Option::deserialize")]
    pub spam_threshold: Option<f64>,
    #[serde(rename = "catchAllEnabled")]
    pub catch_all_enabled: bool,
    #[serde(rename = "acceptedRecipients")]
    pub accepted_recipients: Vec<String>,
    #[serde(rename = "maxAttachmentSize")]
    pub max_attachment_size: i64,
    #[serde(rename = "allowedMimeTypes")]
    pub allowed_mime_types: Vec<String>,
    #[serde(
        rename = "createdAt",
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "updatedAt",
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub updated_at: Option<DateTime<Utc>>,
    pub platform: InboundSecurityPlatform,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundSecurityPlatform {
    #[serde(rename = "maxAttachmentSizeCap")]
    pub max_attachment_size_cap: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateInboundSecurityRequest {
    #[serde(rename = "dmarcStrict", skip_serializing_if = "Option::is_none")]
    pub dmarc_strict: Option<bool>,
    #[serde(rename = "spfRequired", skip_serializing_if = "Option::is_none")]
    pub spf_required: Option<bool>,
    #[serde(rename = "spamThreshold", skip_serializing_if = "Option::is_none")]
    #[serde(default, deserialize_with = "super::patch::deserialize_present")]
    pub spam_threshold: Option<Option<f64>>,
    #[serde(rename = "catchAllEnabled", skip_serializing_if = "Option::is_none")]
    pub catch_all_enabled: Option<bool>,
    #[serde(rename = "acceptedRecipients", skip_serializing_if = "Option::is_none")]
    pub accepted_recipients: Option<Vec<String>>,
    #[serde(rename = "maxAttachmentSize", skip_serializing_if = "Option::is_none")]
    pub max_attachment_size: Option<i64>,
    #[serde(rename = "allowedMimeTypes", skip_serializing_if = "Option::is_none")]
    pub allowed_mime_types: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct InboundStatsRequest {
    pub domain_id: Option<String>,
}

impl InboundStatsRequest {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        self.domain_id
            .iter()
            .map(|domain_id| ("domainId", domain_id.clone()))
            .collect()
    }
}

#[derive(Debug, Clone, Default)]
pub struct ListInboundRequest {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub search: Option<String>,
    pub status: Option<InboundEmailStatus>,
    pub domain_id: Option<String>,
    pub broadcast_id: Option<String>,
    pub is_spam: Option<bool>,
    pub is_virus: Option<bool>,
}

impl ListInboundRequest {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        let mut params = search_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
            self.search.as_deref(),
        );
        if let Some(ref status) = self.status {
            params.push(("status", status.as_str().to_string()));
        }
        if let Some(ref domain_id) = self.domain_id {
            params.push(("domainId", domain_id.clone()));
        }
        if let Some(ref broadcast_id) = self.broadcast_id {
            params.push(("broadcastId", broadcast_id.clone()));
        }
        if let Some(is_spam) = self.is_spam {
            params.push(("isSpam", is_spam.to_string()));
        }
        if let Some(is_virus) = self.is_virus {
            params.push(("isVirus", is_virus.to_string()));
        }
        params
    }
}

pub type InboundListResponse = PaginatedList<InboundEmailSummary>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundAttachmentDownload {
    pub url: String,
    pub filename: String,
    #[serde(rename = "contentType")]
    pub content_type: String,
}
