use super::super::{
    AbTestMetric, AbTestStatus, BroadcastLifecycleStatus, BroadcastTargetType, ContentStyle,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::ops::Deref;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastBase {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub body: String,
    pub style: ContentStyle,
    pub status: BroadcastLifecycleStatus,
    #[serde(rename = "targetType")]
    pub target_type: BroadcastTargetType,
    #[serde(rename = "audienceId", default)]
    pub audience_id: Option<String>,
    #[serde(rename = "topicId", default)]
    pub topic_id: Option<String>,
    #[serde(rename = "segmentId", default)]
    pub segment_id: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(rename = "senderName", default)]
    pub sender_name: Option<String>,
    #[serde(rename = "replyTo", default)]
    pub reply_to: Option<String>,
    #[serde(rename = "replyToInbound")]
    pub reply_to_inbound: bool,
    #[serde(rename = "domainId", default)]
    pub domain_id: Option<String>,
    #[serde(
        rename = "scheduledAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub scheduled_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "sentAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub sent_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "completedAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub completed_at: Option<DateTime<Utc>>,
    #[serde(rename = "projectId", default)]
    pub project_id: String,
    #[serde(
        rename = "createdAt",
        default,
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub created_at: DateTime<Utc>,
    #[serde(
        rename = "updatedAt",
        default,
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub updated_at: DateTime<Utc>,
    #[serde(
        rename = "deliveredAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub delivered_at: Option<DateTime<Utc>>,
    #[serde(rename = "includeListUnsubscribeHeader")]
    pub include_list_unsubscribe_header: bool,
    #[serde(rename = "openTracking", default)]
    pub open_tracking: Option<bool>,
    #[serde(rename = "clickTracking", default)]
    pub click_tracking: Option<bool>,
    #[serde(default)]
    pub audience: Option<BroadcastAudienceRef>,
    #[serde(default)]
    pub topic: Option<BroadcastTopicRef>,
    #[serde(default)]
    pub segment: Option<BroadcastSegmentRef>,
    #[serde(default)]
    pub domain: Option<BroadcastDomainRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastCounts {
    #[serde(rename = "recipientCount", default)]
    pub recipient_count: i64,
    #[serde(rename = "sentCount", default)]
    pub sent_count: i64,
    #[serde(rename = "failedCount", default)]
    pub failed_count: i64,
    #[serde(rename = "deliveredCount", default)]
    pub delivered_count: i64,
    #[serde(rename = "openedCount", default)]
    pub opened_count: i64,
    #[serde(rename = "clickedCount", default)]
    pub clicked_count: i64,
    #[serde(rename = "bouncedCount", default)]
    pub bounced_count: i64,
    #[serde(rename = "complainedCount", default)]
    pub complained_count: i64,
    #[serde(rename = "unsubscribedCount", default)]
    pub unsubscribed_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastSummary {
    #[serde(flatten)]
    pub base: BroadcastBase,
    #[serde(flatten)]
    pub counts: BroadcastCounts,
    #[serde(rename = "estimatedCost")]
    pub estimated_cost: Option<String>,
    #[serde(rename = "actualCost")]
    pub actual_cost: Option<String>,
}

impl Deref for BroadcastSummary {
    type Target = BroadcastBase;
    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastWithVariants {
    #[serde(flatten)]
    pub base: BroadcastBase,
    pub variants: Vec<BroadcastVariant>,
    #[serde(rename = "abTest")]
    pub ab_test: Option<BroadcastAbTest>,
}

impl Deref for BroadcastWithVariants {
    type Target = BroadcastBase;
    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Broadcast {
    #[serde(flatten)]
    pub summary: BroadcastSummary,
    #[serde(default)]
    pub variants: Vec<BroadcastVariant>,
    #[serde(rename = "abTest")]
    pub ab_test: Option<BroadcastAbTest>,
}

impl Deref for Broadcast {
    type Target = BroadcastSummary;
    fn deref(&self) -> &Self::Target {
        &self.summary
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastAudienceRef {
    pub id: String,
    pub name: String,
    #[serde(rename = "contactsCount", default)]
    pub contacts_count: i64,
    #[serde(rename = "subscribedContactsCount", default)]
    pub subscribed_contacts_count: i64,
    #[serde(rename = "broadcastsCount", default)]
    pub broadcasts_count: i64,
    #[serde(rename = "topicsCount", default)]
    pub topics_count: i64,
    #[serde(rename = "segmentsCount", default)]
    pub segments_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastTopicRef {
    pub id: String,
    pub name: String,
    #[serde(rename = "contactsCount", default)]
    pub contacts_count: i64,
    #[serde(rename = "subscribedContactsCount", default)]
    pub subscribed_contacts_count: i64,
    #[serde(rename = "broadcastsCount", default)]
    pub broadcasts_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastSegmentRef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastDomainRef {
    pub id: String,
    pub domain: String,
    #[serde(rename = "senderName", default)]
    pub sender_name: Option<String>,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastVariant {
    pub id: String,
    #[serde(rename = "broadcastId", default)]
    pub broadcast_id: String,
    #[serde(
        rename = "createdAt",
        default,
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub created_at: DateTime<Utc>,
    #[serde(
        rename = "updatedAt",
        default,
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub updated_at: DateTime<Utc>,
    pub label: String,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(rename = "senderName", default)]
    pub sender_name: Option<String>,
    #[serde(flatten)]
    pub counts: BroadcastCounts,
    #[serde(rename = "isWinner", default)]
    pub is_winner: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastAbTest {
    pub id: String,
    #[serde(rename = "broadcastId", default)]
    pub broadcast_id: String,
    #[serde(
        rename = "createdAt",
        default,
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub created_at: DateTime<Utc>,
    #[serde(
        rename = "updatedAt",
        default,
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub updated_at: DateTime<Utc>,
    #[serde(rename = "testPercent")]
    pub test_percent: i32,
    #[serde(rename = "evalAfterMinutes")]
    pub eval_after_minutes: i32,
    #[serde(rename = "winnerMetric")]
    pub winner_metric: AbTestMetric,
    pub status: AbTestStatus,
    #[serde(
        rename = "scheduledEvalAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub scheduled_eval_at: Option<DateTime<Utc>>,
    #[serde(rename = "winnerVariantId", default)]
    pub winner_variant_id: Option<String>,
    #[serde(
        rename = "evaluatedAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub evaluated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveBroadcast {
    pub id: String,
    pub name: String,
    pub status: BroadcastLifecycleStatus,
    #[serde(rename = "sentCount")]
    pub sent_count: i64,
    #[serde(rename = "failedCount")]
    pub failed_count: i64,
    #[serde(rename = "recipientCount")]
    pub recipient_count: i64,
    #[serde(
        rename = "scheduledAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub scheduled_at: Option<DateTime<Utc>>,
    #[serde(rename = "abTest", default)]
    pub ab_test: Option<ActiveBroadcastAbTest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveBroadcastAbTest {
    pub status: AbTestStatus,
    #[serde(
        rename = "scheduledEvalAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub scheduled_eval_at: Option<DateTime<Utc>>,
    #[serde(rename = "testPercent")]
    pub test_percent: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VariantInput {
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(
        rename = "senderName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sender_name: Option<String>,
}

impl VariantInput {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            subject: None,
            body: None,
            sender_name: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbTestConfigInput {
    #[serde(rename = "testPercent")]
    pub test_percent: i32,
    #[serde(rename = "evalAfterMinutes")]
    pub eval_after_minutes: i32,
    #[serde(
        rename = "winnerMetric",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub winner_metric: Option<AbTestMetric>,
}
