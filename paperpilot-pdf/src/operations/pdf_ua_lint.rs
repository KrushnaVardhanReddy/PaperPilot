use std::path::Path;

use lopdf::{Document, Object};
use paperpilot_core::error::PdfError;
use serde::{Deserialize, Serialize};

/// Severity of a PDF/UA-1 accessibility issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PdfUaSeverity {
    /// Mandatory PDF/UA-1 requirement failure; renders the document non-compliant.
    Error,
    /// Recommended PDF/UA-1 requirement; does not fail compliance but reduces score.
    Warning,
}

/// A single PDF/UA-1 accessibility issue found during linting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfUaIssue {
    pub code: String,
    pub severity: PdfUaSeverity,
    pub message: String,
    pub clause: String,
}

/// Result of linting a PDF document against PDF/UA-1 (ISO 14289-1) requirements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfUaLintResult {
    pub compliant: bool,
    pub score: u8,
    pub issues: Vec<PdfUaIssue>,
    pub passed_checks: Vec<String>,
}

fn has_non_empty_xmp_title(xml: &str) -> bool {
    let mut rest = xml;
    while let Some(start) = rest.find("<dc:title") {
        let after_tag = &rest[start + "<dc:title".len()..];
        let Some(gt) = after_tag.find('>') else {
            return false;
        };
        if gt > 0 && after_tag.as_bytes()[gt - 1] == b'/' {
            rest = &after_tag[gt + 1..];
            continue;
        }
        let inner_start = &after_tag[gt + 1..];
        let Some(end) = inner_start.find("</dc:title>") else {
            return false;
        };
        let inner = &inner_start[..end];
        let mut text = String::new();
        let mut cursor = inner;
        while !cursor.is_empty() {
            if let Some(after_cdata) = cursor.strip_prefix("<![CDATA[") {
                if let Some(end_cdata) = after_cdata.find("]]>") {
                    text.push_str(&after_cdata[..end_cdata]);
                    cursor = &after_cdata[end_cdata + 3..];
                } else {
                    text.push_str(after_cdata);
                    break;
                }
            } else if cursor.starts_with('<') {
                if let Some(gt) = cursor.find('>') {
                    cursor = &cursor[gt + 1..];
                } else {
                    break;
                }
            } else if let Some(lt) = cursor.find('<') {
                text.push_str(&cursor[..lt]);
                cursor = &cursor[lt..];
            } else {
                text.push_str(cursor);
                break;
            }
        }
        if !text.trim().is_empty() {
            return true;
        }
        rest = &inner_start[end + "</dc:title>".len()..];
    }
    false
}

/// Lint a PDF document in memory against PDF/UA-1 accessibility requirements.
pub fn pdf_ua_lint_bytes(bytes: &[u8]) -> Result<PdfUaLintResult, PdfError> {
    let doc = crate::operations::repair::RepairOperation::load_document_resilient(bytes)
        .map_err(|e| PdfError::ParseError(format!("Failed to load PDF: {e}")))?;
    Ok(lint_document(&doc))
}

/// Lint a PDF file on disk against PDF/UA-1 accessibility requirements.
pub fn pdf_ua_lint_path(path: &Path) -> Result<PdfUaLintResult, PdfError> {
    let bytes = std::fs::read(path)?;
    pdf_ua_lint_bytes(&bytes)
}

fn lint_document(doc: &Document) -> PdfUaLintResult {
    let mut issues = Vec::new();
    let mut passed_checks = Vec::new();

    let catalog = doc
        .trailer
        .get(b"Root")
        .ok()
        .and_then(|obj| resolve_dict(doc, obj));

    // 1. MarkInfo (/Marked true)
    let marked_ok = catalog
        .and_then(|cat| cat.get(b"MarkInfo").ok())
        .and_then(|obj| resolve_dict(doc, obj))
        .and_then(|mi| mi.get(b"Marked").ok())
        .and_then(|v| resolve_bool(doc, v))
        .unwrap_or(false);

    if marked_ok {
        passed_checks.push("MarkInfo (/Marked true) present in Catalog".to_string());
    } else {
        issues.push(PdfUaIssue {
            code: "PDFUA-001".to_string(),
            severity: PdfUaSeverity::Error,
            message: "Catalog /MarkInfo dictionary missing or /Marked is not true".to_string(),
            clause: "ISO 14289-1 §7.1".to_string(),
        });
    }

    // 2. StructTreeRoot
    let has_struct_tree = catalog
        .and_then(|cat| cat.get(b"StructTreeRoot").ok())
        .is_some();

    if has_struct_tree {
        passed_checks.push("StructTreeRoot present in Catalog".to_string());
    } else {
        issues.push(PdfUaIssue {
            code: "PDFUA-002".to_string(),
            severity: PdfUaSeverity::Error,
            message: "Catalog /StructTreeRoot is missing (document is not tagged)".to_string(),
            clause: "ISO 14289-1 §7.1".to_string(),
        });
    }

    // 3. Document /Lang
    let has_lang = catalog
        .and_then(|cat| cat.get(b"Lang").ok())
        .and_then(|obj| extract_non_empty_string(doc, obj))
        .is_some();

    if has_lang {
        passed_checks.push("Document /Lang is set in Catalog".to_string());
    } else {
        issues.push(PdfUaIssue {
            code: "PDFUA-003".to_string(),
            severity: PdfUaSeverity::Error,
            message: "Catalog /Lang is missing or empty".to_string(),
            clause: "ISO 14289-1 §7.2".to_string(),
        });
    }

    // 4. Document Title (Info dictionary or XMP metadata)
    let has_info_title = doc
        .trailer
        .get(b"Info")
        .ok()
        .and_then(|obj| resolve_dict(doc, obj))
        .and_then(|info| info.get(b"Title").ok())
        .and_then(|obj| extract_non_empty_string(doc, obj))
        .is_some();

    let has_xmp_title = catalog
        .and_then(|cat| cat.get(b"Metadata").ok())
        .and_then(|obj| resolve_stream_bytes(doc, obj))
        .map(|bytes| {
            let text = String::from_utf8_lossy(&bytes);
            has_non_empty_xmp_title(&text)
        })
        .unwrap_or(false);

    if has_info_title || has_xmp_title {
        passed_checks.push("Document Title present in Info dictionary or XMP".to_string());
    } else {
        issues.push(PdfUaIssue {
            code: "PDFUA-004".to_string(),
            severity: PdfUaSeverity::Error,
            message: "Document Title is missing from /Info dictionary and XMP metadata".to_string(),
            clause: "ISO 14289-1 §7.1".to_string(),
        });
    }

    // 5. ViewerPreferences -> DisplayDocTitle true
    let display_doc_title = catalog
        .and_then(|cat| cat.get(b"ViewerPreferences").ok())
        .and_then(|obj| resolve_dict(doc, obj))
        .and_then(|vp| vp.get(b"DisplayDocTitle").ok())
        .and_then(|v| resolve_bool(doc, v))
        .unwrap_or(false);

    if display_doc_title {
        passed_checks.push("ViewerPreferences /DisplayDocTitle is true".to_string());
    } else {
        issues.push(PdfUaIssue {
            code: "PDFUA-005".to_string(),
            severity: PdfUaSeverity::Warning,
            message: "Catalog /ViewerPreferences /DisplayDocTitle is not set to true".to_string(),
            clause: "ISO 14289-1 §7.1".to_string(),
        });
    }

    let error_count = issues
        .iter()
        .filter(|i| i.severity == PdfUaSeverity::Error)
        .count();
    let warning_count = issues
        .iter()
        .filter(|i| i.severity == PdfUaSeverity::Warning)
        .count();

    let deduction = (error_count * 20).saturating_add(warning_count * 10);
    let score = 100u8.saturating_sub(deduction.min(100) as u8);

    PdfUaLintResult {
        compliant: error_count == 0,
        score,
        issues,
        passed_checks,
    }
}

fn resolve_dict<'a>(doc: &'a Document, obj: &'a Object) -> Option<&'a lopdf::Dictionary> {
    match obj {
        Object::Dictionary(d) => Some(d),
        Object::Reference(id) => doc.get_dictionary(*id).ok(),
        _ => None,
    }
}

fn resolve_stream_bytes(doc: &Document, obj: &Object) -> Option<Vec<u8>> {
    let stream = match obj {
        Object::Stream(s) => s,
        Object::Reference(id) => doc.get_object(*id).ok()?.as_stream().ok()?,
        _ => return None,
    };
    stream
        .decompressed_content()
        .ok()
        .or_else(|| Some(stream.content.clone()))
}

fn resolve_bool(doc: &Document, obj: &Object) -> Option<bool> {
    let resolved = match obj {
        Object::Reference(id) => doc.get_object(*id).ok()?,
        other => other,
    };
    resolved.as_bool().ok()
}

fn extract_non_empty_string(doc: &Document, obj: &Object) -> Option<String> {
    let resolved = match obj {
        Object::Reference(id) => doc.get_object(*id).ok()?,
        other => other,
    };
    match resolved {
        Object::String(bytes, _) => {
            let decoded = lopdf::decode_text_string(resolved)
                .unwrap_or_else(|_| String::from_utf8_lossy(bytes).into_owned());
            let s = decoded.trim().to_string();
            if s.is_empty() { None } else { Some(s) }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{Dictionary, StringFormat, dictionary};

    fn build_minimal_pdf(compliant: bool) -> Vec<u8> {
        let mut doc = Document::with_version("1.7");
        let pages_id = doc.new_object_id();
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        });
        let pages = dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        };
        doc.objects.insert(pages_id, Object::Dictionary(pages));

        let mut catalog = dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        };

        if compliant {
            let struct_tree_id = doc.add_object(dictionary! {
                "Type" => "StructTreeRoot",
            });
            catalog.set("MarkInfo", Object::Dictionary(dictionary! { "Marked" => true }));
            catalog.set("StructTreeRoot", Object::Reference(struct_tree_id));
            catalog.set(
                "Lang",
                Object::String(b"en-US".to_vec(), StringFormat::Literal),
            );
            catalog.set(
                "ViewerPreferences",
                Object::Dictionary(dictionary! { "DisplayDocTitle" => true }),
            );

            let info_id = doc.add_object(Dictionary::from_iter(vec![(
                "Title",
                Object::String(b"Accessible Document".to_vec(), StringFormat::Literal),
            )]));
            doc.trailer.set("Info", Object::Reference(info_id));
        }

        let catalog_id = doc.add_object(catalog);
        doc.trailer.set("Root", catalog_id);

        let mut out = Vec::new();
        doc.save_to(&mut out).expect("save synthetic PDF");
        out
    }

    #[test]
    fn compliant_tagged_pdf_passes() {
        let bytes = build_minimal_pdf(true);
        let result = pdf_ua_lint_bytes(&bytes).expect("lint compliant PDF");
        assert!(result.compliant, "expected compliant PDF, got: {:?}", result.issues);
        assert_eq!(result.score, 100);
        assert!(
            result
                .issues
                .iter()
                .all(|i| i.severity != PdfUaSeverity::Error)
        );
        assert_eq!(result.passed_checks.len(), 5);
    }

    #[test]
    fn untagged_pdf_reports_missing_requirements() {
        let bytes = build_minimal_pdf(false);
        let result = pdf_ua_lint_bytes(&bytes).expect("lint untagged PDF");
        assert!(!result.compliant);
        assert!(result.score < 100);
        let codes: Vec<&str> = result.issues.iter().map(|i| i.code.as_str()).collect();
        assert!(codes.contains(&"PDFUA-001"));
        assert!(codes.contains(&"PDFUA-002"));
        assert!(codes.contains(&"PDFUA-003"));
        assert!(codes.contains(&"PDFUA-004"));
        assert!(codes.contains(&"PDFUA-005"));
    }
}
