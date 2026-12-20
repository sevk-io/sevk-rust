use crate::client::Client;
use crate::error::Error;
use crate::types::{ActivityItem, ActivityListParams, ActivityStats, PaginatedList};

pub struct Activity<'a> {
    client: &'a Client,
}

impl<'a> Activity<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Lists activity.
    pub async fn list(
        &self,
        params: Option<ActivityListParams>,
    ) -> Result<PaginatedList<ActivityItem>, Error> {
        let params = params.unwrap_or_default();

        let query_params = params.to_query_params();

        self.client
            .get_with_params(&["activity"], &query_params)
            .await
    }

    /// Gets email totals and rates for the project.
    pub async fn stats(&self) -> Result<ActivityStats, Error> {
        self.client.get(&["activity", "stats"]).await
    }
}
