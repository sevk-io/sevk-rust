use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowVariantStats {
    pub variant: String,
    pub metrics: HashMap<String, i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStepStats {
    #[serde(rename = "stepKey")]
    pub step_key: String,
    pub metrics: HashMap<String, i64>,
    pub variants: Vec<WorkflowVariantStats>,
    pub winner: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStats {
    #[serde(rename = "workflowId")]
    pub workflow_id: String,
    pub totals: HashMap<String, i64>,
    pub steps: Vec<WorkflowStepStats>,
}
