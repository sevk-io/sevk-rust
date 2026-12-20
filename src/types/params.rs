use super::{BroadcastLifecycleStatus, WorkflowExecutionStatus, WorkflowStatus};

pub(super) fn pagination_query(
    page: Option<i64>,
    limit: Option<i64>,
    after: Option<&str>,
    before: Option<&str>,
) -> Vec<(&'static str, String)> {
    let mut params = Vec::new();
    if let Some(page) = page {
        params.push(("page", page.to_string()));
    }
    if let Some(limit) = limit {
        params.push(("limit", limit.to_string()));
    }
    if let Some(after) = after {
        params.push(("after", after.to_owned()));
    }
    if let Some(before) = before {
        params.push(("before", before.to_owned()));
    }
    params
}

pub(super) fn search_query(
    page: Option<i64>,
    limit: Option<i64>,
    after: Option<&str>,
    before: Option<&str>,
    search: Option<&str>,
) -> Vec<(&'static str, String)> {
    let mut params = pagination_query(page, limit, after, before);
    if let Some(search) = search {
        params.push(("search", search.to_owned()));
    }
    params
}

#[derive(Debug, Clone, Default)]
pub struct ListParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub search: Option<String>,
}

impl ListParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        search_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
            self.search.as_deref(),
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct PaginationParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
}

impl PaginationParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        pagination_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct AudienceScopedListParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub search: Option<String>,
    pub audience_id: Option<String>,
}

impl AudienceScopedListParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        let mut params = search_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
            self.search.as_deref(),
        );
        if let Some(ref audience_id) = self.audience_id {
            params.push(("audienceId", audience_id.clone()));
        }
        params
    }
}

#[derive(Debug, Clone, Default)]
pub struct ListTopicContactsParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub search: Option<String>,
    pub subscribed: Option<bool>,
}

impl ListTopicContactsParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        let mut params = search_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
            self.search.as_deref(),
        );
        if let Some(subscribed) = self.subscribed {
            params.push(("subscribed", subscribed.to_string()));
        }
        params
    }
}

#[derive(Debug, Clone, Default)]
pub struct ListContactActivityParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl ListContactActivityParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        let mut params = pagination_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
        );
        if let Some(ref from) = self.from {
            params.push(("from", from.clone()));
        }
        if let Some(ref to) = self.to {
            params.push(("to", to.clone()));
        }
        params
    }
}

#[derive(Debug, Clone, Default)]
pub struct ListBroadcastsParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub search: Option<String>,
    pub status: Option<BroadcastLifecycleStatus>,
}

impl ListBroadcastsParams {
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
        params
    }
}

#[derive(Debug, Clone, Default)]
pub struct ListAudienceContactsParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub search: Option<String>,
    pub subscribed: Option<bool>,
    pub exclude_topic_id: Option<String>,
}

impl ListAudienceContactsParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        let mut params = search_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
            self.search.as_deref(),
        );
        if let Some(subscribed) = self.subscribed {
            params.push(("subscribed", subscribed.to_string()));
        }
        if let Some(ref topic_id) = self.exclude_topic_id {
            params.push(("excludeTopicId", topic_id.clone()));
        }
        params
    }
}

#[derive(Debug, Clone, Default)]
pub struct ListContactsParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub search: Option<String>,
    pub external_id: Option<String>,
    pub exclude_audience_id: Option<String>,
    pub subscribed: Option<bool>,
}

impl ListContactsParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        let mut params = search_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
            self.search.as_deref(),
        );
        if let Some(ref external_id) = self.external_id {
            params.push(("externalId", external_id.clone()));
        }
        if let Some(ref exclude_audience_id) = self.exclude_audience_id {
            params.push(("excludeAudienceId", exclude_audience_id.clone()));
        }
        if let Some(subscribed) = self.subscribed {
            params.push(("subscribed", subscribed.to_string()));
        }
        params
    }
}

#[derive(Debug, Clone, Default)]
pub struct DomainListParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub verified: Option<bool>,
}

impl DomainListParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        let mut params = pagination_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
        );
        if let Some(verified) = self.verified {
            params.push(("verified", verified.to_string()));
        }
        params
    }
}

fn event_filter_query(
    page: Option<i64>,
    limit: Option<i64>,
    after: Option<&str>,
    before: Option<&str>,
    name: Option<&str>,
    from: Option<&str>,
    to: Option<&str>,
) -> Vec<(&'static str, String)> {
    let mut params = pagination_query(page, limit, after, before);
    for (key, value) in [("name", name), ("from", from), ("to", to)] {
        if let Some(value) = value {
            params.push((key, value.to_owned()));
        }
    }
    params
}

#[derive(Debug, Clone, Default)]
pub struct ListContactEventsParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub name: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl ListContactEventsParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        event_filter_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
            self.name.as_deref(),
            self.from.as_deref(),
            self.to.as_deref(),
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct ListEventsParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub name: Option<String>,
    pub contact_id: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl ListEventsParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        let mut params = event_filter_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
            self.name.as_deref(),
            self.from.as_deref(),
            self.to.as_deref(),
        );
        if let Some(ref contact_id) = self.contact_id {
            params.push(("contactId", contact_id.clone()));
        }
        params
    }
}

#[derive(Debug, Clone, Default)]
pub struct ListWorkflowsParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub search: Option<String>,
    pub status: Option<WorkflowStatus>,
}

impl ListWorkflowsParams {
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
        params
    }
}

#[derive(Debug, Clone, Default)]
pub struct ListWorkflowExecutionsParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub status: Option<WorkflowExecutionStatus>,
}

impl ListWorkflowExecutionsParams {
    pub fn to_query_params(&self) -> Vec<(&str, String)> {
        let mut params = pagination_query(
            self.page,
            self.limit,
            self.after.as_deref(),
            self.before.as_deref(),
        );
        if let Some(ref status) = self.status {
            params.push(("status", status.as_str().to_string()));
        }
        params
    }
}
