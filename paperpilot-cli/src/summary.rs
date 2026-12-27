use crate::cli::{Commands, DocumentOpsCommands};
use std::path::Path;

#[cfg(feature = "pdf")]
fn pdf_page_count(path: &Path) -> Option<u32> {
    use paperpilot_core::traits::PdfDocument;
    paperpilot_pdf::document::LopdfDocument::load(path)
        .ok()
        .and_then(|doc| doc.page_count().ok())
}

#[cfg(not(feature = "pdf"))]
fn pdf_page_count(_path: &Path) -> Option<u32> {
    None
}

fn file_size(path: &Path) -> Option<u64> {
    std::fs::metadata(path).ok().map(|m| m.len())
}

/// Build a tool-specific `(summary, details)` pair for a succeeded command.
pub fn build_tool_summary_and_details(
    cmd: &Commands,
    op_name: &str,
    is_batch: bool,
    is_workflow: bool,
) -> (String, Vec<String>) {
    let mut details = vec![
        format!("operation={}", op_name),
        "success=true".to_string(),
    ];
    if is_batch {
        details.push("mode=batch".to_string());
    }
    if is_workflow {
        details.push("mode=workflow".to_string());
    }

    let summary = match cmd {
        Commands::Merge { input, output } => {
            let mut total_pages: u32 = 0;
            let mut per_file = Vec::with_capacity(input.len());
            for path in input {
                let pages = pdf_page_count(path).unwrap_or(0);
                total_pages += pages;
                per_file.push(format!("input={} ({} pages)", path.display(), pages));
            }
            details.push(format!("files_merged={}", input.len()));
            details.push(format!("total_pages={}", total_pages));
            details.push(format!("output={}", output.display()));
            details.extend(per_file);
            format!(
                "Merged {} files ({} total pages) into {}",
                input.len(),
                total_pages,
                output.display()
            )
        }
        Commands::Split {
            input,
            pages,
            every,
            output,
        } => {
            let input_pages = pdf_page_count(input).unwrap_or(0);
            let output_count = if output.is_dir() {
                std::fs::read_dir(output)
                    .ok()
                    .map(|rd| {
                        rd.filter_map(|e| e.ok())
                            .filter(|e| {
                                e.path()
                                    .extension()
                                    .and_then(|ext| ext.to_str())
                                    .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
                            })
                            .count()
                    })
                    .unwrap_or(0)
            } else if output.exists() {
                1
            } else {
                0
            };
            details.push(format!("input={}", input.display()));
            details.push(format!("input_pages={}", input_pages));
            details.push(format!("output={}", output.display()));
            details.push(format!("output_files={}", output_count));
            if !pages.is_empty() {
                details.push(format!("pages={}", pages));
            }
            if let Some(n) = every {
                details.push(format!("every={}", n));
            }
            format!(
                "Split {} ({} pages) into {} output file(s)",
                input.display(),
                input_pages,
                output_count
            )
        }
        Commands::Rotate {
            input,
            pages,
            degrees,
            output,
        } => {
            let total_pages = pdf_page_count(output)
                .or_else(|| pdf_page_count(input))
                .unwrap_or(0);
            let scope = pages.as_deref().unwrap_or("all");
            details.push(format!("input={}", input.display()));
            details.push(format!("angle={}", degrees));
            details.push(format!("pages_rotated={}", scope));
            details.push(format!("total_pages={}", total_pages));
            details.push(format!("output={}", output.display()));
            format!(
                "Rotated {} ({} pages, scope={}) by {}° -> {}",
                input.display(),
                total_pages,
                scope,
                degrees,
                output.display()
            )
        }
        Commands::Extract {
            input,
            pages,
            output,
        } => {
            let in_pages = pdf_page_count(input).unwrap_or(0);
            let out_pages = pdf_page_count(output).unwrap_or(0);
            details.push(format!("input_pages={}", in_pages));
            details.push(format!("extracted_pages={}", out_pages));
            details.push(format!("pages={}", pages));
            details.push(format!("output={}", output.display()));
            format!(
                "Extracted {} of {} pages from {} -> {}",
                out_pages,
                in_pages,
                input.display(),
                output.display()
            )
        }
        Commands::Delete {
            input,
            pages,
            output,
        } => {
            let in_pages = pdf_page_count(input).unwrap_or(0);
            let out_pages = pdf_page_count(output).unwrap_or(0);
            details.push(format!("input_pages={}", in_pages));
            details.push(format!("remaining_pages={}", out_pages));
            details.push(format!("deleted_pages={}", pages));
            details.push(format!("output={}", output.display()));
            format!(
                "Deleted pages ({}) from {} ({} -> {} pages) -> {}",
                pages,
                input.display(),
                in_pages,
                out_pages,
                output.display()
            )
        }
        Commands::DocumentOps(DocumentOpsCommands::Compress {
            input,
            quality,
            output,
        }) => {
            let orig = file_size(input).unwrap_or(0);
            let comp = file_size(output).unwrap_or(0);
            let saved = orig.saturating_sub(comp);
            let pct_saved = if orig > 0 {
                ((orig as f64 - comp as f64) / orig as f64) * 100.0
            } else {
                0.0
            };
            details.push(format!("quality={}", quality));
            details.push(format!("original_bytes={}", orig));
            details.push(format!("compressed_bytes={}", comp));
            details.push(format!("saved_bytes={}", saved));
            details.push(format!("saved_percent={:.1}%", pct_saved));
            details.push(format!("output={}", output.display()));
            format!(
                "Compressed {} ({} -> {} bytes, {:.1}% saved)",
                input.display(),
                orig,
                comp,
                pct_saved
            )
        }
        _ => format!("{} succeeded", op_name),
    };

    (summary, details)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_compress_summary_and_details_with_real_fixture() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("tests/e2e_fixtures/unsigned.pdf");
        let cmd = Commands::DocumentOps(DocumentOpsCommands::Compress {
            input: fixture.clone(),
            quality: "medium".to_string(),
            output: fixture,
        });
        let (summary, details) = build_tool_summary_and_details(&cmd, "compress", false, false);
        assert!(summary.contains("Compressed"));
        assert!(summary.contains("bytes"));
        assert!(details.iter().any(|d| d.starts_with("original_bytes=")));
        assert!(details.iter().any(|d| d.starts_with("compressed_bytes=")));
        assert!(details.iter().any(|d| d.starts_with("saved_percent=")));
    }

    #[test]
    fn test_merge_summary_and_details_with_real_fixture() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("tests/e2e_fixtures/unsigned.pdf");
        let cmd = Commands::Merge {
            input: vec![fixture.clone(), fixture.clone()],
            output: fixture,
        };
        let (summary, details) = build_tool_summary_and_details(&cmd, "merge", false, false);
        assert!(summary.contains("Merged 2 files"));
        assert!(details.iter().any(|d| d == "files_merged=2"));
        assert!(details.iter().any(|d| d.starts_with("total_pages=")));
    }
}
