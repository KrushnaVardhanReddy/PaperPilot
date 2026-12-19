#![cfg(feature = "pdf")]
use paperpilot_core::error::OperationResult;
use paperpilot_core::traits::PdfOperation;
use std::path::Path;

pub fn handle_convert(
    format: &str,
    input: &Path,
    output: Option<&Path>,
    css: Option<&Path>,
    css_preset: Option<&str>,
    inline_css: Option<&str>,
) -> OperationResult<()> {
    handle_convert_with_orientation(format, input, output, css, css_preset, inline_css, None)
}

pub fn handle_convert_with_orientation(
    format: &str,
    input: &Path,
    output: Option<&Path>,
    css: Option<&Path>,
    css_preset: Option<&str>,
    inline_css: Option<&str>,
    orientation: Option<&str>,
) -> OperationResult<()> {
    let build_options =
        || -> OperationResult<paperpilot_pdf::operations::conversion::HtmlToPdfOptions> {
            let mut custom_css_str = String::new();
            if let Some(css_path) = css {
                let file_content = std::fs::read_to_string(css_path).map_err(|e| {
                    paperpilot_core::error::PdfError::Other(format!(
                        "Failed to read css file: {}",
                        e
                    ))
                })?;
                custom_css_str.push_str(&file_content);
            }
            if let Some(inline) = inline_css {
                if !custom_css_str.is_empty() {
                    custom_css_str.push('\n');
                }
                custom_css_str.push_str(inline);
            }

            let final_css = if custom_css_str.is_empty() {
                None
            } else {
                Some(custom_css_str)
            };

            Ok(paperpilot_pdf::operations::conversion::HtmlToPdfOptions {
                preset: css_preset.map(|s| s.to_string()),
                custom_css: final_css,
                page_size: Some("A4".to_string()),
                margin_mm: Some(20.0),
                orientation: orientation.map(|s| s.to_string()),
            })
        };

    let actual_format = if format == "pdf" {
        if input == Path::new("-") {
            "json_to_pdf" // Default stdin stream when converting to pdf for this task
        } else if let Some(ext) = input.extension().and_then(|s| s.to_str()) {
            match ext {
                "md" => "md_to_pdf",
                "html" | "htm" => "html_to_pdf",
                "xlsx" | "csv" => "excel_to_pdf",
                "json" => "json_to_pdf",
                _ => {
                    return Err(paperpilot_core::error::PdfError::Other(
                        "Unsupported file extension for format 'pdf'".to_string(),
                    ));
                }
            }
        } else {
            return Err(paperpilot_core::error::PdfError::Other(
                "Input file has no extension".to_string(),
            ));
        }
    } else {
        format
    };

    match actual_format {
        "json_to_pdf" | "json-to-pdf" => {
            let out_path = output.unwrap_or(Path::new("output.pdf"));
            let input_str = if input == Path::new("-") {
                use std::io::Read;
                let mut buffer = String::new();
                std::io::stdin().read_to_string(&mut buffer).map_err(|e| {
                    paperpilot_core::error::PdfError::Other(format!("Failed to read stdin: {}", e))
                })?;
                buffer
            } else {
                std::fs::read_to_string(input).map_err(|e| {
                    paperpilot_core::error::PdfError::Other(format!(
                        "Failed to read input file: {}",
                        e
                    ))
                })?
            };

            let op = paperpilot_pdf::operations::conversion::JsonToPdfOperation::new(input_str);
            let mut doc = paperpilot_pdf::document::LopdfDocument::new();
            op.execute(&mut doc)?;
            doc.inner.save(out_path).map_err(|e| {
                paperpilot_core::error::PdfError::Other(format!("Failed to save output PDF: {}", e))
            })?;
            return Ok(());
        }
        "html_to_pdf" | "html-to-pdf" | "pdf_convert_html" | "pdf-convert-html"
        | "convert-html" => {
            let out_path = output.unwrap_or(Path::new("output.pdf"));
            let input_str = std::fs::read_to_string(input).map_err(|e| {
                paperpilot_core::error::PdfError::Other(format!("Failed to read input file: {}", e))
            })?;
            let op = paperpilot_pdf::operations::conversion::HtmlToPdfOperation::new(
                input_str,
                out_path.to_path_buf(),
                build_options()?,
            );
            op.render()?;
            return Ok(());
        }
        "md_to_pdf"
        | "md-to-pdf"
        | "pdf_convert_markdown"
        | "pdf-convert-markdown"
        | "convert-markdown" => {
            let out_path = output.unwrap_or(Path::new("output.pdf"));
            let input_str = std::fs::read_to_string(input).map_err(|e| {
                paperpilot_core::error::PdfError::Other(format!("Failed to read input file: {}", e))
            })?;
            let op = paperpilot_pdf::operations::conversion::MarkdownToPdfOperation::new(
                input_str,
                out_path.to_path_buf(),
                build_options()?,
            );
            op.render()?;
            return Ok(());
        }
        "excel_to_pdf" | "excel-to-pdf" | "pdf_convert_excel" | "pdf-convert-excel"
        | "convert-excel" | "convert_excel" => {
            let out_path = output.unwrap_or(Path::new("output.pdf"));
            let op = paperpilot_pdf::operations::conversion::ExcelToStyledHtmlOperation::new(
                input.to_path_buf(),
                out_path.to_path_buf(),
                build_options()?,
            );
            op.render()?;
            return Ok(());
        }
        _ => {}
    }

    let mut doc = super::load_document(input)?;

    match actual_format {
        "html" | "htm" => {
            let out_path = output.unwrap_or(Path::new("output.html"));
            let opts = build_options()?;
            let op = paperpilot_pdf::operations::conversion::PdfToHtmlOperation::with_options(
                opts.preset,
                opts.custom_css,
            );
            op.execute(&mut doc)?;
            let html = op
                .extracted_html
                .lock()
                .unwrap()
                .clone()
                .unwrap_or_default();
            std::fs::write(out_path, html)
                .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
        }
        "md" | "markdown" => {
            let out_path = output.unwrap_or(Path::new("output.md"));
            let op = paperpilot_pdf::operations::conversion::PdfToMarkdownOperation::new();
            op.execute(&mut doc)?;
            let md = op
                .extracted_markdown
                .lock()
                .unwrap()
                .clone()
                .unwrap_or_default();
            std::fs::write(out_path, md)
                .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
        }
        "llm" => {
            let base_path = output.unwrap_or(Path::new("output"));
            let mut md_path = base_path.to_path_buf();
            md_path.set_extension("md");
            let mut json_path = base_path.to_path_buf();
            json_path.set_extension("json");

            let op = paperpilot_pdf::operations::conversion::PdfToLlmExportOperation::new();
            op.execute(&mut doc)?;

            let md = op
                .extracted_markdown
                .lock()
                .unwrap()
                .clone()
                .unwrap_or_default();
            std::fs::write(md_path, md)
                .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;

            if let Some(meta) = op.metadata.lock().unwrap().clone() {
                let json = serde_json::to_string_pretty(&meta).unwrap_or_default();
                std::fs::write(json_path, json)
                    .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
            }
        }
        "json" => {
            let out_path = output.unwrap_or(Path::new("output.json"));
            let doc_name = input
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let op = paperpilot_pdf::operations::conversion::PdfToJsonOperation::new(doc_name);
            op.execute(&mut doc)?;
            let json = op
                .extracted_json
                .lock()
                .unwrap()
                .clone()
                .unwrap_or_default();
            std::fs::write(out_path, json)
                .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
        }
        "docx" => {
            let out_path = output.unwrap_or(Path::new("output.docx"));
            let op = paperpilot_pdf::operations::conversion::PdfToDocxOperation::new(
                out_path.to_path_buf(),
            );
            op.execute(&mut doc)?;
        }
        "xlsx" => {
            let out_path = output.unwrap_or(Path::new("output.xlsx"));
            let op = paperpilot_pdf::operations::conversion::PdfToXlsxOperation::new(
                out_path.to_path_buf(),
            );
            op.execute(&mut doc)?;
        }
        "pptx" => {
            let out_path = output.unwrap_or(Path::new("output.pptx"));
            let op = paperpilot_pdf::operations::conversion::PdfToPptxOperation::new(
                out_path.to_path_buf(),
            );
            op.execute(&mut doc)?;
        }
        _ => {
            return Err(paperpilot_core::error::PdfError::Other(
                "Invalid format specified".to_string(),
            ));
        }
    }

    Ok(())
}

pub fn handle_classify(input: &Path, output: Option<&Path>) -> OperationResult<()> {
    let mut doc = super::load_document(input)?;
    let op = paperpilot_pdf::operations::classify::PdfClassifyOperation::new();
    op.execute(&mut doc)?;

    let res = op.classification.lock().unwrap().clone();
    let json = if let Some(ref c) = res {
        serde_json::to_string_pretty(&c).unwrap_or_default()
    } else {
        serde_json::to_string_pretty(&serde_json::json!({
            "type": "unknown",
            "confidence": 0.0
        }))
        .unwrap_or_default()
    };
    println!("{}", json);

    if let Some(out_path) = output {
        if let Some(parent) = out_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(out_path, &json);
    }

    Ok(())
}

/// Resolve the output directory for `--split-pages` Markdown output.
pub fn resolve_split_pages_dir(output: Option<&Path>, input: &Path) -> std::path::PathBuf {
    match output {
        None => {
            let stem = input
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("output");
            std::path::PathBuf::from(format!("{stem}_pages"))
        }
        Some(path) if path.is_dir() || path.extension().is_none() => path.to_path_buf(),
        Some(path) => {
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("output");
            let dir_name = format!("{stem}_pages");
            match path.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => parent.join(dir_name),
                _ => std::path::PathBuf::from(dir_name),
            }
        }
    }
}

const SPLIT_PAGES_MANIFEST: &str = ".paperpilot-pages.json";

fn clean_stale_page_files(out_dir: &Path) -> OperationResult<()> {
    let manifest_path = out_dir.join(SPLIT_PAGES_MANIFEST);
    if !manifest_path.is_file() {
        return Ok(());
    }
    let content =
        std::fs::read_to_string(&manifest_path).map_err(paperpilot_core::error::PdfError::IoError)?;
    let tracked: Vec<String> = serde_json::from_str(&content).unwrap_or_default();
    for filename in tracked {
        let is_page_file = filename
            .strip_prefix("page_")
            .and_then(|s| s.strip_suffix(".md"))
            .is_some_and(|stem| !stem.is_empty() && stem.bytes().all(|b| b.is_ascii_digit()));
        if is_page_file {
            let path = out_dir.join(&filename);
            if path.is_file() {
                std::fs::remove_file(&path).map_err(paperpilot_core::error::PdfError::IoError)?;
            }
        }
    }
    Ok(())
}

/// Write explicit per-page Markdown strings to `page_001.md`, `page_002.md`, ...
pub fn write_split_pages_list(
    output: Option<&Path>,
    input: &Path,
    pages: &[String],
) -> OperationResult<std::path::PathBuf> {
    let out_dir = resolve_split_pages_dir(output, input);
    std::fs::create_dir_all(&out_dir).map_err(paperpilot_core::error::PdfError::IoError)?;

    let manifest_path = out_dir.join(SPLIT_PAGES_MANIFEST);
    let previous_files: std::collections::HashSet<String> = if manifest_path.is_file() {
        let content = std::fs::read_to_string(&manifest_path)
            .map_err(paperpilot_core::error::PdfError::IoError)?;
        serde_json::from_str::<Vec<String>>(&content)
            .map(|v| v.into_iter().collect())
            .unwrap_or_default()
    } else {
        std::collections::HashSet::new()
    };

    for idx in 0..pages.len() {
        let filename = format!("page_{:03}.md", idx + 1);
        let target_path = out_dir.join(&filename);
        if target_path.exists() && !previous_files.contains(&filename) {
            return Err(paperpilot_core::error::PdfError::InvalidInput(format!(
                "Refusing to overwrite untracked file '{}': not in {}",
                target_path.display(),
                SPLIT_PAGES_MANIFEST
            )));
        }
    }

    clean_stale_page_files(&out_dir)?;

    let mut written_files = Vec::with_capacity(pages.len());
    for (idx, page_content) in pages.iter().enumerate() {
        let filename = format!("page_{:03}.md", idx + 1);
        if let Err(e) = std::fs::write(out_dir.join(&filename), page_content) {
            for written in &written_files {
                let _ = std::fs::remove_file(out_dir.join(written));
            }
            return Err(paperpilot_core::error::PdfError::IoError(e));
        }
        written_files.push(filename);
    }
    let manifest_json = serde_json::to_string_pretty(&written_files)
        .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
    std::fs::write(out_dir.join(SPLIT_PAGES_MANIFEST), manifest_json)
        .map_err(paperpilot_core::error::PdfError::IoError)?;

    Ok(out_dir)
}

/// Split Markdown on page boundaries (`\n\n---\n\n`) and write `page_001.md`, `page_002.md`, ...
pub fn write_split_pages_markdown(
    output: Option<&Path>,
    input: &Path,
    markdown: &str,
) -> OperationResult<std::path::PathBuf> {
    let pages: Vec<String> = paperpilot_pdf::operations::multiformat::split_markdown_pages(markdown)
        .into_iter()
        .map(String::from)
        .collect();
    write_split_pages_list(output, input, &pages)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_resolve_split_pages_dir_omitted_output() {
        let dir = resolve_split_pages_dir(None, Path::new("report.pdf"));
        assert_eq!(dir, PathBuf::from("report_pages"));
    }

    #[test]
    fn test_resolve_split_pages_dir_file_output() {
        let dir = resolve_split_pages_dir(Some(Path::new("/tmp/out.md")), Path::new("report.pdf"));
        assert_eq!(dir, PathBuf::from("/tmp/out_pages"));
    }

    #[test]
    fn test_resolve_split_pages_dir_directory_output() {
        let dir = resolve_split_pages_dir(Some(Path::new("/tmp/my_pages")), Path::new("report.pdf"));
        assert_eq!(dir, PathBuf::from("/tmp/my_pages"));
    }

    #[test]
    fn test_write_split_pages_markdown_creates_numbered_files() {
        let tmp = tempfile::tempdir().unwrap();
        let out_dir = tmp.path().join("pages");
        let md = "# Page 1\n\nHello\n\n---\n\n# Page 2\n\nWorld";
        let written_dir =
            write_split_pages_markdown(Some(&out_dir), Path::new("doc.pdf"), md).unwrap();
        assert_eq!(written_dir, out_dir);
        assert_eq!(
            std::fs::read_to_string(out_dir.join("page_001.md")).unwrap(),
            "# Page 1\n\nHello"
        );
        assert_eq!(
            std::fs::read_to_string(out_dir.join("page_002.md")).unwrap(),
            "# Page 2\n\nWorld"
        );
    }
}
