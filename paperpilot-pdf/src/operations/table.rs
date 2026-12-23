#![allow(clippy::collapsible_if)]
#![allow(clippy::collapsible_match)]

use crate::document::LopdfDocument;
use crate::operations::conversion::PdfToHtmlOperation;
use paperpilot_core::error::PdfError;
use paperpilot_core::traits::{PdfDocument, PdfOperation};
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableExtractOptions {
    #[serde(default = "default_pages")]
    pub pages: String,
    #[serde(default = "default_format")]
    pub format: String, // "json" or "csv"
    #[serde(default = "default_confidence")]
    pub min_confidence: f32,
    #[serde(default)]
    pub include_bbox: bool,
}

impl Default for TableExtractOptions {
    fn default() -> Self {
        Self {
            pages: default_pages(),
            format: default_format(),
            min_confidence: default_confidence(),
            include_bbox: false,
        }
    }
}

fn default_pages() -> String {
    "all".to_string()
}
fn default_format() -> String {
    "json".to_string()
}
fn default_confidence() -> f32 {
    0.5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedTable {
    pub page: u32,
    pub table_index: usize,
    pub bbox: [f32; 4],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbox_citation: Option<crate::operations::to_tree::BBox>,
    pub rows: usize,
    pub cols: usize,
    pub headers: Vec<String>,
    pub data: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableExtractResult {
    pub total_tables: usize,
    pub tables: Vec<ExtractedTable>,
    pub csv_output: Option<String>,
}

fn is_page_selected(page_num: u32, pages_filter: &str) -> bool {
    if pages_filter.trim().is_empty() || pages_filter.eq_ignore_ascii_case("all") {
        return true;
    }
    for range in pages_filter.split(',') {
        let parts: Vec<&str> = range.split('-').collect();
        if parts.len() == 1 {
            if let Ok(p) = parts[0].trim().parse::<u32>() {
                if p == page_num {
                    return true;
                }
            }
        } else if parts.len() == 2 {
            if let (Ok(start), Ok(end)) = (
                parts[0].trim().parse::<u32>(),
                parts[1].trim().parse::<u32>(),
            ) {
                if page_num >= start && page_num <= end {
                    return true;
                }
            }
        }
    }
    false
}

pub fn extract_tables_source(
    source: std::sync::Arc<paperpilot_core::document_source::DocumentSource>,
    options: &TableExtractOptions,
) -> Result<TableExtractResult, PdfError> {
    if source.is_empty() {
        return Ok(TableExtractResult {
            total_tables: 0,
            tables: Vec::new(),
            csv_output: if options.format.to_lowercase() == "csv" {
                Some(String::new())
            } else {
                None
            },
        });
    }

    let mut lopdf_doc = match LopdfDocument::from_shared_source(source) {
        Ok(doc) => doc,
        Err(_) => {
            return Ok(TableExtractResult {
                total_tables: 0,
                tables: Vec::new(),
                csv_output: if options.format.to_lowercase() == "csv" {
                    Some(String::new())
                } else {
                    None
                },
            });
        }
    };

    extract_tables_document(&mut lopdf_doc, options)
}

pub fn extract_tables_bytes(
    input_bytes: &[u8],
    options: &TableExtractOptions,
) -> Result<TableExtractResult, PdfError> {
    if input_bytes.is_empty() {
        return Ok(TableExtractResult {
            total_tables: 0,
            tables: Vec::new(),
            csv_output: if options.format.to_lowercase() == "csv" {
                Some(String::new())
            } else {
                None
            },
        });
    }

    let mut lopdf_doc = match LopdfDocument::from_bytes(input_bytes) {
        Ok(doc) => doc,
        Err(_) => {
            return Ok(TableExtractResult {
                total_tables: 0,
                tables: Vec::new(),
                csv_output: if options.format.to_lowercase() == "csv" {
                    Some(String::new())
                } else {
                    None
                },
            });
        }
    };

    extract_tables_document(&mut lopdf_doc, options)
}

fn extract_tables_document(
    lopdf_doc: &mut LopdfDocument,
    options: &TableExtractOptions,
) -> Result<TableExtractResult, PdfError> {
    let html_op = PdfToHtmlOperation::without_images();
    html_op.execute(lopdf_doc)?;
    let html = {
        let guard = html_op
            .extracted_html
            .lock()
            .map_err(|_| PdfError::Other("HTML mutex poisoned".to_string()))?;
        guard.clone().unwrap_or_default()
    };

    let mut tables = extract_tables_from_html(&html, options);

    if lopdf_doc.is_safe_for_pdf_oxide() {
        if let Some(bytes) = lopdf_doc.source_bytes() {
            let total = lopdf_doc.page_count().unwrap_or(0) as u32;
            let selected_pages: Vec<u32> = (1..=total)
                .filter(|&p| is_page_selected(p, &options.pages))
                .collect();

            if !selected_pages.is_empty() {
                if let Ok(mut pdf) = pdf_oxide::api::Pdf::from_bytes(bytes.to_vec()) {
                    let mut page_spans_cache: std::collections::HashMap<
                        u32,
                        Vec<pdf_oxide::layout::TextSpan>,
                    > = std::collections::HashMap::new();

                    let mut html_by_page: std::collections::HashMap<u32, Vec<ExtractedTable>> =
                        std::collections::HashMap::new();
                    for t in tables {
                        html_by_page.entry(t.page).or_default().push(t);
                    }

                    let mut merged: Vec<ExtractedTable> = Vec::new();
                    let mut next_table_index: usize = 0;

                    for page_num in selected_pages {
                        let spans = page_spans_cache.entry(page_num).or_insert_with(|| {
                            if page_num == 0 {
                                return Vec::new();
                            }
                            pdf.extract_spans((page_num - 1) as usize)
                                .unwrap_or_default()
                        });

                        let coord_page = if spans.is_empty() {
                            Vec::new()
                        } else {
                            crate::operations::table_coords::extract_tables_from_spans(
                                page_num,
                                spans,
                                &mut next_table_index,
                            )
                        };

                        let html_page = html_by_page.remove(&page_num).unwrap_or_default();
                        if coord_page.is_empty() {
                            let mut kept = html_page;
                            if options.include_bbox && !spans.is_empty() {
                                for t in &mut kept {
                                    if let Some(bbox) = compute_table_bbox_from_spans(t, spans) {
                                        t.bbox = bbox;
                                    }
                                }
                            }
                            merged.extend(kept);
                        } else if html_page.is_empty()
                            || (options.include_bbox
                                && page_html_has_identical_bboxes(&html_page)
                                && coords_have_distinct_bboxes(&coord_page))
                        {
                            merged.extend(coord_page);
                        } else {
                            let coord_has_avgrank = coord_page.iter().any(table_has_avgrank);
                            let mut used_coord = vec![false; coord_page.len()];
                            for (h_idx, mut ht) in html_page.into_iter().enumerate() {
                                let needs_replace = html_table_looks_degraded(&ht)
                                    || (coord_has_avgrank && !table_has_avgrank(&ht));
                                if needs_replace {
                                    let matched_idx = coord_page
                                        .iter()
                                        .enumerate()
                                        .position(|(c_idx, ct)| {
                                            !used_coord[c_idx]
                                                && (c_idx == h_idx
                                                    || tables_share_tokens(&ht, ct))
                                        });
                                    if let Some(c_idx) = matched_idx {
                                        used_coord[c_idx] = true;
                                        merged.push(coord_page[c_idx].clone());
                                        continue;
                                    }
                                }
                                if options.include_bbox && !spans.is_empty() {
                                    if let Some(bbox) = compute_table_bbox_from_spans(&ht, spans) {
                                        ht.bbox = bbox;
                                    }
                                }
                                merged.push(ht);
                            }
                        }
                    }

                    for (idx, t) in merged.iter_mut().enumerate() {
                        t.table_index = idx + 1;
                    }
                    tables = merged;
                }
            }
        }
    }

    if options.include_bbox {
        for t in &mut tables {
            let is_placeholder = t.bbox == [0.0, 0.0, 612.0, 792.0];
            if t.bbox_citation.is_none()
                && !is_placeholder
                && t.bbox[2] > 0.0
                && t.bbox[3] > 0.0
            {
                t.bbox_citation = Some(crate::operations::to_tree::BBox {
                    page: t.page as usize,
                    x: t.bbox[0],
                    y: t.bbox[1],
                    w: t.bbox[2],
                    h: t.bbox[3],
                });
            }
        }
    } else {
        for t in &mut tables {
            t.bbox_citation = None;
        }
    }

    let csv_output = if options.format.to_lowercase() == "csv" {
        Some(serialize_tables_to_csv(&tables))
    } else {
        None
    };

    Ok(TableExtractResult {
        total_tables: tables.len(),
        tables,
        csv_output,
    })
}

fn table_has_avgrank(table: &ExtractedTable) -> bool {
    table
        .headers
        .iter()
        .chain(table.data.iter().flat_map(|r| r.iter()))
        .any(|cell| {
            let lower = cell.to_ascii_lowercase();
            lower.contains("avgrank") || lower.contains("avg rank")
        })
}

fn html_table_looks_degraded(table: &ExtractedTable) -> bool {
    if row_looks_like_data(&table.headers) {
        return true;
    }
    table.headers.iter().any(|h| {
        let trimmed = h.trim();
        let word_count = trimmed.split_whitespace().count();
        trimmed.len() > 60 || word_count > 8
    })
}

fn bboxes_nearly_equal(a: [f32; 4], b: [f32; 4]) -> bool {
    (a[0] - b[0]).abs() <= 1.0
        && (a[1] - b[1]).abs() <= 1.0
        && (a[2] - b[2]).abs() <= 1.0
        && (a[3] - b[3]).abs() <= 1.0
}

fn page_html_has_identical_bboxes(page_tables: &[ExtractedTable]) -> bool {
    if page_tables.len() < 2 {
        return false;
    }
    let placeholder = [0.0, 0.0, 612.0, 792.0];
    if page_tables.iter().all(|t| t.bbox == placeholder) {
        return true;
    }
    for i in 0..page_tables.len() {
        for j in (i + 1)..page_tables.len() {
            if bboxes_nearly_equal(page_tables[i].bbox, page_tables[j].bbox) {
                return true;
            }
        }
    }
    false
}

fn coords_have_distinct_bboxes(coord_tables: &[ExtractedTable]) -> bool {
    if coord_tables.len() < 2 {
        return false;
    }
    for i in 0..coord_tables.len() {
        for j in (i + 1)..coord_tables.len() {
            if bboxes_nearly_equal(coord_tables[i].bbox, coord_tables[j].bbox) {
                return false;
            }
        }
    }
    true
}

fn tables_share_tokens(a: &ExtractedTable, b: &ExtractedTable) -> bool {
    let mut a_tokens: std::collections::HashSet<String> = std::collections::HashSet::new();
    for cell in &a.headers {
        for tok in cell.split_whitespace() {
            if is_significant_table_token(tok) {
                a_tokens.insert(tok.to_ascii_lowercase());
            }
        }
    }
    if a_tokens.is_empty() {
        return false;
    }
    for cell in &b.headers {
        for tok in cell.split_whitespace() {
            if is_significant_table_token(tok) && a_tokens.contains(&tok.to_ascii_lowercase()) {
                return true;
            }
        }
    }
    false
}

#[allow(dead_code)]
fn page_needs_coord_refinement(
    html_tables: &[ExtractedTable],
    coord_tables: &[ExtractedTable],
    include_bbox: bool,
) -> bool {
    if coord_tables.is_empty() {
        return false;
    }
    if html_tables.is_empty() {
        return true;
    }
    if include_bbox
        && page_html_has_identical_bboxes(html_tables)
        && coords_have_distinct_bboxes(coord_tables)
    {
        return true;
    }
    if html_tables.iter().any(html_table_looks_degraded) {
        return true;
    }
    let coord_has_avgrank = coord_tables.iter().any(table_has_avgrank);
    let html_has_avgrank = html_tables.iter().any(table_has_avgrank);
    if coord_has_avgrank && !html_has_avgrank {
        return true;
    }
    false
}

fn is_significant_table_token(tok: &str) -> bool {
    const STOP_WORDS: &[&str] = &[
        "in", "of", "to", "is", "on", "at", "by", "as", "an", "or", "no", "if", "it", "be", "do",
        "go", "so", "up", "we", "us", "he", "me",
    ];
    let lower = tok.to_ascii_lowercase();
    if STOP_WORDS.contains(&lower.as_str()) {
        return false;
    }
    tok.len() >= 3 || tok.chars().any(|c| c.is_ascii_digit())
}

fn compute_table_bbox_from_spans(
    table: &ExtractedTable,
    spans: &[pdf_oxide::layout::TextSpan],
) -> Option<[f32; 4]> {
    let mut tokens: std::collections::HashSet<String> = std::collections::HashSet::new();
    for cell in table
        .headers
        .iter()
        .chain(table.data.iter().flat_map(|r| r.iter()))
    {
        let trimmed = cell.trim();
        if is_significant_table_token(trimmed) {
            tokens.insert(trimmed.to_string());
        }
        for tok in trimmed.split_whitespace() {
            if is_significant_table_token(tok) {
                tokens.insert(tok.to_string());
            }
        }
    }
    if tokens.is_empty() {
        return None;
    }

    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut matched = 0usize;

    for span in spans {
        let text = span.text.trim();
        if text.is_empty() {
            continue;
        }
        let is_match = (is_significant_table_token(text) && tokens.contains(text))
            || text
                .split_whitespace()
                .any(|tok| is_significant_table_token(tok) && tokens.contains(tok));
        if is_match {
            let x0 = span.bbox.x;
            let y0 = span.bbox.y;
            let x1 = x0 + span.bbox.width;
            let y1 = y0 + span.bbox.height;
            if x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite() {
                min_x = min_x.min(x0);
                min_y = min_y.min(y0);
                max_x = max_x.max(x1);
                max_y = max_y.max(y1);
                matched += 1;
            }
        }
    }

    if matched == 0 || max_x <= min_x || max_y <= min_y {
        return None;
    }
    Some([min_x, min_y, max_x - min_x, max_y - min_y])
}

pub(crate) fn extract_tables_from_html(
    html: &str,
    options: &TableExtractOptions,
) -> Vec<ExtractedTable> {
    let parsed_doc = Html::parse_document(html);
    let page_sel = Selector::parse("div.page").unwrap();
    let table_sel = Selector::parse("table").unwrap();
    let tr_sel = Selector::parse("tr").unwrap();
    let cell_sel = Selector::parse("th, td").unwrap();
    let block_sel = Selector::parse("p, div.line, pre").unwrap();

    let mut tables = Vec::new();
    let mut overall_table_index = 0;

    let page_elements: Vec<scraper::ElementRef> = parsed_doc.select(&page_sel).collect();
    if page_elements.is_empty() {
        for table_node in parsed_doc.select(&table_sel) {
            tables.extend(parse_html_table_with_spans(
                table_node,
                &tr_sel,
                &cell_sel,
                1,
                &mut overall_table_index,
            ));
        }
        if tables.is_empty() {
            let lines: Vec<String> = parsed_doc
                .select(&block_sel)
                .map(|el| el.text().collect::<Vec<_>>().join(" ").trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            tables.extend(extract_borderless_tables_from_lines(
                &lines,
                1,
                &mut overall_table_index,
            ));
        }
    } else {
        for (page_idx, page_elem) in page_elements.iter().enumerate() {
            let page_num = page_elem
                .value()
                .attr("data-page")
                .and_then(|p| p.parse::<u32>().ok())
                .unwrap_or((page_idx + 1) as u32);

            if !is_page_selected(page_num, &options.pages) {
                continue;
            }

            let mut page_has_tables = false;
            for table_node in page_elem.select(&table_sel) {
                let parsed = parse_html_table_with_spans(
                    table_node,
                    &tr_sel,
                    &cell_sel,
                    page_num,
                    &mut overall_table_index,
                );
                if !parsed.is_empty() {
                    tables.extend(parsed);
                    page_has_tables = true;
                }
            }

            if !page_has_tables {
                let lines: Vec<String> = page_elem
                    .select(&block_sel)
                    .map(|el| el.text().collect::<Vec<_>>().join(" ").trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                tables.extend(extract_borderless_tables_from_lines(
                    &lines,
                    page_num,
                    &mut overall_table_index,
                ));
            }
        }
    }

    stitch_multipage_tables(tables)
}

fn headers_match(a: &[String], b: &[String]) -> bool {
    a.len() == b.len()
        && !a.is_empty()
        && a.iter()
            .zip(b.iter())
            .all(|(x, y)| x.trim().eq_ignore_ascii_case(y.trim()))
}

fn row_looks_like_data(row: &[String]) -> bool {
    let non_empty: Vec<&str> = row
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if non_empty.len() < 2 {
        return false;
    }
    let numeric_count = non_empty.iter().filter(|s| is_numeric_token(s)).count();
    numeric_count >= 2 && numeric_count * 2 >= non_empty.len()
}

fn stitch_multipage_tables(tables: Vec<ExtractedTable>) -> Vec<ExtractedTable> {
    let mut stitched: Vec<(u32, ExtractedTable)> = Vec::new();
    for table in tables {
        let same_page_merge = stitched.last().is_some_and(|(last_page, prev)| {
            table.page == *last_page
                && prev.cols > 0
                && table.cols == prev.cols
                && (headers_match(&prev.headers, &table.headers)
                    || row_looks_like_data(&table.headers))
        });
        let multipage_merge = stitched.last().is_some_and(|(last_page, prev)| {
            table.page == last_page.saturating_add(1)
                && prev.cols > 0
                && table.cols == prev.cols
                && headers_match(&prev.headers, &table.headers)
        });
        if same_page_merge {
            if let Some((_, prev)) = stitched.last_mut() {
                if !headers_match(&prev.headers, &table.headers) && !table.headers.is_empty() {
                    prev.data.push(table.headers);
                }
                prev.data.extend(table.data);
                prev.rows = prev.data.len();
            }
        } else if multipage_merge {
            if let Some((last_page, prev)) = stitched.last_mut() {
                prev.data.extend(table.data);
                prev.rows = prev.data.len();
                *last_page = table.page;
            }
        } else {
            stitched.push((table.page, table));
        }
    }
    stitched
        .into_iter()
        .enumerate()
        .map(|(idx, (_, mut t))| {
            t.table_index = idx + 1;
            t
        })
        .collect()
}

fn is_caption_row(row: &[String]) -> bool {
    let joined = row
        .iter()
        .map(|c| c.trim())
        .filter(|c| !c.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let lower = joined.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("table ") {
        let trimmed = rest.trim_start();
        let digits: String = trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            let after_digits = trimmed[digits.len()..].trim_start();
            return after_digits.starts_with(':');
        }
    }
    false
}

fn is_numeric_token(tok: &str) -> bool {
    let cleaned = tok.trim_matches(|c: char| matches!(c, '*' | '∗' | '†' | '‡' | '%' | ',' | '+' | '-' | '−' | '(' | ')'));
    !cleaned.is_empty()
        && cleaned
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.')
        && cleaned.chars().any(|c| c.is_ascii_digit())
}

fn unsquish_numeric_columns(headers: &mut Vec<String>, data: &mut [Vec<String>]) {
    if data.is_empty() || headers.is_empty() {
        return;
    }
    let cols = headers.len();
    let mut split_counts: Vec<usize> = vec![1; cols];

    for col in 0..cols {
        let header_tokens: Vec<&str> = headers[col].split_whitespace().collect();
        let k = header_tokens.len();
        if k < 2 {
            continue;
        }
        let mut saw_non_empty = false;
        let mut all_match = true;
        for row in data.iter() {
            if let Some(cell) = row.get(col) {
                let trimmed = cell.trim();
                if trimmed.is_empty() {
                    continue;
                }
                saw_non_empty = true;
                let toks: Vec<&str> = trimmed.split_whitespace().collect();
                if toks.len() != k || !toks.iter().all(|t| is_numeric_token(t)) {
                    all_match = false;
                    break;
                }
            }
        }
        if saw_non_empty && all_match {
            split_counts[col] = k;
        }
    }

    if split_counts.iter().all(|&c| c == 1) {
        return;
    }

    let expand_row = |row: &[String]| -> Vec<String> {
        let mut out = Vec::new();
        for (col, &k) in split_counts.iter().enumerate() {
            let cell = row.get(col).map(|s| s.as_str()).unwrap_or("");
            if k == 1 {
                out.push(cell.to_string());
            } else {
                let toks: Vec<&str> = cell.split_whitespace().collect();
                for i in 0..k {
                    out.push(toks.get(i).copied().unwrap_or("").to_string());
                }
            }
        }
        out
    };

    *headers = expand_row(headers);
    for row in data.iter_mut() {
        *row = expand_row(row);
    }
}

fn parse_html_table_with_spans(
    table_node: scraper::ElementRef,
    tr_sel: &Selector,
    cell_sel: &Selector,
    page_num: u32,
    overall_table_index: &mut usize,
) -> Vec<ExtractedTable> {
    // Track active rowspans: col_idx -> (remaining_rows, cell_text)
    let mut rowspans: std::collections::HashMap<usize, (usize, String)> =
        std::collections::HashMap::new();
    let mut all_rows: Vec<Vec<String>> = Vec::new();

    for tr in table_node.select(tr_sel) {
        let mut row_cells: Vec<String> = Vec::new();
        let mut col_idx = 0usize;

        let fill_rowspans = |col_idx: &mut usize,
                             row_cells: &mut Vec<String>,
                             rowspans: &mut std::collections::HashMap<usize, (usize, String)>| {
            while let Some((rem, text)) = rowspans.get(col_idx).cloned() {
                row_cells.push(text.clone());
                if rem <= 1 {
                    rowspans.remove(col_idx);
                } else {
                    rowspans.insert(*col_idx, (rem - 1, text));
                }
                *col_idx += 1;
            }
        };

        for cell in tr.select(cell_sel) {
            fill_rowspans(&mut col_idx, &mut row_cells, &mut rowspans);

            let cell_text: Vec<&str> = cell
                .text()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect();
            let text = cell_text.join(" ");

            let colspan = cell
                .value()
                .attr("colspan")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 256);
            let rowspan = cell
                .value()
                .attr("rowspan")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 256);

            for _ in 0..colspan {
                row_cells.push(text.clone());
                if rowspan > 1 {
                    rowspans.insert(col_idx, (rowspan - 1, text.clone()));
                }
                col_idx += 1;
            }
        }

        fill_rowspans(&mut col_idx, &mut row_cells, &mut rowspans);
        while let Some(&max_col) = rowspans.keys().max() {
            if col_idx > max_col {
                break;
            }
            row_cells.push(String::new());
            col_idx += 1;
            fill_rowspans(&mut col_idx, &mut row_cells, &mut rowspans);
        }

        while let Some(last) = row_cells.last() {
            if last.is_empty() {
                row_cells.pop();
            } else {
                break;
            }
        }

        if !row_cells.is_empty() {
            all_rows.push(row_cells);
        }
    }

    if all_rows.is_empty() {
        return Vec::new();
    }

    // Split on caption rows like "Table 6: ..." and drop the caption line.
    let mut chunks: Vec<Vec<Vec<String>>> = Vec::new();
    let mut current: Vec<Vec<String>> = Vec::new();
    for row in all_rows {
        if is_caption_row(&row) {
            if !current.is_empty() {
                chunks.push(std::mem::take(&mut current));
            }
        } else {
            current.push(row);
        }
    }
    if !current.is_empty() {
        chunks.push(current);
    }

    let mut result = Vec::new();
    for mut chunk in chunks {
        if chunk.is_empty() {
            continue;
        }
        let mut headers = chunk.remove(0);
        let mut data = chunk;
        let cols = headers
            .len()
            .max(data.iter().map(|r| r.len()).max().unwrap_or(0));
        headers.resize(cols, String::new());
        for row in &mut data {
            row.resize(cols, String::new());
        }
        unsquish_numeric_columns(&mut headers, &mut data);
        let final_cols = headers
            .len()
            .max(data.iter().map(|r| r.len()).max().unwrap_or(0));
        *overall_table_index += 1;
        result.push(ExtractedTable {
            page: page_num,
            table_index: *overall_table_index,
            bbox: [0.0, 0.0, 612.0, 792.0],
            bbox_citation: None,
            rows: data.len(),
            cols: final_cols,
            headers,
            data,
        });
    }
    result
}

fn split_whitespace_columns(line: &str) -> Vec<String> {
    let mut cols = Vec::new();
    let mut current = String::new();
    let mut space_run = 0usize;

    for ch in line.chars() {
        if ch == '\t' {
            if !current.trim().is_empty() {
                cols.push(current.trim().to_string());
            }
            current.clear();
            space_run = 0;
        } else if ch == ' ' {
            space_run += 1;
            if space_run >= 2 {
                if !current.trim().is_empty() {
                    cols.push(current.trim().to_string());
                }
                current.clear();
            } else {
                current.push(ch);
            }
        } else {
            space_run = 0;
            current.push(ch);
        }
    }
    if !current.trim().is_empty() {
        cols.push(current.trim().to_string());
    }
    cols
}

fn extract_borderless_tables_from_lines(
    lines: &[String],
    page_num: u32,
    overall_table_index: &mut usize,
) -> Vec<ExtractedTable> {
    let mut tables = Vec::new();
    let mut current_rows: Vec<Vec<String>> = Vec::new();
    let mut expected_cols: Option<usize> = None;

    let flush = |current_rows: &mut Vec<Vec<String>>,
                 expected_cols: &mut Option<usize>,
                 tables: &mut Vec<ExtractedTable>,
                 overall_table_index: &mut usize| {
        if current_rows.len() >= 2 {
            *overall_table_index += 1;
            let headers = current_rows.remove(0);
            let data = std::mem::take(current_rows);
            let cols = headers
                .len()
                .max(data.iter().map(|r| r.len()).max().unwrap_or(0));
            tables.push(ExtractedTable {
                page: page_num,
                table_index: *overall_table_index,
                bbox: [0.0, 0.0, 612.0, 792.0],
        bbox_citation: None,
                rows: data.len(),
                cols,
                headers,
                data,
            });
        } else {
            current_rows.clear();
        }
        *expected_cols = None;
    };

    for line in lines {
        let cols = split_whitespace_columns(line);
        if cols.len() >= 2 {
            match expected_cols {
                Some(exp) if exp == cols.len() => {
                    current_rows.push(cols);
                }
                Some(_) => {
                    flush(
                        &mut current_rows,
                        &mut expected_cols,
                        &mut tables,
                        overall_table_index,
                    );
                    expected_cols = Some(cols.len());
                    current_rows.push(cols);
                }
                None => {
                    expected_cols = Some(cols.len());
                    current_rows.push(cols);
                }
            }
        } else {
            flush(
                &mut current_rows,
                &mut expected_cols,
                &mut tables,
                overall_table_index,
            );
        }
    }

    flush(
        &mut current_rows,
        &mut expected_cols,
        &mut tables,
        overall_table_index,
    );

    tables
}

fn serialize_tables_to_csv(tables: &[ExtractedTable]) -> String {
    let mut out = String::new();
    for (i, table) in tables.iter().enumerate() {
        if i > 0 {
            out.push_str("\n\n");
        }
        if !table.headers.is_empty() {
            let escaped_headers: Vec<String> =
                table.headers.iter().map(|h| escape_csv_cell(h)).collect();
            out.push_str(&escaped_headers.join(","));
            out.push('\n');
        }
        for row in &table.data {
            let escaped_row: Vec<String> = row.iter().map(|cell| escape_csv_cell(cell)).collect();
            out.push_str(&escaped_row.join(","));
            out.push('\n');
        }
    }
    out
}

fn escape_csv_cell(val: &str) -> String {
    if val.contains(',') || val.contains('"') || val.contains('\n') {
        format!("\"{}\"", val.replace('"', "\"\""))
    } else {
        val.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // We will use real test PDFs or create simple valid ones since pdf_oxide parses the binary structure directly.
    // For unit tests, testing the format output and empty behavior is straightforward.

    #[test]
    fn test_extract_tables_empty_document() {
        // A minimal valid PDF with no text or tables
        let empty_pdf = b"%PDF-1.4\n\
        1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Count 1 /Kids [ 3 0 R ] >> endobj\n\
        3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources <<>> /Contents 4 0 R >> endobj\n\
        4 0 obj << /Length 0 >> stream\n\
        endstream endobj\n\
        xref\n\
        0 5\n\
        0000000000 65535 f\n\
        0000000009 00000 n\n\
        0000000058 00000 n\n\
        0000000115 00000 n\n\
        0000000222 00000 n\n\
        trailer << /Size 5 /Root 1 0 R >>\n\
        startxref\n\
        266\n\
        %%EOF";

        let options = TableExtractOptions::default();
        let result = extract_tables_bytes(empty_pdf, &options).expect("Should parse empty PDF");

        assert_eq!(result.total_tables, 0);
        assert_eq!(result.tables.len(), 0);
    }

    #[test]
    fn test_extract_tables_csv_formatting() {
        let tables = vec![ExtractedTable {
            page: 1,
            table_index: 1,
            bbox: [0.0, 0.0, 100.0, 100.0],
            bbox_citation: None,
            rows: 2,
            cols: 2,
            headers: vec!["Header 1".to_string(), "Header, 2".to_string()],
            data: vec![
                vec!["Data 1".to_string(), "Data \"2\"".to_string()],
                vec!["Data\n3".to_string(), "Data 4".to_string()],
            ],
        }];

        let csv = serialize_tables_to_csv(&tables);
        assert_eq!(
            csv,
            "Header 1,\"Header, 2\"\nData 1,\"Data \"\"2\"\"\"\n\"Data\n3\",Data 4\n"
        );
    }

    #[test]
    fn test_extract_tables_from_fixture() {
        let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ManaulTestingFixtures/pdf_extract_tables/Input/sample_document.pdf");
        if fixture_path.exists() {
            let bytes = std::fs::read(fixture_path).unwrap();
            let options = TableExtractOptions {
                format: "json".to_string(),
                pages: "all".to_string(),
                ..Default::default()
            };
            let result = extract_tables_bytes(&bytes, &options).unwrap();
            assert!(result.total_tables >= 2, "Expected at least 2 tables, found {}", result.total_tables);
            assert_eq!(result.tables[0].headers[0], "Metric");
            assert_eq!(result.tables[1].headers[0], "Vehicle ID");
        }
    }

    #[test]
    fn test_extract_borderless_whitespace_table() {
        let html = r#"
        <div class="page" data-page="1">
            <p>Financial Summary</p>
            <p>Quarter    Revenue    Profit</p>
            <p>Q1 2025    120.5M     18.2M</p>
            <p>Q2 2025    135.0M     22.4M</p>
            <p>Q3 2025    142.8M     25.1M</p>
        </div>
        "#;
        let options = TableExtractOptions::default();
        let tables = extract_tables_from_html(html, &options);
        assert_eq!(tables.len(), 1, "Expected 1 borderless table");
        assert_eq!(tables[0].headers, vec!["Quarter", "Revenue", "Profit"]);
        assert_eq!(tables[0].rows, 3);
        assert_eq!(tables[0].data[0], vec!["Q1 2025", "120.5M", "18.2M"]);
    }

    #[test]
    fn test_extract_merged_cells_colspan_rowspan() {
        let html = r#"
        <div class="page" data-page="1">
            <table>
                <tr>
                    <th rowspan="2">Metric</th>
                    <th colspan="2">2025</th>
                </tr>
                <tr>
                    <th>Q1</th>
                    <th>Q2</th>
                </tr>
                <tr>
                    <td>Users</td>
                    <td>100</td>
                    <td>150</td>
                </tr>
            </table>
        </div>
        "#;
        let options = TableExtractOptions::default();
        let tables = extract_tables_from_html(html, &options);
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].cols, 3);
        assert_eq!(tables[0].headers, vec!["Metric", "2025", "2025"]);
        assert_eq!(tables[0].data[0], vec!["Metric", "Q1", "Q2"]);
        assert_eq!(tables[0].data[1], vec!["Users", "100", "150"]);
    }

    #[test]
    fn test_extract_tables_include_bbox() {
        let pdf_bytes = include_bytes!("../../../tests/fixtures/simple.pdf");
        let opts_false = TableExtractOptions {
            include_bbox: false,
            ..Default::default()
        };
        let opts_true = TableExtractOptions {
            include_bbox: true,
            ..Default::default()
        };

        let res_false = extract_tables_bytes(pdf_bytes, &opts_false).unwrap();
        for t in &res_false.tables {
            assert!(t.bbox_citation.is_none(), "include_bbox=false must omit bbox_citation");
        }

        let res_true = extract_tables_bytes(pdf_bytes, &opts_true).unwrap();
        assert_eq!(res_false.total_tables, res_true.total_tables);
        for t in &res_true.tables {
            if let Some(ref b) = t.bbox_citation {
                assert!(b.page >= 1);
                assert!(b.x.is_finite() && b.y.is_finite());
                assert!(b.w.is_finite() && b.w >= 0.0);
                assert!(b.h.is_finite() && b.h >= 0.0);
            }
        }
    }

    #[test]
    fn test_normalize_ragged_rows_to_uniform_columns() {
        let html = r#"
        <div class="page" data-page="1">
            <table>
                <tr>
                    <th>Col A</th>
                    <th>Col B</th>
                    <th>Col C</th>
                </tr>
                <tr>
                    <td>1</td>
                </tr>
                <tr>
                    <td>2</td>
                    <td>3</td>
                </tr>
                <tr>
                    <td>4</td>
                    <td>5</td>
                    <td>6</td>
                </tr>
            </table>
        </div>
        "#;
        let tables = extract_tables_from_html(html, &TableExtractOptions::default());
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].cols, 3);
        assert_eq!(tables[0].headers, vec!["Col A", "Col B", "Col C"]);
        assert_eq!(tables[0].data.len(), 3);
        assert_eq!(tables[0].data[0], vec!["1", "", ""]);
        assert_eq!(tables[0].data[1], vec!["2", "3", ""]);
        assert_eq!(tables[0].data[2], vec!["4", "5", "6"]);
    }

    #[test]
    fn test_colspan_and_trailing_rowspan_expansion() {
        let html = r#"
        <div class="page" data-page="1">
            <table>
                <tr>
                    <th colspan="2">Item</th>
                    <th rowspan="3">Status</th>
                </tr>
                <tr>
                    <td>Alpha</td>
                    <td>10</td>
                </tr>
                <tr>
                    <td>Beta</td>
                    <td>20</td>
                </tr>
            </table>
        </div>
        "#;
        let tables = extract_tables_from_html(html, &TableExtractOptions::default());
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].cols, 3);
        assert_eq!(tables[0].headers, vec!["Item", "Item", "Status"]);
        assert_eq!(tables[0].data[0], vec!["Alpha", "10", "Status"]);
        assert_eq!(tables[0].data[1], vec!["Beta", "20", "Status"]);
    }

    #[test]
    fn test_stitch_multipage_tables_deduplicates_repeated_headers() {
        let html = r#"
        <div class="page" data-page="1">
            <table>
                <tr><th>ID</th><th>Name</th><th>Score</th></tr>
                <tr><td>1</td><td>Alice</td><td>95</td></tr>
                <tr><td>2</td><td>Bob</td><td>88</td></tr>
            </table>
        </div>
        <div class="page" data-page="2">
            <table>
                <tr><th>ID</th><th>Name</th><th>Score</th></tr>
                <tr><td>3</td><td>Charlie</td><td>91</td></tr>
                <tr><td>4</td><td>Dana</td><td>84</td></tr>
            </table>
        </div>
        "#;
        let tables = extract_tables_from_html(html, &TableExtractOptions::default());
        assert_eq!(tables.len(), 1, "Consecutive pages with identical headers should stitch into 1 table");
        assert_eq!(tables[0].page, 1);
        assert_eq!(tables[0].cols, 3);
        assert_eq!(tables[0].headers, vec!["ID", "Name", "Score"]);
        assert_eq!(tables[0].rows, 4, "Repeated header row should be deduplicated");
        assert_eq!(tables[0].data[0], vec!["1", "Alice", "95"]);
        assert_eq!(tables[0].data[2], vec!["3", "Charlie", "91"]);
        assert_eq!(tables[0].data[3], vec!["4", "Dana", "84"]);
    }
}
