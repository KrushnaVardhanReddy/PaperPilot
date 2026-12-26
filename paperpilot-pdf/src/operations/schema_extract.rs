use crate::operations::extract_text::run_extract_text_bytes;
use paperpilot_core::error::{OperationResult, PdfError};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Options controlling deterministic schema-guided JSON extraction.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaExtractOptions {
    /// When true, return an error if any `required` field cannot be extracted.
    pub strict_required: bool,
}

impl Default for SchemaExtractOptions {
    fn default() -> Self {
        Self {
            strict_required: true,
        }
    }
}

/// Result of schema-guided JSON extraction.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaExtractResult {
    /// Extracted JSON object conforming to the provided schema.
    pub data: Value,
    /// Non-fatal extraction warnings (e.g., optional fields not found).
    pub warnings: Vec<String>,
}

/// Extract structured JSON conforming to `schema` from plain text or Markdown.
pub fn schema_extract(
    text: &str,
    schema: &Value,
    options: &SchemaExtractOptions,
) -> OperationResult<SchemaExtractResult> {
    let mut warnings = Vec::new();
    let data = extract_object(text, schema, options, &mut warnings, "")?;
    Ok(SchemaExtractResult { data, warnings })
}

/// Extract structured JSON conforming to `schema` directly from PDF bytes.
pub fn schema_extract_pdf_bytes(
    input_bytes: &[u8],
    schema: &Value,
    options: &SchemaExtractOptions,
) -> OperationResult<SchemaExtractResult> {
    let pages = run_extract_text_bytes(input_bytes, None)?;
    let combined = pages.join("\n\n");
    schema_extract(&combined, schema, options)
}

fn validate_object_schema<'a>(schema: &'a Value, path: &str) -> OperationResult<&'a Map<String, Value>> {
    let obj = schema.as_object().ok_or_else(|| {
        PdfError::InvalidInput(format!("Schema at '{path}' must be a JSON object"))
    })?;
    if let Some(ty) = obj.get("type").and_then(Value::as_str)
        && ty != "object"
    {
        return Err(PdfError::InvalidInput(format!(
            "Schema at '{path}' must have type 'object', got '{ty}'"
        )));
    }
    obj.get("properties")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            PdfError::InvalidInput(format!(
                "Schema at '{path}' must contain a 'properties' object"
            ))
        })
}

fn extract_object(
    text: &str,
    schema: &Value,
    options: &SchemaExtractOptions,
    warnings: &mut Vec<String>,
    prefix: &str,
) -> OperationResult<Value> {
    let properties = validate_object_schema(schema, if prefix.is_empty() { "$" } else { prefix })?;
    let required: Vec<&str> = schema
        .get("required")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();

    let mut out = Map::new();
    for (key, prop_schema) in properties {
        let field_path = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        let prop_type = prop_schema
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("string");

        let extracted = match prop_type {
            "object" => {
                let section = find_section_block(text, key).unwrap_or_else(|| text.to_owned());
                Some(extract_object(
                    &section,
                    prop_schema,
                    options,
                    warnings,
                    &field_path,
                )?)
            }
            "array" => extract_array_value(text, key, prop_schema),
            _ => find_scalar_value(text, key).and_then(|raw| coerce_scalar(&raw, prop_type)),
        };

        match extracted {
            Some(val) => {
                out.insert(key.clone(), val);
            }
            None => {
                if required.contains(&key.as_str()) {
                    if options.strict_required {
                        return Err(PdfError::InvalidInput(format!(
                            "Required field '{field_path}' could not be extracted"
                        )));
                    }
                    warnings.push(format!("Required field '{field_path}' was not found"));
                } else {
                    warnings.push(format!("Optional field '{field_path}' was not found"));
                }
            }
        }
    }

    Ok(Value::Object(out))
}

fn find_scalar_value(text: &str, key: &str) -> Option<String> {
    let key_lower = key.to_ascii_lowercase();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((lhs, rhs)) = trimmed.split_once(':').or_else(|| trimmed.split_once('=')) {
            let lhs_norm = lhs
                .trim()
                .trim_start_matches('#')
                .trim_matches('*')
                .trim()
                .to_ascii_lowercase();
            if lhs_norm == key_lower {
                let val = rhs.trim();
                if !val.is_empty() {
                    return Some(val.to_owned());
                }
            }
        }
    }
    None
}

fn find_section_block(text: &str, key: &str) -> Option<String> {
    let key_lower = key.to_ascii_lowercase();
    let lines: Vec<&str> = text.lines().collect();
    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let header_norm = trimmed
            .trim_start_matches('#')
            .trim_end_matches(':')
            .trim()
            .to_ascii_lowercase();
        if header_norm == key_lower {
            let mut block = Vec::new();
            for next in &lines[idx + 1..] {
                let next_trimmed = next.trim();
                if next_trimmed.is_empty() {
                    if !block.is_empty() {
                        break;
                    }
                    continue;
                }
                if !next.starts_with(' ')
                    && !next.starts_with('\t')
                    && !next_trimmed.starts_with('-')
                    && !next_trimmed.starts_with('*')
                {
                    break;
                }
                block.push(next_trimmed);
            }
            if !block.is_empty() {
                return Some(block.join("\n"));
            }
        }
    }
    None
}

fn extract_array_value(text: &str, key: &str, prop_schema: &Value) -> Option<Value> {
    let item_type = prop_schema
        .get("items")
        .and_then(|v| v.get("type"))
        .and_then(Value::as_str)
        .unwrap_or("string");

    if let Some(raw) = find_scalar_value(text, key) {
        let items: Vec<Value> = raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(|s| coerce_scalar(s, item_type))
            .collect();
        if !items.is_empty() {
            return Some(Value::Array(items));
        }
    }

    if let Some(block) = find_section_block(text, key) {
        let items: Vec<Value> = block
            .lines()
            .map(|l| l.trim().trim_start_matches('-').trim_start_matches('*').trim())
            .filter(|s| !s.is_empty())
            .filter_map(|s| coerce_scalar(s, item_type))
            .collect();
        if !items.is_empty() {
            return Some(Value::Array(items));
        }
    }

    None
}

fn coerce_scalar(raw: &str, prop_type: &str) -> Option<Value> {
    let trimmed = raw.trim();
    match prop_type {
        "string" => Some(Value::String(trimmed.to_owned())),
        "integer" => {
            let cleaned: String = trimmed
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == '-')
                .collect();
            cleaned.parse::<i64>().ok().map(|n| Value::Number(n.into()))
        }
        "number" => {
            let cleaned: String = trimmed
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
                .collect();
            cleaned
                .parse::<f64>()
                .ok()
                .and_then(serde_json::Number::from_f64)
                .map(Value::Number)
        }
        "boolean" => match trimmed.to_ascii_lowercase().as_str() {
            "true" | "yes" | "1" => Some(Value::Bool(true)),
            "false" | "no" | "0" => Some(Value::Bool(false)),
            _ => None,
        },
        _ => Some(Value::String(trimmed.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_schema_extract_basic_types_and_required() {
        let text = "\
Title: Quarterly Earnings Report
Year: 2025
Revenue: $1,250.50
Audited: true
";
        let schema = json!({
            "type": "object",
            "properties": {
                "title": { "type": "string" },
                "year": { "type": "integer" },
                "revenue": { "type": "number" },
                "audited": { "type": "boolean" }
            },
            "required": ["title", "year", "revenue", "audited"]
        });

        let res = schema_extract(text, &schema, &SchemaExtractOptions::default()).unwrap();
        assert_eq!(res.data["title"], "Quarterly Earnings Report");
        assert_eq!(res.data["year"], 2025);
        assert_eq!(res.data["revenue"], 1250.5);
        assert_eq!(res.data["audited"], true);
    }

    #[test]
    fn test_schema_extract_nested_object_and_array() {
        let text = "\
Author: Ada Lovelace
Tags: math, computing, analytical-engine
Metadata:
  Version: 2
  Draft: false
";
        let schema = json!({
            "type": "object",
            "properties": {
                "author": { "type": "string" },
                "tags": {
                    "type": "array",
                    "items": { "type": "string" }
                },
                "metadata": {
                    "type": "object",
                    "properties": {
                        "version": { "type": "integer" },
                        "draft": { "type": "boolean" }
                    },
                    "required": ["version"]
                }
            },
            "required": ["author", "tags", "metadata"]
        });

        let res = schema_extract(text, &schema, &SchemaExtractOptions::default()).unwrap();
        assert_eq!(res.data["author"], "Ada Lovelace");
        assert_eq!(
            res.data["tags"],
            json!(["math", "computing", "analytical-engine"])
        );
        assert_eq!(res.data["metadata"]["version"], 2);
        assert_eq!(res.data["metadata"]["draft"], false);
    }

    #[test]
    fn test_schema_extract_missing_required_field_errors_in_strict_mode() {
        let text = "Title: Only Title";
        let schema = json!({
            "type": "object",
            "properties": {
                "title": { "type": "string" },
                "author": { "type": "string" }
            },
            "required": ["title", "author"]
        });

        let err = schema_extract(text, &schema, &SchemaExtractOptions::default()).unwrap_err();
        assert!(matches!(err, PdfError::InvalidInput(_)));
    }

    #[test]
    fn test_schema_extract_rejects_invalid_schema() {
        let text = "Title: Something";
        let bad_schema = json!({ "type": "string" });
        let err =
            schema_extract(text, &bad_schema, &SchemaExtractOptions::default()).unwrap_err();
        assert!(matches!(err, PdfError::InvalidInput(_)));
    }
}
