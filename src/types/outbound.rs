use super::FreeAllowance;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboundQuota {
    #[serde(rename = "projectId")]
    pub project_id: String,
    #[serde(rename = "monthlyEmailLimit", default)]
    pub monthly_email_limit: Option<i64>,
    #[serde(rename = "adminMonthlyEmailLimit", default)]
    pub admin_monthly_email_limit: Option<i64>,
    #[serde(rename = "effectiveMonthlyEmailLimit", default)]
    pub effective_monthly_email_limit: Option<i64>,
    #[serde(rename = "monthlyEmailsUsed", default)]
    pub monthly_emails_used: i64,
    #[serde(rename = "limitEmailsUsed")]
    pub limit_emails_used: i64,
    #[serde(rename = "monthlyRemaining")]
    pub monthly_remaining: Option<i64>,
    #[serde(rename = "rateLimit", default)]
    pub rate_limit: Option<i64>,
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
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt", serialize_with = "super::timestamp::serialize")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateOutboundQuotaRequest {
    #[serde(rename = "monthlyEmailLimit")]
    pub monthly_email_limit: Option<i64>,
}
