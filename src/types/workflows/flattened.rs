use super::{WorkflowDetail, WorkflowExecutionDetail, WorkflowSummary};
use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

fn field<T: DeserializeOwned, E: Error>(
    fields: &mut Map<String, Value>,
    name: &'static str,
) -> Result<T, E> {
    let value = fields.remove(name).ok_or_else(|| E::missing_field(name))?;

    T::deserialize(value).map_err(E::custom)
}

fn optional_field<T: DeserializeOwned, E: Error>(
    fields: &mut Map<String, Value>,
    name: &str,
) -> Result<Option<T>, E> {
    match fields.remove(name) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => T::deserialize(value).map(Some).map_err(E::custom),
    }
}

fn remaining<T: DeserializeOwned, E: Error>(fields: Map<String, Value>) -> Result<T, E> {
    T::deserialize(Value::Object(fields)).map_err(E::custom)
}

impl<'de> Deserialize<'de> for WorkflowExecutionDetail {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut fields = Map::deserialize(deserializer)?;
        let steps = field(&mut fields, "steps")?;

        Ok(Self {
            execution: remaining(fields)?,
            steps,
        })
    }
}

impl<'de> Deserialize<'de> for WorkflowSummary {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut fields = Map::deserialize(deserializer)?;
        let blocked_execution_count = field(&mut fields, "blockedExecutionCount")?;
        let published_email_type = optional_field(&mut fields, "publishedEmailType")?;

        Ok(Self {
            workflow: remaining(fields)?,
            blocked_execution_count,
            published_email_type,
        })
    }
}

impl<'de> Deserialize<'de> for WorkflowDetail {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut fields = Map::deserialize(deserializer)?;
        let has_unpublished_changes = field(&mut fields, "hasUnpublishedChanges")?;
        let published_version = optional_field(&mut fields, "publishedVersion")?;

        Ok(Self {
            summary: remaining(fields)?,
            has_unpublished_changes,
            published_version,
        })
    }
}
