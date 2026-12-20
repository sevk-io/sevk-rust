use super::super::{BroadcastLifecycleStatus, BroadcastStatusWarningType};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BroadcastAnalyticsRates {
    #[serde(default)]
    pub delivery: f64,
    #[serde(default)]
    pub open: f64,
    #[serde(default)]
    pub click: f64,
    #[serde(default)]
    pub bounce: f64,
    #[serde(default)]
    pub unsubscribe: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BroadcastAnalytics {
    #[serde(rename = "attemptedCount", default)]
    pub attempted_count: i64,
    #[serde(rename = "sentCount", default)]
    pub sent_count: i64,
    #[serde(rename = "deliveredCount", default)]
    pub delivered_count: i64,
    #[serde(rename = "openedCount", default)]
    pub opened_count: i64,
    #[serde(rename = "clickedCount", default)]
    pub clicked_count: i64,
    #[serde(rename = "clickCount", default)]
    pub click_count: i64,
    #[serde(rename = "bouncedCount", default)]
    pub bounced_count: i64,
    #[serde(rename = "failedCount", default)]
    pub failed_count: i64,
    #[serde(rename = "unsubscribedCount", default)]
    pub unsubscribed_count: i64,
    #[serde(default)]
    pub rates: BroadcastAnalyticsRates,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BroadcastStatusWarning {
    #[serde(rename = "type", default)]
    pub warning_type: BroadcastStatusWarningType,
    #[serde(default)]
    pub message: String,
    #[serde(rename = "failedCount", default)]
    pub failed_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BroadcastStatusProgress {
    #[serde(default)]
    pub percentage: i64,
    #[serde(rename = "sentCount", default)]
    pub sent_count: i64,
    #[serde(rename = "recipientCount", default)]
    pub recipient_count: i64,
    #[serde(rename = "pendingCount", default)]
    pub pending_count: i64,
    #[serde(rename = "estimatedTimeRemainingMs", default)]
    pub estimated_time_remaining_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BroadcastStatusSchedule {
    #[serde(
        rename = "scheduledAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub scheduled_at: Option<DateTime<Utc>>,
    #[serde(rename = "timeUntilSendMs", default)]
    pub time_until_send_ms: i64,
    #[serde(rename = "isPastDue", default)]
    pub is_past_due: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BroadcastStatusCompletion {
    #[serde(
        rename = "completedAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub completed_at: Option<DateTime<Utc>>,
    #[serde(rename = "sentCount", default)]
    pub sent_count: i64,
    #[serde(rename = "successRate", default)]
    pub success_rate: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastStatus {
    pub id: String,
    pub name: String,
    pub status: BroadcastLifecycleStatus,
    #[serde(rename = "recipientCount", default)]
    pub recipient_count: i64,
    #[serde(rename = "sentCount", default)]
    pub sent_count: i64,
    #[serde(rename = "failedCount", default)]
    pub failed_count: i64,
    #[serde(rename = "pendingCount", default)]
    pub pending_count: i64,
    #[serde(
        rename = "createdAt",
        serialize_with = "super::super::timestamp::serialize"
    )]
    pub created_at: DateTime<Utc>,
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
    #[serde(
        rename = "scheduledAt",
        default,
        serialize_with = "super::super::timestamp::serialize_option"
    )]
    pub scheduled_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    #[serde(rename = "stepLabel", default, skip_serializing_if = "Option::is_none")]
    pub step_label: Option<String>,
    #[serde(rename = "stepIndex", default, skip_serializing_if = "Option::is_none")]
    pub step_index: Option<i64>,
    #[serde(rename = "stepCount", default, skip_serializing_if = "Option::is_none")]
    pub step_count: Option<i64>,
    #[serde(
        rename = "stepProgress",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub step_progress: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<BroadcastStatusWarning>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<BroadcastStatusProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<BroadcastStatusSchedule>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion: Option<BroadcastStatusCompletion>,
}
