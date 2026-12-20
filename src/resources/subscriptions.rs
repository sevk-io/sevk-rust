use crate::client::Client;
use crate::error::Error;
use crate::types::{SubscribeRequest, SubscribeResponse, UnsubscribeRequest, UnsubscribeResponse};

pub struct Subscriptions<'a> {
    client: &'a Client,
}

impl<'a> Subscriptions<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Subscribes a contact, creating it if it does not exist.
    pub async fn subscribe(&self, data: SubscribeRequest) -> Result<SubscribeResponse, Error> {
        self.client
            .post(&["subscriptions", "subscribe"], &data)
            .await
    }

    /// Unsubscribes a contact from marketing email.
    pub async fn unsubscribe(
        &self,
        data: UnsubscribeRequest,
    ) -> Result<UnsubscribeResponse, Error> {
        self.client
            .post(&["subscriptions", "unsubscribe"], &data)
            .await
    }
}
