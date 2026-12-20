use super::params::search_query;
use super::{ActivityAction, ActivityType};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityItem {
    pub id: String,
    #[serde(rename = "eventType")]
    pub event_type: ActivityType,
    pub action: ActivityAction,
    pub description: Option<String>,
    #[serde(default)]
    pub contact: Option<ActivityContactRef>,
    #[serde(default)]
    pub email: Option<ActivityEmailRef>,
    #[serde(default)]
    pub broadcast: Option<ActivityBroadcastRef>,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(rename = "userAgent", default)]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub metadata: Option<serde_json::Map<String, serde_json::Value>>,
    #[serde(rename = "createdAt", serialize_with = "super::timestamp::serialize")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityContactRef {
    pub id: String,
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityEmailRef {
    pub id: String,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityBroadcastRef {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ActivityListParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub event_type: Option<ActivityType>,
    pub action: Option<Vec<ActivityAction>>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub search: Option<String>,
}

impl ActivityListParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        let mut params = search_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
            self.search.as_deref(),
        );
        if let Some(ref event_type) = self.event_type {
            params.push(("eventType", event_type.as_str().to_string()));
        }
        if let Some(ref action) = self.action {
            params.push((
                "action",
                action
                    .iter()
                    .map(ActivityAction::as_str)
                    .collect::<Vec<_>>()
                    .join(","),
            ));
        }
        if let Some(ref from) = self.from {
            params.push(("from", from.clone()));
        }
        if let Some(ref to) = self.to {
            params.push(("to", to.clone()));
        }
        params
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ActivityStatsRates {
    #[serde(default)]
    pub open: f64,
    #[serde(default)]
    pub click: f64,
    #[serde(default)]
    pub bounce: f64,
    #[serde(default)]
    pub delivery: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ActivityStats {
    #[serde(rename = "sentCount", default)]
    pub sent_count: i64,
    #[serde(rename = "deliveredCount", default)]
    pub delivered_count: i64,
    #[serde(rename = "openedCount", default)]
    pub opened_count: i64,
    #[serde(rename = "clickedCount", default)]
    pub clicked_count: i64,
    #[serde(rename = "bouncedCount", default)]
    pub bounced_count: i64,
    #[serde(rename = "marketingCount", default)]
    pub marketing_count: i64,
    #[serde(rename = "transactionalCount", default)]
    pub transactional_count: i64,
    #[serde(default)]
    pub rates: ActivityStatsRates,
}
