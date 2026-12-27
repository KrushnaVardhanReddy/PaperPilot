//! Unified multi-format document ingestion (`to_markdown` & `chunk_rag`).
//!
//! Supports PDF, DOCX, PPTX, XLSX, HTML, and EPUB via magic-byte / ZIP-entry
//! auto-detection or an explicit `format` hint.

use crate::operations::extract_text::run_extract_text_bytes_with_repeating;
pub use crate::operations::pdf_chunk::{chunk_pdf_bytes, ChunkOptions, ChunkResult, DocumentChunk};
use paperpilot_core::error::{OperationResult, PdfError};
use scraper::{ElementRef, Html, Selector};
use std::collections::HashMap;
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// Supported input document formats for unified Markdown & RAG chunking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentFormat {
    Pdf,
    Docx,
    Pptx,
    Xlsx,
    Html,
    Epub,
    Csv,
    Json,
    Markdown,
    Txt,
    Xml,
    Png,
    Jpeg,
}

impl DocumentFormat {
    /// Parse an optional user-supplied format string (case-insensitive).
    pub fn from_str_hint(hint: &str) -> Option<Self> {
        match hint.trim().to_ascii_lowercase().as_str() {
            "pdf" => Some(Self::Pdf),
            "docx" => Some(Self::Docx),
            "pptx" => Some(Self::Pptx),
            "xlsx" => Some(Self::Xlsx),
            "html" | "htm" => Some(Self::Html),
            "epub" => Some(Self::Epub),
            "csv" => Some(Self::Csv),
            "json" => Some(Self::Json),
            "md" | "markdown" => Some(Self::Markdown),
            "txt" | "text" => Some(Self::Txt),
            "xml" => Some(Self::Xml),
            "png" => Some(Self::Png),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            _ => None,
        }
    }

    /// Canonical lowercase format name.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Docx => "docx",
            Self::Pptx => "pptx",
            Self::Xlsx => "xlsx",
            Self::Html => "html",
            Self::Epub => "epub",
            Self::Csv => "csv",
            Self::Json => "json",
            Self::Markdown => "markdown",
            Self::Txt => "txt",
            Self::Xml => "xml",
            Self::Png => "png",
            Self::Jpeg => "jpeg",
        }
    }
}

/// Detect the document format from an explicit hint or magic bytes / ZIP structure.
pub fn detect_format(data: &[u8], format_hint: Option<&str>) -> OperationResult<DocumentFormat> {
    if let Some(hint) = format_hint.map(str::trim).filter(|s| !s.is_empty()) {
        return DocumentFormat::from_str_hint(hint).ok_or_else(|| {
            PdfError::InvalidInput(format!(
                "Unsupported format '{}'. Expected one of: pdf, docx, pptx, xlsx, html, epub, csv, json, md, txt, xml, png, jpg, jpeg",
                hint
            ))
        });
    }

    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Ok(DocumentFormat::Png);
    }
    if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Ok(DocumentFormat::Jpeg);
    }

    let trimmed_start = strip_bom_and_ws(data);
    if trimmed_start.starts_with(b"%PDF-") {
        return Ok(DocumentFormat::Pdf);
    }

    // ZIP-based formats: DOCX, PPTX, XLSX, EPUB
    if data.len() >= 4 && &data[..4] == b"PK\x03\x04" {
        if let Ok(mut archive) = ZipArchive::new(Cursor::new(data)) {
            let mut has_word = false;
            let mut has_ppt = false;
            let mut has_xl = false;
            let mut has_epub = false;

            for i in 0..archive.len() {
                if let Ok(file) = archive.by_index(i) {
                    if let Ok(name) = file.name() {
                        if name == "word/document.xml" || name.starts_with("word/") {
                            has_word = true;
                            break;
                        } else if name == "ppt/presentation.xml" || name.starts_with("ppt/slides/") {
                            has_ppt = true;
                            break;
                        } else if name == "xl/workbook.xml" || name.starts_with("xl/worksheets/") {
                            has_xl = true;
                            break;
                        } else if name == "META-INF/container.xml" {
                            has_epub = true;
                        }
                    }
                }
            }

            if has_word {
                return Ok(DocumentFormat::Docx);
            }
            if has_ppt {
                return Ok(DocumentFormat::Pptx);
            }
            if has_xl {
                return Ok(DocumentFormat::Xlsx);
            }
            if has_epub {
                return Ok(DocumentFormat::Epub);
            }
        }
    }

    // HTML heuristic on first 2048 bytes
    let prefix_len = trimmed_start.len().min(2048);
    let prefix = String::from_utf8_lossy(&trimmed_start[..prefix_len]).to_ascii_lowercase();
    if prefix.starts_with("<!doctype html")
        || prefix.starts_with("<html")
        || prefix.starts_with("<head")
        || prefix.starts_with("<body")
        || prefix.contains("<html")
        || (prefix.contains("<body") && prefix.contains("</body>"))
    {
        return Ok(DocumentFormat::Html);
    }

    if prefix.starts_with("<?xml") {
        return Ok(DocumentFormat::Xml);
    }

    Err(PdfError::InvalidInput(
        "Unable to auto-detect document format; pass format explicitly (pdf, docx, pptx, xlsx, html, epub, csv, json, md, txt, xml, png, jpg, jpeg)".to_string(),
    ))
}

fn strip_bom_and_ws(data: &[u8]) -> &[u8] {
    let mut s = data;
    if s.starts_with(&[0xEF, 0xBB, 0xBF]) {
        s = &s[3..];
    }
    while let Some(&b) = s.first() {
        if b.is_ascii_whitespace() {
            s = &s[1..];
        } else {
            break;
        }
    }
    s
}

pub fn to_markdown_with_options(
    data: &[u8],
    format_hint: Option<&str>,
    include_bbox: bool,
) -> OperationResult<String> {
    to_markdown_with_math_options(data, format_hint, include_bbox, false)
}

fn format_equations_markdown(
    equations: &[crate::operations::math_latex::ExtractedEquation],
) -> String {
    if equations.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n\n## Extracted Equations\n\n");
    for eq in equations {
        if let Some(ref num) = eq.equation_number {
            out.push_str(&format!("- (p. {}, {}) {}\n", eq.page, num, eq.latex));
        } else {
            out.push_str(&format!("- (p. {}) {}\n", eq.page, eq.latex));
        }
    }
    out
}

fn format_figures_markdown(
    figures: &[crate::operations::figure_captions::FigureCaptionPair],
) -> String {
    if figures.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n\n## Figures\n\n");
    for fig in figures {
        out.push_str(&format!(
            "- **{}** (page {}): {}\n",
            fig.label, fig.page, fig.caption
        ));
    }
    out
}

pub fn to_markdown_with_math_options(
    data: &[u8],
    format_hint: Option<&str>,
    include_bbox: bool,
    extract_math: bool,
) -> OperationResult<String> {
    to_markdown_with_full_options(data, format_hint, include_bbox, extract_math, false)
}

pub fn to_markdown_with_full_options(
    data: &[u8],
    format_hint: Option<&str>,
    include_bbox: bool,
    extract_math: bool,
    extract_figures: bool,
) -> OperationResult<String> {
    to_markdown_with_page_options(
        data,
        format_hint,
        None,
        include_bbox,
        extract_math,
        extract_figures,
    )
}

pub fn to_markdown_with_page_options(
    data: &[u8],
    format_hint: Option<&str>,
    pages: Option<&[u32]>,
    include_bbox: bool,
    extract_math: bool,
    extract_figures: bool,
) -> OperationResult<String> {
    let pages_spec: Option<String> = pages.map(|p| {
        p.iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(",")
    });
    let mut markdown = to_markdown_bytes_with_pages(data, format_hint, pages_spec.as_deref())?;
    if !include_bbox && !extract_math && !extract_figures {
        return Ok(markdown);
    }
    let fmt = detect_format(data, format_hint)?;
    let equations = if extract_math && fmt == DocumentFormat::Pdf {
        crate::operations::math_latex::extract_equations_bytes(data, pages)?
    } else {
        Vec::new()
    };
    let figures = if extract_figures && fmt == DocumentFormat::Pdf {
        crate::operations::figure_captions::extract_figure_captions_bytes_for_pages(data, pages)?
    } else {
        Vec::new()
    };
    if !include_bbox {
        markdown.push_str(&format_equations_markdown(&equations));
        markdown.push_str(&format_figures_markdown(&figures));
        return Ok(markdown);
    }
    let bboxes: Vec<crate::operations::to_tree::BBox> = if fmt == DocumentFormat::Pdf {
        if let Ok(doc) = crate::operations::repair::RepairOperation::load_document_resilient(data) {
            let total_pages = doc.get_pages().len() as u32;
            (1..=total_pages)
                .filter(|p| pages.map_or(true, |filter| filter.contains(p)))
                .map(|p| crate::operations::to_tree::page_media_box(&doc, p))
                .collect()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };
    let mut payload = serde_json::json!({
        "markdown": markdown,
        "bboxes": bboxes,
    });
    if let Some(obj) = payload.as_object_mut() {
        if extract_math {
            obj.insert(
                "equations".to_string(),
                serde_json::to_value(&equations)
                    .map_err(|e| paperpilot_core::error::PdfError::InvalidFormat(e.to_string()))?,
            );
        }
        if extract_figures {
            obj.insert(
                "figures".to_string(),
                serde_json::to_value(&figures)
                    .map_err(|e| paperpilot_core::error::PdfError::InvalidFormat(e.to_string()))?,
            );
        }
    }
    serde_json::to_string(&payload)
        .map_err(|e| paperpilot_core::error::PdfError::InvalidFormat(e.to_string()))
}

/// Split a Markdown string into per-page slices on page boundaries (`\n\n---\n\n` followed by `# Page ` or at end of document).
pub fn split_markdown_pages(markdown: &str) -> Vec<&str> {
    const SEP: &str = "\n\n---\n\n";
    let mut pages = Vec::new();
    let mut start = 0;
    let mut search_from = 0;
    while let Some(rel_idx) = markdown[search_from..].find(SEP) {
        let idx = search_from + rel_idx;
        let after = &markdown[idx + SEP.len()..];
        if after.starts_with("# Page ") || after.is_empty() {
            pages.push(&markdown[start..idx]);
            start = idx + SEP.len();
        }
        search_from = idx + SEP.len();
    }
    pages.push(&markdown[start..]);
    pages
}

/// Convert any supported document (PDF, DOCX, PPTX, XLSX, HTML, EPUB) to Markdown.
pub fn to_markdown_bytes(data: &[u8], format_hint: Option<&str>) -> OperationResult<String> {
    to_markdown_bytes_with_pages(data, format_hint, None)
}

/// Convert any supported document to per-page Markdown strings, optionally filtering PDF pages (1-based inclusive, e.g. `"1-3,5"`).
pub fn to_markdown_pages_with_pages(
    data: &[u8],
    format_hint: Option<&str>,
    pages: Option<&str>,
) -> OperationResult<Vec<String>> {
    let fmt = detect_format(data, format_hint)?;
    match fmt {
        DocumentFormat::Pdf => {
            let selected_pages: Option<Vec<u32>> = if let Some(spec) = pages {
                let doc = crate::operations::repair::RepairOperation::load_document_resilient(data)
                    .map_err(|e| PdfError::ParseError(e.to_string()))?;
                let total_pages = doc.get_pages().len();
                let parsed =
                    crate::operations::conversion::parse_page_range_1based(spec, total_pages)?;
                Some(parsed.into_iter().map(|p| p as u32).collect())
            } else {
                None
            };
            let (pages, repeating_patterns) =
                run_extract_text_bytes_with_repeating(data, selected_pages.as_deref())?;
            let is_first_page_included = selected_pages
                .as_deref()
                .map(|p| p.first() == Some(&1))
                .unwrap_or(true);
            let is_multipage = pages.len() >= 3;
            Ok(pages
                .into_iter()
                .enumerate()
                .map(|(idx, p)| {
                    let mut cleaned = clean_markdown_output(&p);
                    if is_multipage {
                        cleaned = strip_edge_page_numbers(&cleaned);
                        if !repeating_patterns.is_empty() {
                            cleaned = strip_repeating_header_lines(&cleaned, &repeating_patterns);
                        }
                    }
                    cleaned = crate::operations::conversion::strip_arxiv_margin_stamps(&cleaned);
                    cleaned = crate::operations::conversion::dehyphenate_markdown(&cleaned);
                    if idx == 0 && is_first_page_included {
                        cleaned =
                            crate::operations::conversion::normalize_page1_title_block(&cleaned);
                    }
                    cleaned
                })
                .collect())
        }
        DocumentFormat::Docx => Ok(vec![clean_markdown_output(&docx_to_markdown(data)?)]),
        DocumentFormat::Pptx => Ok(vec![clean_markdown_output(&pptx_to_markdown(data)?)]),
        DocumentFormat::Xlsx => Ok(vec![clean_markdown_output(&xlsx_to_markdown(data)?)]),
        DocumentFormat::Html => Ok(vec![clean_markdown_output(&html_bytes_to_markdown(data)?)]),
        DocumentFormat::Epub => Ok(vec![clean_markdown_output(&epub_to_markdown(data)?)]),
        DocumentFormat::Csv => Ok(vec![clean_markdown_output(&csv_to_markdown(data)?)]),
        DocumentFormat::Json => Ok(vec![clean_markdown_output(&fenced_utf8_to_markdown(data, "json")?)]),
        DocumentFormat::Markdown | DocumentFormat::Txt => {
            Ok(vec![clean_markdown_output(&clean_utf8_text(data)?)])
        }
        DocumentFormat::Xml => Ok(vec![clean_markdown_output(&fenced_utf8_to_markdown(data, "xml")?)]),
        DocumentFormat::Png | DocumentFormat::Jpeg => {
            Ok(vec![clean_markdown_output(&image_to_markdown(data)?)])
        }
    }
}

/// Convert any supported document to Markdown, optionally filtering PDF pages (1-based inclusive, e.g. `"1-3,5"`).
pub fn to_markdown_bytes_with_pages(
    data: &[u8],
    format_hint: Option<&str>,
    pages: Option<&str>,
) -> OperationResult<String> {
    let page_strings = to_markdown_pages_with_pages(data, format_hint, pages)?;
    Ok(page_strings.join("\n\n---\n\n"))
}

fn is_standalone_page_number_line(line: &str) -> bool {
    let trimmed = line.trim();
    let inner = trimmed
        .strip_prefix("**")
        .and_then(|s| s.strip_suffix("**"))
        .unwrap_or(trimmed)
        .trim();
    !inner.is_empty() && inner.len() <= 4 && inner.chars().all(|c| c.is_ascii_digit())
}

fn strip_edge_page_numbers(page_md: &str) -> String {
    page_md
        .lines()
        .filter(|line| !is_standalone_page_number_line(line))
        .collect::<Vec<_>>()
        .join("\n")
}

fn strip_markdown_emphasis_and_heading(line: &str) -> &str {
    let mut s = line.trim();
    s = s.trim_start_matches('#').trim();
    loop {
        if let Some(inner) = s.strip_prefix("**").and_then(|x| x.strip_suffix("**")) {
            s = inner.trim();
        } else if let Some(inner) = s.strip_prefix('*').and_then(|x| x.strip_suffix('*')) {
            s = inner.trim();
        } else if let Some(inner) = s.strip_prefix('_').and_then(|x| x.strip_suffix('_')) {
            s = inner.trim();
        } else {
            break;
        }
    }
    s
}

fn matches_repeating_pattern(
    norm: &str,
    repeating_patterns: &std::collections::HashSet<String>,
) -> bool {
    if repeating_patterns.contains(norm) {
        return true;
    }
    if let Some(rest) = norm.strip_prefix("# ")
        && repeating_patterns.contains(rest.trim())
    {
        return true;
    }
    if let Some(rest) = norm.strip_suffix(" #")
        && repeating_patterns.contains(rest.trim())
    {
        return true;
    }
    false
}

fn strip_repeating_header_lines(
    page_md: &str,
    repeating_patterns: &std::collections::HashSet<String>,
) -> String {
    page_md
        .lines()
        .filter(|line| {
            let inner = strip_markdown_emphasis_and_heading(line);
            let norm = crate::operations::xycut::normalize_digits(inner);
            norm.is_empty() || !matches_repeating_pattern(&norm, repeating_patterns)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn clean_markdown_output(raw: &str) -> String {
    let mut fence_char: Option<char> = None;
    let reconstructed: Vec<String> = raw
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            if let Some(fc) = fence_char {
                if trimmed.chars().take_while(|&c| c == fc).count() >= 3 {
                    fence_char = None;
                }
                return line.to_string();
            }
            if trimmed.starts_with("```") {
                fence_char = Some('`');
                return line.to_string();
            }
            if trimmed.starts_with("~~~") {
                fence_char = Some('~');
                return line.to_string();
            }
            if trimmed.is_empty() || trimmed.starts_with('|') || trimmed == "---" {
                line.to_string()
            } else {
                let reconstructed_trimmed = reconstruct_outside_inline_code(trimmed);
                if reconstructed_trimmed == trimmed {
                    line.to_string()
                } else {
                    let leading_ws: String =
                        line.chars().take_while(|c| c.is_whitespace()).collect();
                    format!("{leading_ws}{reconstructed_trimmed}")
                }
            }
        })
        .collect();
    reconstructed.join("\n")
}

fn reconstruct_outside_inline_code(text: &str) -> String {
    if !text.contains('`') {
        return crate::operations::docast::reconstruct_latex_in_paragraph(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('`') {
        let before = &rest[..start];
        if !before.is_empty() {
            out.push_str(&crate::operations::docast::reconstruct_latex_in_paragraph(before));
        }
        let after_start = &rest[start..];
        let tick_count = after_start.bytes().take_while(|&b| b == b'`').count();
        let fence = &after_start[..tick_count];
        let body = &after_start[tick_count..];
        if let Some(end_rel) = body.find(fence) {
            let code_end = tick_count + end_rel + tick_count;
            out.push_str(&after_start[..code_end]);
            rest = &after_start[code_end..];
        } else {
            out.push_str(after_start);
            rest = "";
            break;
        }
    }
    if !rest.is_empty() {
        out.push_str(&crate::operations::docast::reconstruct_latex_in_paragraph(rest));
    }
    out
}

/// Chunk any supported document (PDF, DOCX, PPTX, XLSX, HTML, EPUB) into RAG chunks.
pub fn chunk_rag_bytes(
    data: &[u8],
    format_hint: Option<&str>,
    options: ChunkOptions,
) -> OperationResult<ChunkResult> {
    let fmt = detect_format(data, format_hint)?;
    if fmt == DocumentFormat::Pdf {
        let mut result = chunk_pdf_bytes(data, options)?;
        for chunk in &mut result.chunks {
            let paras: Vec<String> = chunk
                .text
                .split("\n\n")
                .map(|p| crate::operations::docast::reconstruct_latex_in_paragraph(p))
                .collect();
            chunk.text = paras.join("\n\n");
            chunk.estimated_tokens = crate::operations::pdf_chunk::estimate_tokens(&chunk.text);
        }
        result.total_tokens = result.chunks.iter().map(|c| c.estimated_tokens).sum();
        return Ok(result);
    }

    let md = to_markdown_bytes(data, Some(fmt.as_str()))?;
    Ok(chunk_markdown_text(&md, options))
}

fn chunk_markdown_text(markdown: &str, options: ChunkOptions) -> ChunkResult {
    let target = options.target_tokens.max(1);
    let overlap = options.overlap_tokens.min(target / 2);

    let mut chunks = Vec::new();
    let mut current_headings: Vec<String> = Vec::new();
    let mut buffer_words: Vec<String> = Vec::new();
    let mut page_num: u32 = 1;

    let flush_chunk = |words: &[String],
                       headings: &[String],
                       page: u32,
                       out: &mut Vec<DocumentChunk>| {
        if words.is_empty() {
            return;
        }
        let text = words.join(" ");
        let estimated_tokens = crate::operations::pdf_chunk::estimate_tokens(&text);
        out.push(DocumentChunk {
            chunk_index: out.len(),
            text,
            page_start: page,
            page_end: page,
            estimated_tokens,
            headings_context: headings.to_vec(),
            bbox: None,
        });
    };

    let mut in_fence = false;
    for raw_line in markdown.lines() {
        let line = raw_line.trim();
        if line.starts_with("```") {
            in_fence = !in_fence;
        }
        if !in_fence && line == "---" {
            if !buffer_words.is_empty() {
                flush_chunk(&buffer_words, &current_headings, page_num, &mut chunks);
                buffer_words.clear();
            }
            page_num += 1;
            continue;
        }
        if line.is_empty() {
            continue;
        }
        if !in_fence && line.starts_with('#') {
            if options.break_on_headings && !buffer_words.is_empty() {
                flush_chunk(&buffer_words, &current_headings, page_num, &mut chunks);
                buffer_words.clear();
            }
            let heading_text = line.trim_start_matches('#').trim().to_string();
            if !heading_text.is_empty() {
                current_headings = vec![heading_text];
            }
        }

        for word in line.split_whitespace() {
            buffer_words.push(word.to_string());
            if crate::operations::pdf_chunk::estimate_tokens(&buffer_words.join(" ")) >= target {
                flush_chunk(&buffer_words, &current_headings, page_num, &mut chunks);
                if overlap > 0 && buffer_words.len() > overlap {
                    let tail = buffer_words[buffer_words.len() - overlap..].to_vec();
                    buffer_words = tail;
                } else {
                    buffer_words.clear();
                }
            }
        }
    }

    if !buffer_words.is_empty() {
        flush_chunk(&buffer_words, &current_headings, page_num, &mut chunks);
    }

    let total_chunks = chunks.len();
    let total_tokens = chunks.iter().map(|c| c.estimated_tokens).sum();

    ChunkResult {
        chunks,
        total_chunks,
        total_tokens,
        execution_time_ms: 0.0,
    }
}

fn read_zip_entry_string(archive: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> OperationResult<String> {
    let mut file = archive
        .by_name(name)
        .map_err(|e| PdfError::InvalidInput(format!("Missing ZIP entry '{}': {}", name, e)))?;
    let mut buf = String::new();
    file.read_to_string(&mut buf)
        .map_err(|e| PdfError::InvalidInput(format!("Invalid UTF-8 in '{}': {}", name, e)))?;
    Ok(buf)
}

fn docx_to_markdown(data: &[u8]) -> OperationResult<String> {
    let mut archive = ZipArchive::new(Cursor::new(data))
        .map_err(|e| PdfError::InvalidInput(format!("Invalid DOCX archive: {}", e)))?;
    let xml = read_zip_entry_string(&mut archive, "word/document.xml")?;
    // Expand self-closing <w:p/> and <w:p .../> so HTML5 parsing doesn't nest subsequent paragraphs inside them.
    let mut expanded_xml = String::with_capacity(xml.len());
    let mut rest = xml.as_str();
    while let Some(pos) = rest.find("<w:p") {
        expanded_xml.push_str(&rest[..pos]);
        let after = &rest[pos..];
        let next_char = after.as_bytes().get(4).copied();
        if matches!(next_char, Some(b'>' | b'/' | b' ' | b'\t' | b'\r' | b'\n')) {
            if let Some(gt) = after.find('>') {
                if gt > 0 && after.as_bytes()[gt - 1] == b'/' {
                    expanded_xml.push_str(&after[..gt - 1]);
                    expanded_xml.push_str("></w:p>");
                    rest = &after[gt + 1..];
                    continue;
                }
            }
        }
        expanded_xml.push_str("<w:p");
        rest = &rest[pos + 4..];
    }
    expanded_xml.push_str(rest);

    let doc = Html::parse_fragment(&expanded_xml);
    let p_sel = Selector::parse("w\\:p, p").unwrap();
    let t_sel = Selector::parse("w\\:t, m\\:t, t").unwrap();
    let pstyle_sel = Selector::parse("w\\:pstyle, pstyle").unwrap();

    let mut lines = Vec::new();
    for p in doc.select(&p_sel) {
        let mut text = String::new();
        for t in p.select(&t_sel) {
            text.push_str(&t.text().collect::<String>());
        }
        let trimmed = text.trim();
        if trimmed.is_empty() {
            continue;
        }
        let heading_level = p
            .select(&pstyle_sel)
            .next()
            .and_then(|el| el.value().attr("w:val").or_else(|| el.value().attr("val")))
            .and_then(|val| {
                let lower = val.to_ascii_lowercase();
                if lower.starts_with("heading") {
                    lower.trim_start_matches("heading").trim().parse::<usize>().ok()
                } else if lower == "title" {
                    Some(1)
                } else {
                    None
                }
            });

        if let Some(lvl) = heading_level {
            lines.push(format!("{} {}", "#".repeat(lvl.clamp(1, 6)), trimmed));
        } else {
            lines.push(trimmed.to_string());
        }
    }

    Ok(lines.join("\n\n"))
}

fn pptx_to_markdown(data: &[u8]) -> OperationResult<String> {
    let mut archive = ZipArchive::new(Cursor::new(data))
        .map_err(|e| PdfError::InvalidInput(format!("Invalid PPTX archive: {}", e)))?;

    let mut ordered_slides: Vec<String> = Vec::new();
    if let (Ok(pres_xml), Ok(rels_xml)) = (
        read_zip_entry_string(&mut archive, "ppt/presentation.xml"),
        read_zip_entry_string(&mut archive, "ppt/_rels/presentation.xml.rels"),
    ) {
        let mut rid_to_target = std::collections::HashMap::new();
        let rels_doc = Html::parse_fragment(&rels_xml);
        let rel_sel = Selector::parse("relationship").unwrap();
        for rel in rels_doc.select(&rel_sel) {
            if let (Some(id), Some(target)) = (rel.value().attr("id"), rel.value().attr("target")) {
                let normalized = target.trim_start_matches('/');
                let full_path = if normalized.starts_with("ppt/") {
                    normalized.to_string()
                } else {
                    format!("ppt/{}", normalized.trim_start_matches("./"))
                };
                rid_to_target.insert(id.to_string(), full_path);
            }
        }
        let pres_doc = Html::parse_fragment(&pres_xml);
        let sld_sel = Selector::parse("p\\:sldid, sldid").unwrap();
        for sld in pres_doc.select(&sld_sel) {
            if let Some(rid) = sld.value().attr("r:id").or_else(|| sld.value().attr("id")) {
                if let Some(target) = rid_to_target.get(rid) {
                    if !ordered_slides.contains(target) {
                        ordered_slides.push(target.clone());
                    }
                }
            }
        }
    }

    let slide_names: Vec<(usize, String)> = if !ordered_slides.is_empty() {
        ordered_slides.into_iter().enumerate().collect()
    } else {
        let mut fallback: Vec<(usize, String)> = Vec::new();
        for i in 0..archive.len() {
            if let Ok(file) = archive.by_index(i) {
                if let Ok(name_cow) = file.name() {
                    let name = name_cow.to_string();
                    if name.starts_with("ppt/slides/slide") && name.ends_with(".xml") {
                        let num = name
                            .trim_start_matches("ppt/slides/slide")
                            .trim_end_matches(".xml")
                            .parse::<usize>()
                            .unwrap_or(usize::MAX);
                        fallback.push((num, name));
                    }
                }
            }
        }
        fallback.sort_by_key(|(num, _)| *num);
        fallback
    };

    let t_sel = Selector::parse("a\\:t, t").unwrap();
    let mut sections = Vec::new();
    for (idx, (_, name)) in slide_names.iter().enumerate() {
        let xml = read_zip_entry_string(&mut archive, name)?;
        let doc = Html::parse_fragment(&xml);
        let mut texts = Vec::new();
        for t in doc.select(&t_sel) {
            let s = t.text().collect::<String>();
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                texts.push(trimmed.to_string());
            }
        }
        if !texts.is_empty() {
            sections.push(format!("## Slide {}\n\n{}", idx + 1, texts.join("\n\n")));
        }
    }

    Ok(sections.join("\n\n---\n\n"))
}

fn xlsx_to_markdown(data: &[u8]) -> OperationResult<String> {
    let mut archive = ZipArchive::new(Cursor::new(data))
        .map_err(|e| PdfError::InvalidInput(format!("Invalid XLSX archive: {}", e)))?;

    // Parse shared strings if present
    let mut shared_strings = Vec::new();
    if let Ok(ss_xml) = read_zip_entry_string(&mut archive, "xl/sharedStrings.xml") {
        let doc = Html::parse_fragment(&ss_xml);
        let si_sel = Selector::parse("si").unwrap();
        let t_sel = Selector::parse("t").unwrap();
        for si in doc.select(&si_sel) {
            let text: String = si.select(&t_sel).map(|t| t.text().collect::<String>()).collect();
            shared_strings.push(text);
        }
    }

    // Parse sheet names from workbook.xml
    let mut sheet_names = Vec::new();
    let mut ordered_sheets: Vec<(String, String)> = Vec::new();
    if let Ok(wb_xml) = read_zip_entry_string(&mut archive, "xl/workbook.xml") {
        let mut rid_to_target = std::collections::HashMap::new();
        if let Ok(rels_xml) = read_zip_entry_string(&mut archive, "xl/_rels/workbook.xml.rels") {
            let rels_doc = Html::parse_fragment(&rels_xml);
            let rel_sel = Selector::parse("relationship").unwrap();
            for rel in rels_doc.select(&rel_sel) {
                if let (Some(id), Some(target)) = (rel.value().attr("id"), rel.value().attr("target")) {
                    let normalized = target.trim_start_matches('/');
                    let full_path = if normalized.starts_with("xl/") {
                        normalized.to_string()
                    } else {
                        format!("xl/{}", normalized.trim_start_matches("./"))
                    };
                    rid_to_target.insert(id.to_string(), full_path);
                }
            }
        }
        let doc = Html::parse_fragment(&wb_xml);
        let sheet_sel = Selector::parse("sheet").unwrap();
        for s in doc.select(&sheet_sel) {
            if let Some(name) = s.value().attr("name") {
                sheet_names.push(name.to_string());
                if let Some(rid) = s.value().attr("r:id").or_else(|| s.value().attr("id")) {
                    if let Some(target) = rid_to_target.get(rid) {
                        ordered_sheets.push((name.to_string(), target.clone()));
                    }
                }
            }
        }
    }

    let sheets_to_read: Vec<(String, String)> = if !ordered_sheets.is_empty() {
        ordered_sheets
    } else {
        let mut worksheet_files: Vec<(usize, String)> = Vec::new();
        for i in 0..archive.len() {
            if let Ok(file) = archive.by_index(i) {
                if let Ok(name_cow) = file.name() {
                    let name = name_cow.to_string();
                    if name.starts_with("xl/worksheets/sheet") && name.ends_with(".xml") {
                        let num = name
                            .trim_start_matches("xl/worksheets/sheet")
                            .trim_end_matches(".xml")
                            .parse::<usize>()
                            .unwrap_or(usize::MAX);
                        worksheet_files.push((num, name));
                    }
                }
            }
        }
        worksheet_files.sort_by_key(|(num, _)| *num);
        worksheet_files
            .into_iter()
            .enumerate()
            .map(|(idx, (_, ws_path))| {
                let title = sheet_names
                    .get(idx)
                    .cloned()
                    .unwrap_or_else(|| format!("Sheet {}", idx + 1));
                (title, ws_path)
            })
            .collect()
    };

    let row_sel = Selector::parse("row").unwrap();
    let c_sel = Selector::parse("c").unwrap();
    let v_sel = Selector::parse("v").unwrap();
    let is_sel = Selector::parse("is t").unwrap();

    let mut out_sections = Vec::new();
    for (title, ws_path) in &sheets_to_read {
        let xml = expand_self_closing_c_tags(&read_zip_entry_string(&mut archive, ws_path)?);
        let doc = Html::parse_fragment(&xml);
        let mut rows: Vec<Vec<String>> = Vec::new();

        for row in doc.select(&row_sel) {
            let mut cells: Vec<String> = Vec::new();
            for c in row.select(&c_sel) {
                let cell_type = c.value().attr("t").unwrap_or("");
                let val = if cell_type == "inlineStr" {
                    c.select(&is_sel).map(|t| t.text().collect::<String>()).collect()
                } else if let Some(v) = c.select(&v_sel).next() {
                    let raw = v.text().collect::<String>();
                    if cell_type == "s" {
                        raw.trim()
                            .parse::<usize>()
                            .ok()
                            .and_then(|i| shared_strings.get(i).cloned())
                            .unwrap_or(raw)
                    } else {
                        raw
                    }
                } else {
                    String::new()
                };
                let formatted = val.replace('|', "\\|").trim().to_string();
                let col_idx = c.value().attr("r").and_then(|r| {
                    let letters: String = r.chars().take_while(|ch| ch.is_ascii_alphabetic()).collect();
                    if letters.is_empty() {
                        None
                    } else {
                        let mut idx = 0usize;
                        for ch in letters.bytes() {
                            let val = (ch.to_ascii_uppercase() - b'A') as usize + 1;
                            idx = idx.checked_mul(26)?.checked_add(val)?;
                        }
                        idx.checked_sub(1).filter(|&i| i < 16_384)
                    }
                });
                if let Some(idx) = col_idx {
                    if idx >= cells.len() {
                        cells.resize(idx + 1, String::new());
                    }
                    cells[idx] = formatted;
                } else {
                    cells.push(formatted);
                }
            }
            if cells.iter().any(|c| !c.is_empty()) {
                rows.push(cells);
            }
        }

        if rows.is_empty() {
            continue;
        }

        let col_count = rows.iter().map(|r| r.len()).max().unwrap_or(1);
        let mut table = String::new();
        table.push_str(&format!("## {}\n\n", title));

        for (r_idx, r) in rows.iter().enumerate() {
            let mut padded = r.clone();
            padded.resize(col_count, String::new());
            table.push_str(&format!("| {} |\n", padded.join(" | ")));
            if r_idx == 0 {
                let sep = vec!["---"; col_count].join(" | ");
                table.push_str(&format!("| {} |\n", sep));
            }
        }
        out_sections.push(table.trim_end().to_string());
    }

    Ok(out_sections.join("\n\n"))
}

fn html_bytes_to_markdown(data: &[u8]) -> OperationResult<String> {
    let html_str = String::from_utf8_lossy(data);
    Ok(html_str_to_markdown(&html_str))
}

fn html_str_to_markdown(html_str: &str) -> String {
    use scraper::Node;

    let doc = Html::parse_document(html_str);
    let mut blocks: Vec<String> = Vec::new();
    let mut inline_buf = String::new();

    let flush_inline = |buf: &mut String, out: &mut Vec<String>| {
        let trimmed = buf.split_whitespace().collect::<Vec<_>>().join(" ");
        if !trimmed.is_empty() {
            out.push(trimmed);
        }
        buf.clear();
    };

    fn walk<'a>(
        node: scraper::ElementRef<'a>,
        blocks: &mut Vec<String>,
        inline_buf: &mut String,
        flush_inline: &dyn Fn(&mut String, &mut Vec<String>),
    ) {
        for child in node.children() {
            match child.value() {
                Node::Text(t) => {
                    inline_buf.push_str(&t.text);
                    inline_buf.push(' ');
                }
                Node::Element(el_data) => {
                    let tag = el_data.name();
                    if matches!(tag, "script" | "style" | "head") {
                        continue;
                    }
                    if let Some(el_ref) = scraper::ElementRef::wrap(child) {
                        match tag {
                            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                                flush_inline(inline_buf, blocks);
                                let lvl = tag[1..].parse::<usize>().unwrap_or(1);
                                let text = collect_clean_text(&el_ref);
                                if !text.is_empty() {
                                    blocks.push(format!("{} {}", "#".repeat(lvl), text));
                                }
                            }
                            "p" => {
                                flush_inline(inline_buf, blocks);
                                let text = collect_clean_text(&el_ref);
                                if !text.is_empty() {
                                    blocks.push(text);
                                }
                            }
                            "li" => {
                                flush_inline(inline_buf, blocks);
                                let text = collect_clean_text(&el_ref);
                                if !text.is_empty() {
                                    blocks.push(format!("- {}", text));
                                }
                            }
                            "pre" => {
                                flush_inline(inline_buf, blocks);
                                let text = el_ref.text().collect::<String>();
                                let trimmed = text.trim_end();
                                if !trimmed.is_empty() {
                                    blocks.push(format!("```\n{}\n```", trimmed));
                                }
                            }
                            "table" => {
                                flush_inline(inline_buf, blocks);
                                let md_table = html_table_to_markdown(&el_ref);
                                if !md_table.is_empty() {
                                    blocks.push(md_table);
                                }
                            }
                            _ => {
                                walk(el_ref, blocks, inline_buf, flush_inline);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    walk(doc.root_element(), &mut blocks, &mut inline_buf, &flush_inline);
    flush_inline(&mut inline_buf, &mut blocks);

    blocks.join("\n\n")
}

fn expand_self_closing_c_tags(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(pos) = rest.find("<c") {
        let after = &rest[pos + 2..];
        let is_c_tag = after.is_empty()
            || after.starts_with(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>');
        if !is_c_tag {
            out.push_str(&rest[..pos + 2]);
            rest = after;
            continue;
        }
        if let Some(gt) = rest[pos..].find('>') {
            let tag = &rest[pos..pos + gt + 1];
            if tag.ends_with("/>") {
                out.push_str(&rest[..pos]);
                out.push_str(&tag[..tag.len() - 2]);
                out.push_str("></c>");
            } else {
                out.push_str(&rest[..pos + gt + 1]);
            }
            rest = &rest[pos + gt + 1..];
        } else {
            out.push_str(rest);
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out
}

fn collect_clean_text(el: &ElementRef<'_>) -> String {
    el.text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn html_table_to_markdown(table: &ElementRef<'_>) -> String {
    let tr_sel = Selector::parse("tr").unwrap();
    let cell_sel = Selector::parse("th, td").unwrap();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut pending_rowspans: Vec<(usize, String)> = Vec::new();

    for tr in table.select(&tr_sel) {
        let mut cells: Vec<String> = Vec::new();
        let mut col_idx = 0usize;

        let fill_pending = |col: &mut usize,
                            row_cells: &mut Vec<String>,
                            pending: &mut Vec<(usize, String)>| {
            while *col < pending.len() && pending[*col].0 > 0 {
                row_cells.push(pending[*col].1.clone());
                pending[*col].0 -= 1;
                *col += 1;
            }
        };

        for c in tr.select(&cell_sel) {
            fill_pending(&mut col_idx, &mut cells, &mut pending_rowspans);
            let text = collect_clean_text(&c).replace('|', "\\|");
            let colspan = c
                .value()
                .attr("colspan")
                .and_then(|s| s.trim().parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 64);
            let rowspan = c
                .value()
                .attr("rowspan")
                .and_then(|s| s.trim().parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 64);

            for span_i in 0..colspan {
                let val = if span_i == 0 {
                    text.clone()
                } else {
                    String::new()
                };
                cells.push(val.clone());
                if rowspan > 1 {
                    if col_idx >= pending_rowspans.len() {
                        pending_rowspans.resize(col_idx + 1, (0, String::new()));
                    }
                    pending_rowspans[col_idx] = (rowspan - 1, val);
                }
                col_idx += 1;
            }
        }
        fill_pending(&mut col_idx, &mut cells, &mut pending_rowspans);
        if !cells.is_empty() {
            rows.push(cells);
        }
    }
    if rows.is_empty() {
        return String::new();
    }
    let col_count = rows.iter().map(|r| r.len()).max().unwrap_or(1);
    let mut out = String::new();
    for (idx, r) in rows.iter().enumerate() {
        let mut padded = r.clone();
        padded.resize(col_count, String::new());
        out.push_str(&format!("| {} |\n", padded.join(" | ")));
        if idx == 0 {
            let sep = vec!["---"; col_count].join(" | ");
            out.push_str(&format!("| {} |\n", sep));
        }
    }
    out.trim_end().to_string()
}

fn epub_to_markdown(data: &[u8]) -> OperationResult<String> {
    let mut archive = ZipArchive::new(Cursor::new(data))
        .map_err(|e| PdfError::InvalidInput(format!("Invalid EPUB archive: {}", e)))?;

    let container_xml = read_zip_entry_string(&mut archive, "META-INF/container.xml")?;
    let container_doc = Html::parse_fragment(&container_xml);
    let rootfile_sel = Selector::parse("rootfile").unwrap();
    let opf_path = container_doc
        .select(&rootfile_sel)
        .next()
        .and_then(|el| el.value().attr("full-path"))
        .ok_or_else(|| PdfError::InvalidInput("EPUB missing rootfile in container.xml".to_string()))?
        .to_string();

    let opf_dir = opf_path
        .rsplit_once('/')
        .map(|(dir, _)| format!("{}/", dir))
        .unwrap_or_default();

    let opf_xml = read_zip_entry_string(&mut archive, &opf_path)?;
    let opf_doc = Html::parse_fragment(&opf_xml);

    let item_sel = Selector::parse("manifest item, item").unwrap();
    let mut id_to_href: HashMap<String, String> = HashMap::new();
    for item in opf_doc.select(&item_sel) {
        if let (Some(id), Some(href)) = (item.value().attr("id"), item.value().attr("href")) {
            let combined = format!("{}{}", opf_dir, href);
            let mut parts: Vec<&str> = Vec::new();
            for seg in combined.split('/') {
                match seg {
                    "" | "." => {}
                    ".." => {
                        parts.pop();
                    }
                    s => parts.push(s),
                }
            }
            id_to_href.insert(id.to_string(), parts.join("/"));
        }
    }

    let itemref_sel = Selector::parse("spine itemref, itemref").unwrap();
    let mut chapters = Vec::new();
    for iref in opf_doc.select(&itemref_sel) {
        if let Some(idref) = iref.value().attr("idref") {
            if let Some(href) = id_to_href.get(idref) {
                if let Ok(xhtml) = read_zip_entry_string(&mut archive, href) {
                    let md = html_str_to_markdown(&xhtml);
                    if !md.trim().is_empty() {
                        chapters.push(md);
                    }
                }
            }
        }
    }

    Ok(chapters.join("\n\n---\n\n"))
}

fn clean_utf8_text(data: &[u8]) -> OperationResult<String> {
    let text = std::str::from_utf8(data)
        .map_err(|e| PdfError::InvalidInput(format!("Invalid UTF-8 text: {e}")))?;
    let stripped = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    Ok(stripped.replace("\r\n", "\n").trim().to_string())
}

fn fenced_utf8_to_markdown(data: &[u8], lang: &str) -> OperationResult<String> {
    let text = clean_utf8_text(data)?;
    if text.is_empty() {
        return Ok(String::new());
    }
    Ok(format!("```{lang}\n{text}\n```"))
}

fn parse_csv_records(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    let mut in_quotes = false;

    while let Some(c) = chars.next() {
        match c {
            '"' if in_quotes => {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    current.push('"');
                } else {
                    in_quotes = false;
                }
            }
            '"' if !in_quotes && current.is_empty() => {
                in_quotes = true;
            }
            ',' if !in_quotes => {
                fields.push(current.trim().to_string());
                current.clear();
            }
            '\n' if !in_quotes => {
                fields.push(current.trim().to_string());
                current.clear();
                if fields.iter().any(|f| !f.is_empty()) {
                    rows.push(fields);
                }
                fields = Vec::new();
            }
            '\n' if in_quotes => {
                current.push(' ');
            }
            '\r' => {}
            _ => current.push(c),
        }
    }
    fields.push(current.trim().to_string());
    if fields.iter().any(|f| !f.is_empty()) {
        rows.push(fields);
    }
    rows
}

fn csv_to_markdown(data: &[u8]) -> OperationResult<String> {
    let text = clean_utf8_text(data)?;
    let rows = parse_csv_records(&text);
    if rows.is_empty() {
        return Ok(String::new());
    }
    let col_count = rows.iter().map(Vec::len).max().unwrap_or(0);
    if col_count == 0 {
        return Ok(String::new());
    }

    let mut out = Vec::with_capacity(rows.len() + 1);
    for (idx, row) in rows.iter().enumerate() {
        let mut cells = Vec::with_capacity(col_count);
        for c in 0..col_count {
            let val = row.get(c).map(String::as_str).unwrap_or("");
            cells.push(val.replace('|', "\\|"));
        }
        out.push(format!("| {} |", cells.join(" | ")));
        if idx == 0 {
            let sep = vec!["---"; col_count].join(" | ");
            out.push(format!("| {sep} |"));
        }
    }
    Ok(out.join("\n"))
}

#[cfg(feature = "ocr")]
fn image_to_markdown(data: &[u8]) -> OperationResult<String> {
    crate::operations::ocr_image::ocr_image_bytes(
        data,
        &crate::operations::ocr_image::OcrImageOptions::default(),
    )
}

#[cfg(not(feature = "ocr"))]
fn image_to_markdown(_data: &[u8]) -> OperationResult<String> {
    Err(PdfError::InvalidInput(
        "OCR feature is not enabled; rebuild with --features ocr to extract text from PNG/JPEG images"
            .to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default();
            for (name, content) in entries {
                zip.start_file(*name, opts).unwrap();
                zip.write_all(content).unwrap();
            }
            zip.finish().unwrap();
        }
        buf.into_inner()
    }

    #[test]
    fn test_detect_format_magic_bytes() {
        assert_eq!(detect_format(b"%PDF-1.7\n...", None).unwrap(), DocumentFormat::Pdf);
        assert_eq!(
            detect_format(b"<!DOCTYPE html><html><body><p>Hi</p></body></html>", None).unwrap(),
            DocumentFormat::Html
        );
        let docx = make_zip(&[("word/document.xml", b"<w:document/>")]);
        assert_eq!(detect_format(&docx, None).unwrap(), DocumentFormat::Docx);

        let pptx = make_zip(&[("ppt/slides/slide1.xml", b"<p:sld/>")]);
        assert_eq!(detect_format(&pptx, None).unwrap(), DocumentFormat::Pptx);

        let xlsx = make_zip(&[("xl/workbook.xml", b"<workbook/>")]);
        assert_eq!(detect_format(&xlsx, None).unwrap(), DocumentFormat::Xlsx);

        let epub = make_zip(&[("META-INF/container.xml", b"<container/>")]);
        assert_eq!(detect_format(&epub, None).unwrap(), DocumentFormat::Epub);
    }

    #[test]
    fn test_html_to_markdown_and_chunk_rag() {
        let html = b"<html><body><h1>Title</h1><p>Hello world from PaperPilot.</p></body></html>";
        let md = to_markdown_bytes(html, None).unwrap();
        assert!(md.contains("# Title"));
        assert!(md.contains("Hello world from PaperPilot."));

        let chunks = chunk_rag_bytes(html, Some("html"), ChunkOptions::default()).unwrap();
        assert_eq!(chunks.total_chunks, 1);
        assert_eq!(chunks.chunks[0].headings_context, vec!["Title".to_string()]);
    }

    #[test]
    fn test_docx_pptx_xlsx_epub_to_markdown() {
        let docx = make_zip(&[(
            "word/document.xml",
            br#"<w:document><w:body><w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Docx Title</w:t></w:r></w:p><w:p><w:r><w:t>Body text</w:t></w:r></w:p></w:body></w:document>"#,
        )]);
        let md = to_markdown_bytes(&docx, None).unwrap();
        assert!(md.contains("# Docx Title"));
        assert!(md.contains("Body text"));

        let pptx = make_zip(&[(
            "ppt/slides/slide1.xml",
            br#"<p:sld><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Slide One</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>"#,
        )]);
        let p_md = to_markdown_bytes(&pptx, None).unwrap();
        assert!(p_md.contains("## Slide 1"));
        assert!(p_md.contains("Slide One"));

        let xlsx = make_zip(&[
            ("xl/workbook.xml", br#"<workbook><sheets><sheet name="Sales" sheetId="1"/></sheets></workbook>"#),
            ("xl/sharedStrings.xml", br#"<sst><si><t>Item</t></si><si><t>Qty</t></si><si><t>Pen</t></si></sst>"#),
            ("xl/worksheets/sheet1.xml", br#"<worksheet><sheetData><row><c t="s"><v>0</v></c><c t="s"><v>1</v></c></row><row><c t="s"><v>2</v></c><c><v>10</v></c></row></sheetData></worksheet>"#),
        ]);
        let x_md = to_markdown_bytes(&xlsx, None).unwrap();
        assert!(x_md.contains("## Sales"));
        assert!(x_md.contains("| Item | Qty |"));
        assert!(x_md.contains("| Pen | 10 |"));

        let epub = make_zip(&[
            ("META-INF/container.xml", br#"<container><rootfiles><rootfile full-path="OEBPS/content.opf"/></rootfiles></container>"#),
            ("OEBPS/content.opf", br#"<package><manifest><item id="ch1" href="ch1.xhtml"/></manifest><spine><itemref idref="ch1"/></spine></package>"#),
            ("OEBPS/ch1.xhtml", br#"<html><body><h1>Chapter 1</h1><p>Once upon a time.</p></body></html>"#),
        ]);
        let e_md = to_markdown_bytes(&epub, None).unwrap();
        assert!(e_md.contains("# Chapter 1"));
        assert!(e_md.contains("Once upon a time."));
    }

    #[test]
    fn test_text_structured_and_image_formats() {
        let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
        assert_eq!(detect_format(png, None).unwrap(), DocumentFormat::Png);
        assert_eq!(detect_format(b"x", Some("png")).unwrap(), DocumentFormat::Png);

        let jpg = b"\xff\xd8\xff\xe0\x00\x10JFIF";
        assert_eq!(detect_format(jpg, None).unwrap(), DocumentFormat::Jpeg);
        assert_eq!(detect_format(b"x", Some("jpg")).unwrap(), DocumentFormat::Jpeg);
        assert_eq!(detect_format(b"x", Some("jpeg")).unwrap(), DocumentFormat::Jpeg);

        let csv_md = to_markdown_bytes(b"name,score\n\"Alice, B\",95\nBob,88", Some("csv")).unwrap();
        assert!(csv_md.contains("| name | score |"));
        assert!(csv_md.contains("| --- | --- |"));
        assert!(csv_md.contains("| Alice, B | 95 |"));
        assert!(csv_md.contains("| Bob | 88 |"));

        let json_md = to_markdown_bytes(b"{\"key\": \"value\"}", Some("json")).unwrap();
        assert!(json_md.starts_with("```json\n"));
        assert!(json_md.contains("\"key\": \"value\""));
        assert!(json_md.ends_with("\n```"));

        let md_out = to_markdown_bytes(b"\xef\xbb\xbf# Heading\r\nBody", Some("md")).unwrap();
        assert_eq!(md_out, "# Heading\nBody");

        let txt_out = to_markdown_bytes(b"Plain text line", Some("txt")).unwrap();
        assert_eq!(txt_out, "Plain text line");

        let xml_bytes = b"<?xml version=\"1.0\"?><root><item>1</item></root>";
        assert_eq!(detect_format(xml_bytes, None).unwrap(), DocumentFormat::Xml);
        let xml_md = to_markdown_bytes(xml_bytes, None).unwrap();
        assert!(xml_md.starts_with("```xml\n"));
        assert!(xml_md.contains("<root><item>1</item></root>"));
        assert!(xml_md.ends_with("\n```"));
    }

    #[test]
    fn test_to_markdown_with_options_include_bbox() {
        let legacy = to_markdown_bytes(b"# Hello\nWorld", Some("md")).unwrap();
        let opt_false = to_markdown_with_options(b"# Hello\nWorld", Some("md"), false).unwrap();
        assert_eq!(legacy, opt_false, "include_bbox=false must be byte-identical");

        let txt_json = to_markdown_with_options(b"Plain text", Some("txt"), true).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&txt_json).unwrap();
        assert_eq!(parsed["markdown"], "Plain text");
        assert!(parsed["bboxes"].is_array());

        let pdf_bytes = include_bytes!("../../../tests/fixtures/simple.pdf");
        let pdf_legacy = to_markdown_bytes(pdf_bytes, Some("pdf")).unwrap();
        let pdf_opt_false = to_markdown_with_options(pdf_bytes, Some("pdf"), false).unwrap();
        assert_eq!(pdf_legacy, pdf_opt_false, "PDF include_bbox=false must be byte-identical");

        let pdf_json = to_markdown_with_options(pdf_bytes, Some("pdf"), true).unwrap();
        let parsed_pdf: serde_json::Value = serde_json::from_str(&pdf_json).unwrap();
        assert!(parsed_pdf["markdown"].is_string());
        let bboxes = parsed_pdf["bboxes"].as_array().expect("bboxes must be array");
        assert!(!bboxes.is_empty(), "PDF should emit at least one page bbox");
        for bbox in bboxes {
            let page = bbox["page"].as_u64().expect("page must be u64");
            let x = bbox["x"].as_f64().expect("x must be f64");
            let y = bbox["y"].as_f64().expect("y must be f64");
            let w = bbox["w"].as_f64().expect("w must be f64");
            let h = bbox["h"].as_f64().expect("h must be f64");
            assert!(page >= 1, "page must be 1-indexed");
            assert!(x.is_finite() && y.is_finite());
            assert!(w.is_finite() && w >= 0.0);
            assert!(h.is_finite() && h >= 0.0);
        }
    }

    #[test]
    fn test_to_markdown_with_math_options_extract_math() {
        let pdf_bytes = include_bytes!("../../../tests/fixtures/math/1706.03762.pdf");
        let legacy = to_markdown_bytes(pdf_bytes, Some("pdf")).unwrap();
        let opt_false = to_markdown_with_math_options(pdf_bytes, Some("pdf"), false, false).unwrap();
        assert_eq!(legacy, opt_false, "extract_math=false must be byte-identical");

        let opt_math = to_markdown_with_math_options(pdf_bytes, Some("pdf"), false, true).unwrap();
        assert!(
            opt_math.starts_with(&legacy),
            "extract_math=true must preserve existing markdown output"
        );
        assert!(
            opt_math.contains("## Extracted Equations"),
            "extract_math=true must append '## Extracted Equations' on math PDF"
        );

        let opt_both = to_markdown_with_math_options(pdf_bytes, Some("pdf"), true, true).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&opt_both).unwrap();
        assert!(parsed["markdown"].is_string());
        assert!(parsed["bboxes"].is_array());
        let equations = parsed["equations"]
            .as_array()
            .expect("equations must be array when extract_math=true and include_bbox=true");
        assert!(!equations.is_empty(), "math PDF should emit at least one equation");
    }

    #[test]
    fn test_to_markdown_with_full_options_extract_figures() {
        let pdf_bytes = include_bytes!("../../../tests/fixtures/math/1706.03762.pdf");
        let legacy = to_markdown_bytes(pdf_bytes, Some("pdf")).unwrap();
        let opt_false =
            to_markdown_with_full_options(pdf_bytes, Some("pdf"), false, false, false).unwrap();
        assert_eq!(
            legacy, opt_false,
            "extract_figures=false must be byte-identical"
        );

        let opt_figs =
            to_markdown_with_full_options(pdf_bytes, Some("pdf"), false, false, true).unwrap();
        assert!(
            opt_figs.starts_with(&legacy),
            "extract_figures=true must preserve existing markdown output"
        );
        assert!(
            opt_figs.contains("## Figures"),
            "extract_figures=true must append '## Figures' on PDF with figures"
        );
        assert!(
            opt_figs.contains("Figure 1") && opt_figs.contains("Figure 2"),
            "extract_figures=true must find Figure 1 and Figure 2 in 1706.03762.pdf"
        );

        let opt_both =
            to_markdown_with_full_options(pdf_bytes, Some("pdf"), true, false, true).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&opt_both).unwrap();
        assert!(parsed["markdown"].is_string());
        assert!(parsed["bboxes"].is_array());
        let figures = parsed["figures"]
            .as_array()
            .expect("figures must be array when extract_figures=true and include_bbox=true");
        assert!(
            figures.len() >= 2,
            "1706.03762.pdf should emit at least 2 figures"
        );
    }

    #[test]
    fn test_to_markdown_with_page_options_filters_math_and_figures() {
        let pdf_bytes = include_bytes!("../../../tests/fixtures/math/1706.03762.pdf");
        let out = to_markdown_with_page_options(
            pdf_bytes,
            Some("pdf"),
            Some(&[3]),
            true,
            true,
            true,
        )
        .unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&out).unwrap();
        let figs = parsed["figures"].as_array().expect("figures array");
        assert!(!figs.is_empty(), "page 3 has Figure 1");
        assert!(
            figs.iter().all(|f| f["page"].as_u64() == Some(3)),
            "figures must be filtered to page 3"
        );
        let eqs = parsed["equations"].as_array().expect("equations array");
        assert!(
            eqs.iter().all(|e| e["page"].as_u64() == Some(3)),
            "equations must be filtered to page 3"
        );
    }
}
