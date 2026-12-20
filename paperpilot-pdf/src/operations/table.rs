#![allow(clippy::collapsible_if)]
#![allow(clippy::collapsible_match)]

use crate::document::LopdfDocument;
use crate::operations::conversion::PdfToHtmlOperation;
use paperpilot_core::error::PdfError;
use paperpilot_core::traits::PdfOperation;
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
    let _ = html_op.execute(lopdf_doc);
    let html = {
        let guard = html_op.extracted_html.lock().unwrap();
        guard.clone().unwrap_or_default()
    };

    let mut tables = extract_tables_from_html(&html, options);
    if options.include_bbox {
        for t in &mut tables {
            let is_placeholder = t.bbox == [0.0, 0.0, 612.0, 792.0];
            if !is_placeholder && t.bbox[2] > 0.0 && t.bbox[3] > 0.0 {
                t.bbox_citation = Some(crate::operations::to_tree::BBox {
                    page: t.page as usize,
                    x: t.bbox[0],
                    y: t.bbox[1],
                    w: t.bbox[2],
                    h: t.bbox[3],
                });
            }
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
            if let Some(t) =
                parse_html_table_with_spans(table_node, &tr_sel, &cell_sel, 1, &mut overall_table_index)
            {
                tables.push(t);
            }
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
                if let Some(t) = parse_html_table_with_spans(
                    table_node,
                    &tr_sel,
                    &cell_sel,
                    page_num,
                    &mut overall_table_index,
                ) {
                    tables.push(t);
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

fn stitch_multipage_tables(tables: Vec<ExtractedTable>) -> Vec<ExtractedTable> {
    let mut stitched: Vec<(u32, ExtractedTable)> = Vec::new();
    for table in tables {
        let should_merge = stitched.last().is_some_and(|(last_page, prev)| {
            table.page == last_page.saturating_add(1)
                && prev.cols > 0
                && table.cols == prev.cols
                && headers_match(&prev.headers, &table.headers)
        });
        if should_merge {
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

fn parse_html_table_with_spans(
    table_node: scraper::ElementRef,
    tr_sel: &Selector,
    cell_sel: &Selector,
    page_num: u32,
    overall_table_index: &mut usize,
) -> Option<ExtractedTable> {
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
        return None;
    }

    *overall_table_index += 1;
    let mut headers = all_rows.remove(0);
    let mut data = all_rows;
    let cols = headers
        .len()
        .max(data.iter().map(|r| r.len()).max().unwrap_or(0));
    headers.resize(cols, String::new());
    for row in &mut data {
        row.resize(cols, String::new());
    }

    Some(ExtractedTable {
        page: page_num,
        table_index: *overall_table_index,
        bbox: [0.0, 0.0, 612.0, 792.0],
        bbox_citation: None,
        rows: data.len(),
        cols,
        headers,
        data,
    })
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
