use serde::{Deserialize, Serialize};
use std::collections::HashMap;

mod recipe;
pub use recipe::{parse_workflow, workflow_order};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum WorkflowCondition {
    /// Logical AND: all must be true (vacuous truth: empty vec = true)
    All { all: Vec<WorkflowCondition> },
    /// Logical OR: at least one must be true (empty vec = false)
    Any { any: Vec<WorkflowCondition> },
    /// Logical NOT: inverts the condition
    Not { not: Box<WorkflowCondition> },
    /// Leaf inspection predicate (flat struct)
    Leaf(LeafCondition),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum NumericOp {
    Eq,
    Gt,
    Gte,
    Lt,
    Lte,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum NumericComparator {
    Between {
        between: [u64; 2],
    },
    Comparison {
        #[serde(default)]
        eq: Option<u64>,
        #[serde(default)]
        gt: Option<u64>,
        #[serde(default)]
        gte: Option<u64>,
        #[serde(default)]
        lt: Option<u64>,
        #[serde(default)]
        lte: Option<u64>,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LeafCondition {
    pub if_scanned: Option<bool>,
    pub if_page_count_gt: Option<u32>,
    pub comparator: Option<PageCountComparator>,
    pub value: Option<u32>,

    pub text_contains: Option<String>,
    pub has_form_fields: Option<bool>,
    pub is_signed: Option<bool>,
    pub is_encrypted: Option<bool>,
    pub file_size_bytes: Option<NumericComparator>,
}

impl Default for WorkflowCondition {
    fn default() -> Self {
        WorkflowCondition::Leaf(LeafCondition::default())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum PageCountComparator {
    Greater,
    GreaterOrEqual,
    Equal,
    Less,
    LessOrEqual,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum OnNoMatch {
    #[default]
    Skip,
    ArchiveOriginal,
    Error,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WorkflowStep {
    #[serde(default)]
    pub id: String,
    #[serde(
        rename = "operationId",
        alias = "operation_id",
        alias = "op",
        alias = "tool"
    )]
    pub operation_id: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub params: HashMap<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<WorkflowCondition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub on_no_match: OnNoMatch,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SavedWorkflow {
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(alias = "stage", alias = "step")]
    pub steps: Vec<WorkflowStep>,
    #[serde(default = "recipe_version")]
    pub version: String,
    #[serde(default, rename = "updatedAt", alias = "updated_at")]
    pub updated_at: String,
    #[serde(default, rename = "isPreset", alias = "is_preset")]
    pub is_preset: bool,
    #[serde(default, rename = "teamId", alias = "team_id")]
    pub team_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowExecutionReport {
    pub workflow_id: String,
    pub workflow_name: String,
    pub steps_total: usize,
    pub steps_completed: usize,
    pub output_bytes_len: usize,
    pub duration_ms: u64,
    #[serde(default)]
    pub steps_skipped: usize,
    #[serde(default)]
    pub archived_original: bool,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub stages: Vec<WorkflowStageReport>,
}

fn recipe_version() -> String {
    "1".into()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowStageStatus {
    Completed,
    Skipped,
    Failed,
    NotRun,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkflowStageReport {
    pub id: String,
    pub operation_id: String,
    pub status: WorkflowStageStatus,
    pub reason: Option<String>,
    pub duration_ms: u64,
}

pub fn get_default_presets() -> Vec<SavedWorkflow> {
    vec![
        SavedWorkflow {
            id: "preset-legal-discovery".to_string(),
            name: "Legal Discovery Prep".to_string(),
            description: Some(
                "Applies Bates numbering, confidential watermark, and web linearization."
                    .to_string(),
            ),
            steps: vec![
                WorkflowStep {
                    id: "step-1".to_string(),
                    operation_id: "pdf_bates".to_string(),
                    label: Some("Bates Numbering".to_string()),
                    icon: None,
                    params: HashMap::from([
                        ("prefix".to_string(), serde_json::json!("CONFIDENTIAL-")),
                        ("start".to_string(), serde_json::json!(1)),
                    ]),
                    ..Default::default()
                },
                WorkflowStep {
                    id: "step-2".to_string(),
                    operation_id: "pdf_watermark".to_string(),
                    label: Some("Watermark".to_string()),
                    icon: None,
                    params: HashMap::from([(
                        "text".to_string(),
                        serde_json::json!("CONFIDENTIAL"),
                    )]),
                    ..Default::default()
                },
                WorkflowStep {
                    id: "step-3".to_string(),
                    operation_id: "pdf_linearize".to_string(),
                    label: Some("Linearize".to_string()),
                    icon: None,
                    params: HashMap::new(),
                    ..Default::default()
                },
            ],
            version: recipe_version(),
            updated_at: "2025-01-01T00:00:00Z".to_string(),
            is_preset: true,
            team_id: None,
        },
        SavedWorkflow {
            id: "preset-clean-scan".to_string(),
            name: "Clean & Optimize Scan".to_string(),
            description: Some(
                "Removes blank pages, adds page numbers, and compresses file size.".to_string(),
            ),
            steps: vec![
                WorkflowStep {
                    id: "step-1".to_string(),
                    operation_id: "pdf_remove_blank".to_string(),
                    label: Some("Remove Blank Pages".to_string()),
                    icon: None,
                    params: HashMap::new(),
                    ..Default::default()
                },
                WorkflowStep {
                    id: "step-2".to_string(),
                    operation_id: "pdf_page_numbers".to_string(),
                    label: Some("Page Numbers".to_string()),
                    icon: None,
                    params: HashMap::from([(
                        "position".to_string(),
                        serde_json::json!("bottom-right"),
                    )]),
                    ..Default::default()
                },
                WorkflowStep {
                    id: "step-3".to_string(),
                    operation_id: "pdf_compress".to_string(),
                    label: Some("Compress".to_string()),
                    icon: None,
                    params: HashMap::from([("quality".to_string(), serde_json::json!(75))]),
                    ..Default::default()
                },
            ],
            version: recipe_version(),
            updated_at: "2025-01-01T00:00:00Z".to_string(),
            is_preset: true,
            team_id: None,
        },
        SavedWorkflow {
            id: "preset-redact-protect".to_string(),
            name: "Redact & Secure Document".to_string(),
            description: Some(
                "Redacts sensitive content, flattens annotations, and encrypts PDF.".to_string(),
            ),
            steps: vec![
                WorkflowStep {
                    id: "step-1".to_string(),
                    operation_id: "pdf_redact".to_string(),
                    label: Some("Redact Content".to_string()),
                    icon: None,
                    params: HashMap::new(),
                    ..Default::default()
                },
                WorkflowStep {
                    id: "step-2".to_string(),
                    operation_id: "pdf_flatten".to_string(),
                    label: Some("Flatten Annotations".to_string()),
                    icon: None,
                    params: HashMap::new(),
                    ..Default::default()
                },
                WorkflowStep {
                    id: "step-3".to_string(),
                    operation_id: "pdf_encrypt".to_string(),
                    label: Some("Encrypt".to_string()),
                    icon: None,
                    params: HashMap::new(),
                    ..Default::default()
                },
            ],
            version: recipe_version(),
            updated_at: "2025-01-01T00:00:00Z".to_string(),
            is_preset: true,
            team_id: None,
        },
    ]
}

pub fn get_preset_by_id(id: &str) -> Option<SavedWorkflow> {
    let presets = get_default_presets();
    presets.into_iter().find(|p| {
        p.id == id
            || p.id.strip_prefix("preset-").unwrap_or(&p.id) == id
            || format!("preset-{}", id) == p.id
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_default_presets() {
        let presets = get_default_presets();
        assert_eq!(presets.len(), 3);
        assert_eq!(presets[0].id, "preset-legal-discovery");
        assert_eq!(presets[1].id, "preset-clean-scan");
        assert_eq!(presets[2].id, "preset-redact-protect");
    }

    #[test]
    fn test_get_preset_by_id() {
        assert!(get_preset_by_id("preset-legal-discovery").is_some());
        assert!(get_preset_by_id("legal-discovery").is_some());
        assert!(get_preset_by_id("preset-clean-scan").is_some());
        assert!(get_preset_by_id("clean-scan").is_some());
        assert!(get_preset_by_id("preset-redact-protect").is_some());
        assert!(get_preset_by_id("redact-protect").is_some());
        assert!(get_preset_by_id("non-existent").is_none());
    }

    #[test]
    fn test_serde_saved_workflow() {
        let preset = get_preset_by_id("legal-discovery").unwrap();
        let json_str = serde_json::to_string(&preset).unwrap();
        let deserialized: SavedWorkflow = serde_json::from_str(&json_str).unwrap();
        assert_eq!(preset, deserialized);
    }
}
