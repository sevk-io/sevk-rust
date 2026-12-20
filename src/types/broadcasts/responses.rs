use super::super::{BroadcastEmailStatus, EmailType};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BroadcastEmailContact {
    #[serde(default)]
    pub id: Option<String>,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastEmail {
    pub id: String,
    #[serde(rename = "messageId", default)]
    pub message_id: Option<String>,
    pub to: String,
    #[serde(default)]
    pub subject: String,
    pub status: BroadcastEmailStatus,
    #[serde(rename = "type")]
    pub r#type: EmailType,
    #[serde(
        rename = "openedAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub opened_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "clickedAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub clicked_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "unsubscribedAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub unsubscribed_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "createdAt",
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub contact: BroadcastEmailContact,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastCostEstimate {
    #[serde(rename = "estimatedCost")]
    pub estimated_cost: String,
    #[serde(rename = "emailPrice")]
    pub email_price: String,
    #[serde(rename = "recipientCount", default)]
    pub recipient_count: i64,
    #[serde(rename = "currentBalance")]
    pub current_balance: String,
    #[serde(rename = "hasSufficientBalance", default)]
    pub has_sufficient_balance: bool,
    pub shortfall: String,
    #[serde(rename = "availableFreeEmailsCount", default)]
    pub available_free_emails_count: i64,
    #[serde(rename = "freeEmailsCount", default)]
    pub free_emails_count: i64,
    #[serde(rename = "paidEmailsCount", default)]
    pub paid_emails_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "targetType", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BroadcastRecipientEstimateRequest {
    All {
        #[serde(
            rename = "audienceId",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        audience_id: Option<String>,
        #[serde(rename = "topicId", default, skip_serializing_if = "Option::is_none")]
        topic_id: Option<String>,
        #[serde(rename = "segmentId", default, skip_serializing_if = "Option::is_none")]
        segment_id: Option<String>,
    },
    Audience {
        #[serde(rename = "audienceId")]
        audience_id: String,
        #[serde(rename = "topicId", default, skip_serializing_if = "Option::is_none")]
        topic_id: Option<String>,
        #[serde(rename = "segmentId", default, skip_serializing_if = "Option::is_none")]
        segment_id: Option<String>,
    },
    Topic {
        #[serde(rename = "topicId")]
        topic_id: String,
        #[serde(
            rename = "audienceId",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        audience_id: Option<String>,
        #[serde(rename = "segmentId", default, skip_serializing_if = "Option::is_none")]
        segment_id: Option<String>,
    },
    Segment {
        #[serde(rename = "segmentId")]
        segment_id: String,
        #[serde(
            rename = "audienceId",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        audience_id: Option<String>,
        #[serde(rename = "topicId", default, skip_serializing_if = "Option::is_none")]
        topic_id: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastRecipientEstimate {
    #[serde(rename = "recipientCount")]
    pub recipient_count: i64,
}
