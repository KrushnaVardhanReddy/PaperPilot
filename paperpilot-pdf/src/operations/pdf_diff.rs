use crate::operations::extract_text::extract_lopdf_pages_parallel;
use paperpilot_core::error::PdfError;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Options controlling structural PDF diffing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfDiffOptions {
    /// Trim leading/trailing whitespace and collapse internal whitespace runs when comparing lines.
    pub ignore_whitespace: bool,
    /// Perform case-insensitive line comparison.
    pub ignore_case: bool,
    /// Number of unchanged context lines to include around changes in `unified_diff`.
    pub context_lines: usize,
}

impl Default for PdfDiffOptions {
    fn default() -> Self {
        Self {
            ignore_whitespace: false,
            ignore_case: false,
            context_lines: 3,
        }
    }
}

/// Kind of change for a single line hunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffKind {
    Added,
    Removed,
    Unchanged,
}

/// A single line-level diff entry within a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffHunk {
    pub kind: DiffKind,
    pub line: String,
    pub left_line_no: Option<usize>,
    pub right_line_no: Option<usize>,
}

/// Diff summary and hunks for a single page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageDiff {
    pub page_number: u32,
    pub added_lines: usize,
    pub removed_lines: usize,
    pub unchanged_lines: usize,
    pub hunks: Vec<DiffHunk>,
}

/// Full structural diff result between two PDFs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfDiffResult {
    pub identical: bool,
    pub left_page_count: usize,
    pub right_page_count: usize,
    pub pages: Vec<PageDiff>,
    pub unified_diff: String,
}

/// Compare two PDFs from in-memory byte slices at the page and line level.
pub fn pdf_diff_bytes(
    left: &[u8],
    right: &[u8],
    options: &PdfDiffOptions,
) -> Result<PdfDiffResult, PdfError> {
    let left_doc = crate::operations::repair::RepairOperation::load_document_resilient(left)
        .map_err(|e| PdfError::InvalidInput(format!("Failed to parse left PDF: {}", e)))?;
    let right_doc = crate::operations::repair::RepairOperation::load_document_resilient(right)
        .map_err(|e| PdfError::InvalidInput(format!("Failed to parse right PDF: {}", e)))?;

    let left_pages = extract_lopdf_pages_parallel(&left_doc, None)?;
    let right_pages = extract_lopdf_pages_parallel(&right_doc, None)?;

    let left_page_count = left_pages.len();
    let right_page_count = right_pages.len();
    let max_pages = left_page_count.max(right_page_count);

    let mut pages = Vec::with_capacity(max_pages);
    let mut unified = String::new();
    let mut any_diff = left_page_count != right_page_count;

    for idx in 0..max_pages {
        let page_number = (idx + 1) as u32;
        let left_text = left_pages.get(idx).map(String::as_str).unwrap_or("");
        let right_text = right_pages.get(idx).map(String::as_str).unwrap_or("");

        let page_diff = diff_page(page_number, left_text, right_text, options);
        if page_diff.added_lines > 0 || page_diff.removed_lines > 0 {
            any_diff = true;
            format_page_unified(&page_diff, options.context_lines, &mut unified);
        }
        pages.push(page_diff);
    }

    let unified_diff = if unified.is_empty() {
        String::new()
    } else {
        format!("--- left\n+++ right\n{}", unified)
    };

    Ok(PdfDiffResult {
        identical: !any_diff,
        left_page_count,
        right_page_count,
        pages,
        unified_diff,
    })
}

/// Compare two PDFs from filesystem paths at the page and line level.
pub fn pdf_diff_paths(
    left: &Path,
    right: &Path,
    options: &PdfDiffOptions,
) -> Result<PdfDiffResult, PdfError> {
    let left_bytes = std::fs::read(left).map_err(|e| {
        PdfError::InvalidInput(format!("Failed to read left PDF '{}': {}", left.display(), e))
    })?;
    let right_bytes = std::fs::read(right).map_err(|e| {
        PdfError::InvalidInput(format!(
            "Failed to read right PDF '{}': {}",
            right.display(),
            e
        ))
    })?;
    pdf_diff_bytes(&left_bytes, &right_bytes, options)
}

fn normalize_line(line: &str, options: &PdfDiffOptions) -> String {
    let mut s = if options.ignore_whitespace {
        line.split_whitespace().collect::<Vec<_>>().join(" ")
    } else {
        line.to_string()
    };
    if options.ignore_case {
        s = s.to_lowercase();
    }
    s
}

fn split_lines(text: &str) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    text.lines().collect()
}

fn diff_page(page_number: u32, left_text: &str, right_text: &str, options: &PdfDiffOptions) -> PageDiff {
    let left_lines = split_lines(left_text);
    let right_lines = split_lines(right_text);

    let left_norm: Vec<String> = left_lines
        .iter()
        .map(|l| normalize_line(l, options))
        .collect();
    let right_norm: Vec<String> = right_lines
        .iter()
        .map(|l| normalize_line(l, options))
        .collect();

    let n = left_norm.len();
    let m = right_norm.len();

    // Guard against unbounded memory allocation on very large pages.
    // 4_000_000 usize cells ≈ 32 MB on 64-bit platforms.
    const MAX_LCS_CELLS: usize = 4_000_000;
    if n.saturating_mul(m) > MAX_LCS_CELLS {
        let mut hunks = Vec::with_capacity(n + m);
        let mut added_lines = 0usize;
        let mut removed_lines = 0usize;
        let mut unchanged_lines = 0usize;
        let common = n.min(m);
        for k in 0..common {
            if left_norm[k] == right_norm[k] {
                unchanged_lines += 1;
                hunks.push(DiffHunk {
                    kind: DiffKind::Unchanged,
                    line: right_lines[k].to_string(),
                    left_line_no: Some(k + 1),
                    right_line_no: Some(k + 1),
                });
            } else {
                removed_lines += 1;
                hunks.push(DiffHunk {
                    kind: DiffKind::Removed,
                    line: left_lines[k].to_string(),
                    left_line_no: Some(k + 1),
                    right_line_no: None,
                });
                added_lines += 1;
                hunks.push(DiffHunk {
                    kind: DiffKind::Added,
                    line: right_lines[k].to_string(),
                    left_line_no: None,
                    right_line_no: Some(k + 1),
                });
            }
        }
        for k in common..n {
            removed_lines += 1;
            hunks.push(DiffHunk {
                kind: DiffKind::Removed,
                line: left_lines[k].to_string(),
                left_line_no: Some(k + 1),
                right_line_no: None,
            });
        }
        for k in common..m {
            added_lines += 1;
            hunks.push(DiffHunk {
                kind: DiffKind::Added,
                line: right_lines[k].to_string(),
                left_line_no: None,
                right_line_no: Some(k + 1),
            });
        }
        return PageDiff {
            page_number,
            added_lines,
            removed_lines,
            unchanged_lines,
            hunks,
        };
    }

    // Standard LCS DP table
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            if left_norm[i] == right_norm[j] {
                dp[i][j] = dp[i + 1][j + 1] + 1;
            } else {
                dp[i][j] = dp[i + 1][j].max(dp[i][j + 1]);
            }
        }
    }

    let mut hunks = Vec::with_capacity(n + m);
    let mut added_lines = 0usize;
    let mut removed_lines = 0usize;
    let mut unchanged_lines = 0usize;

    let mut i = 0usize;
    let mut j = 0usize;
    while i < n && j < m {
        if left_norm[i] == right_norm[j] {
            unchanged_lines += 1;
            hunks.push(DiffHunk {
                kind: DiffKind::Unchanged,
                line: right_lines[j].to_string(),
                left_line_no: Some(i + 1),
                right_line_no: Some(j + 1),
            });
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            removed_lines += 1;
            hunks.push(DiffHunk {
                kind: DiffKind::Removed,
                line: left_lines[i].to_string(),
                left_line_no: Some(i + 1),
                right_line_no: None,
            });
            i += 1;
        } else {
            added_lines += 1;
            hunks.push(DiffHunk {
                kind: DiffKind::Added,
                line: right_lines[j].to_string(),
                left_line_no: None,
                right_line_no: Some(j + 1),
            });
            j += 1;
        }
    }
    while i < n {
        removed_lines += 1;
        hunks.push(DiffHunk {
            kind: DiffKind::Removed,
            line: left_lines[i].to_string(),
            left_line_no: Some(i + 1),
            right_line_no: None,
        });
        i += 1;
    }
    while j < m {
        added_lines += 1;
        hunks.push(DiffHunk {
            kind: DiffKind::Added,
            line: right_lines[j].to_string(),
            left_line_no: None,
            right_line_no: Some(j + 1),
        });
        j += 1;
    }

    PageDiff {
        page_number,
        added_lines,
        removed_lines,
        unchanged_lines,
        hunks,
    }
}

fn format_page_unified(page: &PageDiff, context_lines: usize, out: &mut String) {
    let total = page.hunks.len();
    if total == 0 {
        return;
    }

    let mut include = vec![false; total];
    for (idx, hunk) in page.hunks.iter().enumerate() {
        if hunk.kind != DiffKind::Unchanged {
            let start = idx.saturating_sub(context_lines);
            let end = idx.saturating_add(context_lines).saturating_add(1).min(total);
            for flag in &mut include[start..end] {
                *flag = true;
            }
        }
    }

    out.push_str(&format!("@@ Page {} @@\n", page.page_number));
    for (idx, hunk) in page.hunks.iter().enumerate() {
        if !include[idx] {
            continue;
        }
        let prefix = match hunk.kind {
            DiffKind::Added => '+',
            DiffKind::Removed => '-',
            DiffKind::Unchanged => ' ',
        };
        out.push(prefix);
        out.push_str(&hunk.line);
        out.push('\n');
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::content::{Content, Operation};
    use lopdf::{Document, Object, Stream, dictionary};

    fn build_pdf_with_pages(pages_lines: &[&[&str]]) -> Vec<u8> {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
        });
        let resources_id = doc.add_object(dictionary! {
            "Font" => dictionary! {
                "F1" => font_id,
            },
        });

        let mut page_ids = Vec::with_capacity(pages_lines.len());
        for lines in pages_lines {
            let mut ops = vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 12.into()]),
                Operation::new("TL", vec![20.into()]),
                Operation::new("Td", vec![50.into(), 750.into()]),
            ];
            for line in *lines {
                ops.push(Operation::new("Tj", vec![Object::string_literal(*line)]));
                ops.push(Operation::new("T*", vec![]));
            }
            ops.push(Operation::new("ET", vec![]));

            let content = Content { operations: ops };
            let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
            let page_id = doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
                "Contents" => content_id,
                "Resources" => resources_id,
            });
            page_ids.push(page_id);
        }

        let kids: Vec<Object> = page_ids.into_iter().map(Object::Reference).collect();
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => kids,
                "Count" => pages_lines.len() as i64,
            }),
        );
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);

        let mut buf = Vec::new();
        doc.save_to(&mut buf).unwrap();
        buf
    }

    #[test]
    fn identical_pdfs_report_no_changes() {
        let pdf = build_pdf_with_pages(&[&["Clause 1: Confidentiality", "Clause 2: Term"]]);
        let res = pdf_diff_bytes(&pdf, &pdf, &PdfDiffOptions::default()).unwrap();

        assert!(res.identical);
        assert_eq!(res.left_page_count, 1);
        assert_eq!(res.right_page_count, 1);
        assert_eq!(res.pages.len(), 1);
        assert_eq!(res.pages[0].added_lines, 0);
        assert_eq!(res.pages[0].removed_lines, 0);
        assert!(res.unified_diff.is_empty());
    }

    #[test]
    fn modified_pdfs_detect_added_and_removed_lines() {
        let left = build_pdf_with_pages(&[&["Line A", "Line B", "Line C"]]);
        let right = build_pdf_with_pages(&[&["Line A", "Line B modified", "Line C", "Line D"]]);

        let res = pdf_diff_bytes(&left, &right, &PdfDiffOptions::default()).unwrap();
        assert!(!res.identical);
        assert_eq!(res.pages[0].removed_lines, 1);
        assert_eq!(res.pages[0].added_lines, 2);
        assert!(res.unified_diff.contains("-Line B"));
        assert!(res.unified_diff.contains("+Line B modified"));
        assert!(res.unified_diff.contains("+Line D"));
    }

    #[test]
    fn different_page_counts_report_extra_pages() {
        let left = build_pdf_with_pages(&[&["Page 1"]]);
        let right = build_pdf_with_pages(&[&["Page 1"], &["Page 2 extra"]]);

        let res = pdf_diff_bytes(&left, &right, &PdfDiffOptions::default()).unwrap();
        assert!(!res.identical);
        assert_eq!(res.left_page_count, 1);
        assert_eq!(res.right_page_count, 2);
        assert_eq!(res.pages.len(), 2);
        assert_eq!(res.pages[1].added_lines, 1);
        assert_eq!(res.pages[1].removed_lines, 0);
        assert!(res.unified_diff.contains("@@ Page 2 @@"));
        assert!(res.unified_diff.contains("+Page 2 extra"));
    }
}
