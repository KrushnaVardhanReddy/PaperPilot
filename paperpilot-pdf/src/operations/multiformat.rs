//! Unified multi-format document ingestion (`to_markdown` & `chunk_rag`).
//!
//! Supports PDF, DOCX, PPTX, XLSX, HTML, and EPUB via magic-byte / ZIP-entry
//! auto-detection or an explicit `format` hint.

use crate::operations::extract_text::run_extract_text_bytes;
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
    let markdown = to_markdown_bytes(data, format_hint)?;
    if !include_bbox {
        return Ok(markdown);
    }
    let fmt = detect_format(data, format_hint)?;
    let bboxes: Vec<crate::operations::to_tree::BBox> = if fmt == DocumentFormat::Pdf {
        if let Ok(doc) = lopdf::Document::load_mem(data) {
            let total_pages = doc.get_pages().len() as u32;
            (1..=total_pages)
                .map(|p| crate::operations::to_tree::page_media_box(&doc, p))
                .collect()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };
    let payload = serde_json::json!({
        "markdown": markdown,
        "bboxes": bboxes,
    });
    serde_json::to_string(&payload)
        .map_err(|e| paperpilot_core::error::PdfError::InvalidFormat(e.to_string()))
}

/// Convert any supported document (PDF, DOCX, PPTX, XLSX, HTML, EPUB) to Markdown.
pub fn to_markdown_bytes(data: &[u8], format_hint: Option<&str>) -> OperationResult<String> {
    let fmt = detect_format(data, format_hint)?;
    let raw = match fmt {
        DocumentFormat::Pdf => {
            let pages = run_extract_text_bytes(data, None)?;
            pages.join("\n\n---\n\n")
        }
        DocumentFormat::Docx => docx_to_markdown(data)?,
        DocumentFormat::Pptx => pptx_to_markdown(data)?,
        DocumentFormat::Xlsx => xlsx_to_markdown(data)?,
        DocumentFormat::Html => html_bytes_to_markdown(data)?,
        DocumentFormat::Epub => epub_to_markdown(data)?,
        DocumentFormat::Csv => csv_to_markdown(data)?,
        DocumentFormat::Json => fenced_utf8_to_markdown(data, "json")?,
        DocumentFormat::Markdown | DocumentFormat::Txt => clean_utf8_text(data)?,
        DocumentFormat::Xml => fenced_utf8_to_markdown(data, "xml")?,
        DocumentFormat::Png | DocumentFormat::Jpeg => image_to_markdown(data)?,
    };

    let reconstructed: Vec<String> = raw
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty()
                || trimmed.starts_with('|')
                || trimmed.starts_with("```")
                || trimmed == "---"
            {
                line.to_string()
            } else {
                crate::operations::docast::reconstruct_latex_in_paragraph(trimmed)
            }
        })
        .collect();
    Ok(reconstructed.join("\n"))
}

/// Chunk any supported document (PDF, DOCX, PPTX, XLSX, HTML, EPUB) into RAG chunks.
pub fn chunk_rag_bytes(
    data: &[u8],
    format_hint: Option<&str>,
    options: ChunkOptions,
) -> OperationResult<ChunkResult> {
    let fmt = detect_format(data, format_hint)?;
    if fmt == DocumentFormat::Pdf {
        return chunk_pdf_bytes(data, options);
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
        let estimated_tokens = words.len();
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

    for raw_line in markdown.lines() {
        let line = raw_line.trim();
        if line == "---" {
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
        if line.starts_with('#') {
            if !buffer_words.is_empty() {
                flush_chunk(&buffer_words, &current_headings, page_num, &mut chunks);
                buffer_words.clear();
            }
            let heading_text = line.trim_start_matches('#').trim().to_string();
            if !heading_text.is_empty() {
                current_headings = vec![heading_text];
            }
            continue;
        }

        for word in line.split_whitespace() {
            buffer_words.push(word.to_string());
            if buffer_words.len() >= target {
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
    let doc = Html::parse_fragment(&xml);
    let p_sel = Selector::parse("w\\:p, p").unwrap();
    let t_sel = Selector::parse("w\\:t, t").unwrap();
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

    let mut slide_names: Vec<(usize, String)> = Vec::new();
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
                slide_names.push((num, name));
                }
            }
        }
    }
    slide_names.sort_by_key(|(num, _)| *num);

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
    if let Ok(wb_xml) = read_zip_entry_string(&mut archive, "xl/workbook.xml") {
        let doc = Html::parse_fragment(&wb_xml);
        let sheet_sel = Selector::parse("sheet").unwrap();
        for s in doc.select(&sheet_sel) {
            if let Some(name) = s.value().attr("name") {
                sheet_names.push(name.to_string());
            }
        }
    }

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

    let row_sel = Selector::parse("row").unwrap();
    let c_sel = Selector::parse("c").unwrap();
    let v_sel = Selector::parse("v").unwrap();
    let is_sel = Selector::parse("is t").unwrap();

    let mut out_sections = Vec::new();
    for (idx, (_, ws_path)) in worksheet_files.iter().enumerate() {
        let xml = read_zip_entry_string(&mut archive, ws_path)?;
        let doc = Html::parse_fragment(&xml);
        let mut rows: Vec<Vec<String>> = Vec::new();

        for row in doc.select(&row_sel) {
            let mut cells = Vec::new();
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
                cells.push(val.replace('|', "\\|").trim().to_string());
            }
            if cells.iter().any(|c| !c.is_empty()) {
                rows.push(cells);
            }
        }

        if rows.is_empty() {
            continue;
        }
        let title = sheet_names
            .get(idx)
            .cloned()
            .unwrap_or_else(|| format!("Sheet {}", idx + 1));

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
    let doc = Html::parse_document(html_str);
    let block_sel = Selector::parse("h1, h2, h3, h4, h5, h6, p, li, pre, table").unwrap();
    let mut blocks = Vec::new();

    for el in doc.select(&block_sel) {
        let tag = el.value().name();
        // Skip nested <p> or <li> inside <table> to avoid duplicate output
        if tag != "table" && el.ancestors().any(|a| a.value().as_element().is_some_and(|e| e.name() == "table")) {
            continue;
        }
        match tag {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let lvl = tag[1..].parse::<usize>().unwrap_or(1);
                let text = collect_clean_text(&el);
                if !text.is_empty() {
                    blocks.push(format!("{} {}", "#".repeat(lvl), text));
                }
            }
            "p" => {
                let text = collect_clean_text(&el);
                if !text.is_empty() {
                    blocks.push(text);
                }
            }
            "li" => {
                let text = collect_clean_text(&el);
                if !text.is_empty() {
                    blocks.push(format!("- {}", text));
                }
            }
            "pre" => {
                let text = el.text().collect::<String>();
                let trimmed = text.trim_end();
                if !trimmed.is_empty() {
                    blocks.push(format!("```\n{}\n```", trimmed));
                }
            }
            "table" => {
                let md_table = html_table_to_markdown(&el);
                if !md_table.is_empty() {
                    blocks.push(md_table);
                }
            }
            _ => {}
        }
    }

    if blocks.is_empty() {
        // Fallback: plain text
        doc.root_element()
            .text()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        blocks.join("\n\n")
    }
}

fn collect_clean_text(el: &ElementRef<'_>) -> String {
    el.text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn html_table_to_markdown(table: &ElementRef<'_>) -> String {
    let tr_sel = Selector::parse("tr").unwrap();
    let cell_sel = Selector::parse("th, td").unwrap();
    let mut rows: Vec<Vec<String>> = Vec::new();
    for tr in table.select(&tr_sel) {
        let cells: Vec<String> = tr
            .select(&cell_sel)
            .map(|c| collect_clean_text(&c).replace('|', "\\|"))
            .collect();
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
            id_to_href.insert(id.to_string(), format!("{}{}", opf_dir, href));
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

fn parse_csv_row(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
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
            _ => current.push(c),
        }
    }
    fields.push(current.trim().to_string());
    fields
}

fn csv_to_markdown(data: &[u8]) -> OperationResult<String> {
    let text = clean_utf8_text(data)?;
    let rows: Vec<Vec<String>> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_csv_row)
        .collect();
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
}
