use super::super::{BroadcastTargetType, ContentStyle};
use super::{AbTestConfigInput, VariantInput};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateBroadcastRequest {
    pub name: String,
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<ContentStyle>,
    #[serde(rename = "targetType", skip_serializing_if = "Option::is_none")]
    pub target_type: Option<BroadcastTargetType>,
    #[serde(rename = "audienceId", skip_serializing_if = "Option::is_none")]
    pub audience_id: Option<String>,
    #[serde(rename = "topicId", skip_serializing_if = "Option::is_none")]
    pub topic_id: Option<String>,
    #[serde(rename = "segmentId", skip_serializing_if = "Option::is_none")]
    pub segment_id: Option<String>,
    #[serde(rename = "senderName")]
    pub sender_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(rename = "replyTo", skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    #[serde(rename = "replyToInbound", skip_serializing_if = "Option::is_none")]
    pub reply_to_inbound: Option<bool>,
    #[serde(rename = "domainId")]
    pub domain_id: String,
    #[serde(rename = "scheduledAt", skip_serializing_if = "Option::is_none")]
    pub scheduled_at: Option<String>,
    #[serde(
        rename = "includeListUnsubscribeHeader",
        skip_serializing_if = "Option::is_none"
    )]
    pub include_list_unsubscribe_header: Option<bool>,
    #[serde(rename = "openTracking", skip_serializing_if = "Option::is_none")]
    pub open_tracking: Option<bool>,
    #[serde(rename = "clickTracking", skip_serializing_if = "Option::is_none")]
    pub click_tracking: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<VariantInput>>,
    #[serde(rename = "abTest", default, skip_serializing_if = "Option::is_none")]
    pub ab_test: Option<AbTestConfigInput>,
}

impl CreateBroadcastRequest {
    pub fn new(
        name: impl Into<String>,
        subject: impl Into<String>,
        sender_name: impl Into<String>,
        domain_id: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            subject: subject.into(),
            body: None,
            style: None,
            target_type: None,
            audience_id: None,
            topic_id: None,
            segment_id: None,
            sender_name: sender_name.into(),
            email: None,
            reply_to: None,
            reply_to_inbound: None,
            domain_id: domain_id.into(),
            scheduled_at: None,
            include_list_unsubscribe_header: None,
            open_tracking: None,
            click_tracking: None,
            variants: None,
            ab_test: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateBroadcastRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<ContentStyle>,
    #[serde(rename = "targetType", skip_serializing_if = "Option::is_none")]
    pub target_type: Option<BroadcastTargetType>,
    #[serde(
        rename = "audienceId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub audience_id: Option<Option<String>>,
    #[serde(rename = "topicId", default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub topic_id: Option<Option<String>>,
    #[serde(rename = "segmentId", default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub segment_id: Option<Option<String>>,
    #[serde(rename = "senderName", skip_serializing_if = "Option::is_none")]
    pub sender_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(rename = "replyTo", default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub reply_to: Option<Option<String>>,
    #[serde(rename = "replyToInbound", skip_serializing_if = "Option::is_none")]
    pub reply_to_inbound: Option<bool>,
    #[serde(rename = "domainId", skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<String>,
    #[serde(
        rename = "scheduledAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub scheduled_at: Option<Option<String>>,
    #[serde(
        rename = "includeListUnsubscribeHeader",
        skip_serializing_if = "Option::is_none"
    )]
    pub include_list_unsubscribe_header: Option<bool>,
    #[serde(
        rename = "openTracking",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub open_tracking: Option<Option<bool>>,
    #[serde(
        rename = "clickTracking",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub click_tracking: Option<Option<bool>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub variants: Option<Option<Vec<VariantInput>>>,
    #[serde(rename = "abTest", default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::super::patch::deserialize_present")]
    pub ab_test: Option<Option<AbTestConfigInput>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendTestRequest {
    pub emails: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SendTestResponse {
    #[serde(rename = "testEmailCount", default)]
    pub test_email_count: i64,
    #[serde(default)]
    pub message: String,
}
