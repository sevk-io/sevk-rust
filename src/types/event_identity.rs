use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EventIdentity {
    ContactId {
        #[serde(rename = "contactId")]
        contact_id: String,
    },
    Email {
        email: String,
        #[serde(rename = "externalId", skip_serializing_if = "Option::is_none")]
        external_id: Option<String>,
    },
    ExternalId {
        #[serde(rename = "externalId")]
        external_id: String,
    },
}

impl EventIdentity {
    /// Identifies the contact by id.
    pub fn by_contact_id(contact_id: impl Into<String>) -> Self {
        Self::ContactId {
            contact_id: contact_id.into(),
        }
    }

    /// Identifies the contact by email.
    pub fn by_email(email: impl Into<String>) -> Self {
        Self::Email {
            email: email.into(),
            external_id: None,
        }
    }

    /// Identifies the contact by external id.
    pub fn by_external_id(external_id: impl Into<String>) -> Self {
        Self::ExternalId {
            external_id: external_id.into(),
        }
    }
}
