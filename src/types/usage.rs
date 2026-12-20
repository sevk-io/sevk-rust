use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FreeAllowance {
    #[serde(default)]
    pub used: i64,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub remaining: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InboundUsage {
    #[serde(rename = "emailsCount", default)]
    pub emails_count: i64,
    #[serde(rename = "monthlyEmailLimit", default)]
    pub monthly_email_limit: Option<i64>,
    #[serde(rename = "monthlyEmailsUsed", default)]
    pub monthly_emails_used: i64,
    #[serde(rename = "monthlyRemaining", default)]
    pub monthly_remaining: Option<i64>,
    #[serde(rename = "freeEmails", default)]
    pub free_emails: FreeAllowance,
    #[serde(
        rename = "resetAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub reset_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "pausedAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub paused_at: Option<DateTime<Utc>>,
    #[serde(rename = "pausedReason", default)]
    pub paused_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OutboundUsage {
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
    #[serde(rename = "monthlyRemaining", default)]
    pub monthly_remaining: Option<i64>,
    #[serde(rename = "rateLimit", default)]
    pub rate_limit: Option<i64>,
    #[serde(rename = "freeEmails", default)]
    pub free_emails: FreeAllowance,
    #[serde(
        rename = "resetAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub reset_at: Option<DateTime<Utc>>,
    #[serde(
        rename = "pausedAt",
        default,
        serialize_with = "super::timestamp::serialize_option"
    )]
    pub paused_at: Option<DateTime<Utc>>,
    #[serde(rename = "pausedReason", default)]
    pub paused_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AutomationUsage {
    #[serde(rename = "activeWorkflowCount", default)]
    pub active_workflow_count: i64,
    #[serde(rename = "activeWorkflowLimit", default)]
    pub active_workflow_limit: Option<i64>,
    #[serde(rename = "workflowStepLimit", default)]
    pub workflow_step_limit: i64,
    #[serde(rename = "monthlyEmailLimit", default)]
    pub monthly_email_limit: Option<i64>,
    #[serde(rename = "monthlyEmailsUsed", default)]
    pub monthly_emails_used: i64,
    #[serde(rename = "freeRuns", default)]
    pub free_runs: FreeAllowance,
    #[serde(rename = "paidRunsUsed", default)]
    pub paid_runs_used: i64,
    #[serde(rename = "dailyEventLimit", default)]
    pub daily_event_limit: Option<i64>,
    #[serde(rename = "dailyEventsUsed", default)]
    pub daily_events_used: Option<i64>,
    #[serde(rename = "contactDailyEmailLimit", default)]
    pub contact_daily_email_limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectUsage {
    #[serde(rename = "projectId")]
    pub project_id: String,
    #[serde(rename = "projectName")]
    pub project_name: String,
    #[serde(rename = "audienceLimit", default)]
    pub audience_limit: Option<i64>,
    #[serde(rename = "contactLimit", default)]
    pub contact_limit: Option<i64>,
    #[serde(rename = "broadcastLimit", default)]
    pub broadcast_limit: Option<i64>,
    #[serde(rename = "domainLimit", default)]
    pub domain_limit: Option<i64>,
    #[serde(rename = "webhookLimit", default)]
    pub webhook_limit: Option<i64>,
    #[serde(rename = "storageLimit", default)]
    pub storage_limit: Option<String>,
    #[serde(rename = "storageUsed", default)]
    pub storage_used: String,
    #[serde(rename = "audiencesCount", default)]
    pub audiences_count: i64,
    #[serde(rename = "contactsCount", default)]
    pub contacts_count: i64,
    #[serde(rename = "broadcastsCount", default)]
    pub broadcasts_count: i64,
    #[serde(rename = "monthlyBroadcastsUsed", default)]
    pub monthly_broadcasts_used: i64,
    #[serde(rename = "domainsCount", default)]
    pub domains_count: i64,
    #[serde(rename = "webhooksCount", default)]
    pub webhooks_count: i64,
    #[serde(rename = "inboundEmailsCount", default)]
    pub inbound_emails_count: i64,
    #[serde(default)]
    pub inbound: InboundUsage,
    #[serde(default)]
    pub outbound: OutboundUsage,
    #[serde(default)]
    pub automation: AutomationUsage,
}
