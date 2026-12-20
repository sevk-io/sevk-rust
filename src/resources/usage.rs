use crate::client::Client;
use crate::error::Error;
use crate::types::ProjectUsage;

pub struct Usage<'a> {
    client: &'a Client,
}

impl<'a> Usage<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Gets the usage and limits of the project.
    pub async fn get(&self) -> Result<ProjectUsage, Error> {
        self.client.get(&["usage"]).await
    }
}
