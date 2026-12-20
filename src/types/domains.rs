use super::{DnsRecordType, PaginatedList, TlsPolicy};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::ops::Deref;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainSummary {
    #[serde(rename = "inboundPrefix")]
    pub inbound_prefix: String,
    pub id: String,
    #[serde(rename = "projectId")]
    pub project_id: String,
    pub domain: String,
    pub email: String,
    #[serde(default, rename = "senderName")]
    pub sender_name: Option<String>,
    pub region: String,
    pub verified: bool,
    #[serde(rename = "clickTracking")]
    pub click_tracking: bool,
    #[serde(rename = "openTracking")]
    pub open_tracking: bool,
    #[serde(rename = "tlsPolicy")]
    pub tls_policy: TlsPolicy,
    #[serde(rename = "inboundEnabled")]
    pub inbound_enabled: bool,
    #[serde(rename = "inboundVerified")]
    pub inbound_verified: bool,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt", serialize_with = "super::timestamp::serialize")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainRead {
    #[serde(flatten)]
    pub summary: DomainSummary,
    #[serde(
        rename = "verificationToken",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub verification_token: Option<String>,
    #[serde(
        rename = "dkimTokens",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub dkim_tokens: Option<Vec<String>>,
    #[serde(
        rename = "dnsRecords",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub dns_records: Option<Vec<DnsRecord>>,
}

impl Deref for DomainRead {
    type Target = DomainSummary;
    fn deref(&self) -> &Self::Target {
        &self.summary
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundMxRecord {
    pub exchange: String,
    pub priority: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InboundVerifyResult {
    #[serde(flatten)]
    pub domain: DomainRead,
    #[serde(rename = "inboundMxResolved", default)]
    pub inbound_mx_resolved: Vec<InboundMxRecord>,
    #[serde(rename = "inboundExpectedTarget", default)]
    pub inbound_expected_target: String,
}

impl Deref for InboundVerifyResult {
    type Target = DomainRead;
    fn deref(&self) -> &Self::Target {
        &self.domain
    }
}

pub type DomainsListResponse = PaginatedList<DomainSummary>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateDomainRequest {
    pub domain: String,
    pub email: String,
    #[serde(rename = "senderName", skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

impl CreateDomainRequest {
    pub fn new(domain: impl Into<String>, email: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
            email: email.into(),
            sender_name: None,
            region: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsRecord {
    #[serde(rename = "type")]
    pub record_type: DnsRecordType,
    pub name: String,
    pub fqdn: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsRecordsResponse {
    pub items: Vec<DnsRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateDomainRequest {
    #[serde(rename = "inboundPrefix", skip_serializing_if = "Option::is_none")]
    pub inbound_prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(rename = "senderName", skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    #[serde(rename = "clickTracking", skip_serializing_if = "Option::is_none")]
    pub click_tracking: Option<bool>,
    #[serde(rename = "openTracking", skip_serializing_if = "Option::is_none")]
    pub open_tracking: Option<bool>,
    #[serde(rename = "tlsPolicy", skip_serializing_if = "Option::is_none")]
    pub tls_policy: Option<TlsPolicy>,
    #[serde(rename = "inboundEnabled", skip_serializing_if = "Option::is_none")]
    pub inbound_enabled: Option<bool>,
}
