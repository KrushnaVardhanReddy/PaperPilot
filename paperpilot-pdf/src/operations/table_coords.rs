//! Coordinate-based `(x, y)` span table detector (Spec 207).
//!
//! Uses `pdf_oxide::api::Pdf::extract_spans` to detect borderless, multi-column,
//! and vertically stacked tables directly from text span coordinates.

use crate::operations::table::ExtractedTable;
use crate::operations::to_tree::BBox;
use paperpilot_core::error::PdfError;
use pdf_oxide::layout::TextSpan;

#[derive(Debug, Clone)]
struct SpanCell {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    text: String,
}

#[derive(Debug, Clone)]
struct TextRow {
    y_center: f32,
    y0: f32,
    y1: f32,
    cells: Vec<SpanCell>,
    full_text: String,
}

/// Extract tables from PDF bytes using coordinate-based span clustering.
///
/// `pages` is an optional list of 1-indexed page numbers to inspect.
/// When `None`, all pages are scanned.
pub fn extract_tables_coords_bytes(
    pdf_bytes: &[u8],
    pages: Option<&[u32]>,
) -> Result<Vec<ExtractedTable>, PdfError> {
    if pdf_bytes.is_empty() {
        return Ok(Vec::new());
    }

    let mut pdf = pdf_oxide::api::Pdf::from_bytes(pdf_bytes.to_vec())
        .map_err(|e| PdfError::Other(format!("pdf_oxide open failed: {e}")))?;

    let page_count = pdf
        .page_count()
        .map_err(|e| PdfError::Other(format!("pdf_oxide page_count failed: {e}")))?;

    let mut tables = Vec::new();
    let mut table_index: usize = 0;

    let selected: Vec<u32> = match pages {
        Some(list) => list.iter().copied().filter(|&p| p >= 1 && (p as usize) <= page_count).collect(),
        None => (1..=page_count as u32).collect(),
    };

    for page_num in selected {
        let spans = match pdf.extract_spans((page_num - 1) as usize) {
            Ok(s) => s,
            Err(_) => continue,
        };
        if spans.is_empty() {
            continue;
        }
        let page_tables = extract_tables_from_spans(page_num, &spans, &mut table_index);
        tables.extend(page_tables);
    }

    Ok(tables)
}

/// Detect tables on a single page from extracted `pdf_oxide` text spans.
pub fn extract_tables_from_spans(
    page_num: u32,
    spans: &[TextSpan],
    next_table_index: &mut usize,
) -> Vec<ExtractedTable> {
    let rows = cluster_spans_into_rows(spans);
    if rows.len() < 2 {
        return Vec::new();
    }

    let median_row_h = compute_median_row_height(&rows);
    let segments = split_rows_into_segments(&rows, median_row_h);
    let page_width = spans
        .iter()
        .filter(|s| s.bbox.x.is_finite() && s.bbox.width.is_finite())
        .map(|s| s.bbox.x + s.bbox.width)
        .fold(0.0_f32, f32::max)
        .max(612.0);

    let mut tables = Vec::new();
    for seg in segments {
        if let Some(table) = build_table_from_segment(page_num, &seg, next_table_index, page_width) {
            tables.push(table);
        }
    }
    tables
}

fn cluster_spans_into_rows(spans: &[TextSpan]) -> Vec<TextRow> {
    let mut non_empty: Vec<&TextSpan> = spans
        .iter()
        .filter(|s| {
            !s.text.trim().is_empty()
                && s.bbox.x.is_finite()
                && s.bbox.y.is_finite()
                && s.bbox.width.is_finite()
                && s.bbox.height.is_finite()
                && s.bbox.width > 0.0
                && s.bbox.height > 0.0
        })
        .collect();
    if non_empty.is_empty() {
        return Vec::new();
    }

    let mut heights: Vec<f32> = non_empty.iter().map(|s| s.bbox.height).collect();
    heights.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median_h = heights[heights.len() / 2].max(6.0);
    let y_tol = (0.45 * median_h).max(2.5);

    // Sort top-to-bottom. In PDF coords y typically decreases top-to-bottom;
    // sort descending by y center so reading order is top-to-bottom.
    non_empty.sort_by(|a, b| {
        let ay = a.bbox.y + a.bbox.height * 0.5;
        let by = b.bbox.y + b.bbox.height * 0.5;
        by.partial_cmp(&ay)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.bbox.x.partial_cmp(&b.bbox.x).unwrap_or(std::cmp::Ordering::Equal))
    });

    let mut raw_rows: Vec<(f32, Vec<&TextSpan>)> = Vec::new();
    for span in non_empty {
        let y_mid = span.bbox.y + span.bbox.height * 0.5;
        if let Some((row_y, group)) = raw_rows.last_mut() {
            if (y_mid - *row_y).abs() <= y_tol {
                let n = group.len() as f32;
                *row_y = (*row_y * n + y_mid) / (n + 1.0);
                group.push(span);
                continue;
            }
        }
        raw_rows.push((y_mid, vec![span]));
    }

    let merge_gap = (0.45 * median_h).max(2.5);
    raw_rows
        .into_iter()
        .map(|(y_center, mut group)| {
            group.sort_by(|a, b| a.bbox.x.partial_cmp(&b.bbox.x).unwrap_or(std::cmp::Ordering::Equal));
            let mut cells: Vec<SpanCell> = Vec::new();
            let mut row_y0 = f32::INFINITY;
            let mut row_y1 = f32::NEG_INFINITY;

            for sp in group {
                let x0 = sp.bbox.x;
                let y0 = sp.bbox.y;
                let x1 = sp.bbox.x + sp.bbox.width;
                let y1 = sp.bbox.y + sp.bbox.height;
                row_y0 = row_y0.min(y0);
                row_y1 = row_y1.max(y1);
                let text = sp.text.trim().to_string();

                if let Some(prev) = cells.last_mut() {
                    if x0 - prev.x1 <= merge_gap {
                        prev.x1 = prev.x1.max(x1);
                        prev.y0 = prev.y0.min(y0);
                        prev.y1 = prev.y1.max(y1);
                        if !prev.text.is_empty() && !text.is_empty() {
                            prev.text.push(' ');
                        }
                        prev.text.push_str(&text);
                        continue;
                    }
                }
                cells.push(SpanCell { x0, y0, x1, y1, text });
            }

            let full_text = cells
                .iter()
                .map(|c| c.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");

            TextRow {
                y_center,
                y0: row_y0,
                y1: row_y1,
                cells,
                full_text,
            }
        })
        .collect()
}

fn compute_median_row_height(rows: &[TextRow]) -> f32 {
    let mut hs: Vec<f32> = rows.iter().map(|r| (r.y1 - r.y0).max(1.0)).collect();
    hs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    hs[hs.len() / 2].max(6.0)
}

fn is_table_caption(text: &str) -> bool {
    let t = text.trim_start();
    let lower = t.to_ascii_lowercase();
    if !lower.starts_with("table ") {
        return false;
    }
    let rest = lower["table ".len()..].trim_start();
    let digits_end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    if digits_end == 0 {
        return false;
    }
    let after_digits = rest[digits_end..].trim_start();
    after_digits.starts_with(':') || after_digits.starts_with('.')
}

fn is_summary_row(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("avgrank")
        || lower.contains("avg rank")
        || lower.starts_with("average")
        || lower.starts_with("mean ")
        || lower.starts_with("total ")
}

fn row_is_numeric_like(row: &TextRow) -> bool {
    if row.cells.len() < 2 {
        return false;
    }
    let numeric_cells = row
        .cells
        .iter()
        .filter(|c| c.text.chars().any(|ch| ch.is_ascii_digit()))
        .count();
    numeric_cells >= 2
        || (numeric_cells >= 1 && row.cells.len() >= 3)
        || (row.cells.len() == 2
            && numeric_cells == 1
            && row.cells.iter().all(|c| c.text.trim().len() <= 40))
}

fn split_rows_into_segments<'a>(rows: &'a [TextRow], median_row_h: f32) -> Vec<Vec<&'a TextRow>> {
    let gap_threshold = (2.5 * median_row_h).max(6.0);
    let mut segments: Vec<Vec<&'a TextRow>> = Vec::new();
    let mut current: Vec<&'a TextRow> = Vec::new();

    for row in rows {
        if is_table_caption(&row.full_text) {
            if !current.is_empty() {
                segments.push(std::mem::take(&mut current));
            }
            continue;
        }
        if let Some(prev) = current.last() {
            let vgap = (prev.y_center - row.y_center).abs();
            if vgap > gap_threshold {
                segments.push(std::mem::take(&mut current));
            }
        }
        current.push(row);
    }

    if !current.is_empty() {
        segments.push(current);
    }
    segments
}

fn detect_column_bands(rows: &[&TextRow], page_width: f32) -> Vec<(f32, f32)> {
    let mut intervals: Vec<(f32, f32)> = Vec::new();
    for r in rows {
        if r.cells.len() >= 2 {
            for c in &r.cells {
                // Skip overly wide cells (e.g. prose/spanning header lines) so they
                // cannot bridge separate narrow column bands into a single band.
                let w = c.x1 - c.x0;
                if w > page_width * 0.30 {
                    continue;
                }
                intervals.push((c.x0, c.x1));
            }
        }
    }
    if intervals.is_empty() {
        return Vec::new();
    }

    intervals.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut bands: Vec<(f32, f32)> = Vec::new();
    for (x0, x1) in intervals {
        if let Some(last) = bands.last_mut() {
            // Merge overlapping or nearly touching intervals (1.5pt pad)
            if x0 <= last.1 + 1.5 {
                last.1 = last.1.max(x1);
                continue;
            }
        }
        bands.push((x0, x1));
    }
    bands
}

fn assign_cell_to_band(cell: &SpanCell, bands: &[(f32, f32)]) -> usize {
    let c_mid = 0.5 * (cell.x0 + cell.x1);
    let mut best_idx = 0usize;
    let mut best_dist = f32::INFINITY;

    for (i, (bx0, bx1)) in bands.iter().enumerate() {
        if c_mid >= *bx0 && c_mid <= *bx1 {
            return i;
        }
        let b_mid = 0.5 * (bx0 + bx1);
        let d = (c_mid - b_mid).abs();
        if d < best_dist {
            best_dist = d;
            best_idx = i;
        }
    }
    best_idx
}

fn contains_table_caption(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let mut search = lower.as_str();
    while let Some(pos) = search.find("table ") {
        let rest = search[pos + "table ".len()..].trim_start();
        let digits_end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        if digits_end > 0 {
            let after_digits = rest[digits_end..].trim_start();
            if after_digits.starts_with(':') {
                return true;
            }
        }
        search = &search[pos + "table ".len()..];
    }
    false
}

fn is_prose_cell(cell: &SpanCell, page_width: f32) -> bool {
    let w = cell.x1 - cell.x0;
    let words = cell.text.split_whitespace().count();
    w > page_width * 0.30 && words >= 5
}

fn is_prose_fragment(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() {
        return false;
    }
    let words = t.split_whitespace().count();
    words >= 4
        || (words >= 3
            && (t.ends_with('-')
                || t.contains('.')
                || t.contains(',')
                || t.contains(':')))
}

fn is_prose_edge_band(
    col_idx: usize,
    col_start: usize,
    col_end: usize,
    raw_grid: &[Vec<String>],
    gap_to_adjacent: f32,
) -> bool {
    if gap_to_adjacent < 10.0 {
        return false;
    }
    let mut non_empty = 0usize;
    let mut prose = 0usize;
    let mut unpaired = 0usize;
    for row in raw_grid {
        let cell = row[col_idx].trim();
        if !cell.is_empty() {
            non_empty += 1;
            if is_prose_fragment(cell) {
                prose += 1;
            }
            let has_other = (col_start..col_end)
                .any(|c| c != col_idx && !row[c].trim().is_empty());
            if !has_other {
                unpaired += 1;
            }
        }
    }
    non_empty > 0 && prose >= 2 && prose * 2 > non_empty && (prose >= 3 || unpaired > 0)
}

fn build_table_from_segment(
    page_num: u32,
    seg: &[&TextRow],
    next_table_index: &mut usize,
    page_width: f32,
) -> Option<ExtractedTable> {
    // If a row inside the segment contains a "Table N:" caption (e.g. merged
    // horizontally with adjacent column prose), start the table after it.
    let seg_slice: &[&TextRow] = if let Some(cap_idx) = seg
        .iter()
        .rposition(|r| contains_table_caption(&r.full_text))
    {
        &seg[cap_idx + 1..]
    } else {
        seg
    };

    // Keep candidate multi-column rows and summary rows, excluding rows
    // dominated by wide prose cells.
    let mut candidate_rows: Vec<&TextRow> = seg_slice
        .iter()
        .copied()
        .filter(|r| {
            if is_summary_row(&r.full_text) {
                return true;
            }
            if r.cells.len() < 2 {
                return false;
            }
            if r.cells.iter().any(|c| is_prose_cell(c, page_width)) {
                return false;
            }
            true
        })
        .collect();

    // Trim trailing non-numeric, non-summary rows (e.g. section headings next to prose).
    while let Some(last) = candidate_rows.last() {
        if row_is_numeric_like(last) || is_summary_row(&last.full_text) {
            break;
        }
        candidate_rows.pop();
    }

    if candidate_rows.len() < 2 {
        return None;
    }

    let bands = detect_column_bands(&candidate_rows, page_width);
    if bands.len() < 2 {
        return None;
    }

    // Require at least 2 numeric-like or >= 3-column aligned rows to avoid prose paragraphs
    let body_like_count = candidate_rows
        .iter()
        .filter(|r| row_is_numeric_like(r) || r.cells.len() >= 3)
        .count();
    if body_like_count < 2 {
        return None;
    }

    let raw_cols = bands.len();
    let mut band_row_counts = vec![0usize; raw_cols];
    for r in &candidate_rows {
        let mut seen = std::collections::HashSet::new();
        for c in &r.cells {
            let idx = assign_cell_to_band(c, &bands);
            if seen.insert(idx) {
                band_row_counts[idx] += 1;
            }
        }
    }
    let recurring_cols = band_row_counts.iter().filter(|&&cnt| cnt >= 2).count();
    if recurring_cols < 2 {
        return None;
    }

    let mut raw_grid: Vec<Vec<String>> = Vec::with_capacity(candidate_rows.len());
    for r in &candidate_rows {
        let mut row_cells = vec![String::new(); raw_cols];
        for c in &r.cells {
            let idx = assign_cell_to_band(c, &bands);
            if !row_cells[idx].is_empty() {
                row_cells[idx].push(' ');
            }
            row_cells[idx].push_str(&c.text);
        }
        raw_grid.push(row_cells);
    }

    // Drop leading/trailing column bands that are predominantly prose fragments
    // separated from the adjacent table grid by a horizontal gutter (e.g. wrapped
    // left-column prose bleeding into a right-column table).
    let mut col_start = 0usize;
    let mut col_end = raw_cols;
    while col_end - col_start > 2 {
        let gap = bands[col_start + 1].0 - bands[col_start].1;
        if is_prose_edge_band(col_start, col_start, col_end, &raw_grid, gap) {
            col_start += 1;
        } else {
            break;
        }
    }
    while col_end - col_start > 2 {
        let last = col_end - 1;
        let gap = bands[last].0 - bands[last - 1].1;
        if is_prose_edge_band(last, col_start, col_end, &raw_grid, gap) {
            col_end -= 1;
        } else {
            break;
        }
    }

    let num_cols = col_end - col_start;
    let mut grid: Vec<Vec<String>> = raw_grid
        .into_iter()
        .map(|row| row[col_start..col_end].to_vec())
        .collect();

    // Reject tables where fewer than 2 rows actually populate >= 2 columns
    // (e.g., single-column math appendices with stray right-hand equation numbers).
    let multi_cell_rows = grid
        .iter()
        .filter(|row| row.iter().filter(|c| !c.trim().is_empty()).count() >= 2)
        .count();
    if multi_cell_rows < 2 || multi_cell_rows * 2 < grid.len() {
        return None;
    }

    // Reject 2-column body prose blocks (e.g., two-column academic paper paragraphs
    // with citation years like "(2013)" that otherwise look numeric-like).
    if num_cols == 2 {
        let non_empty_cells: Vec<&str> = grid
            .iter()
            .flat_map(|row| row.iter())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        let prose_like_cells = non_empty_cells
            .iter()
            .filter(|s| {
                s.split_whitespace().count() >= 5
                    || s.ends_with('-')
                    || s.contains("et al.")
            })
            .count();
        let short_numeric_rows = grid
            .iter()
            .filter(|row| {
                row.iter().any(|c| {
                    let t = c.trim();
                    !t.is_empty()
                        && t.split_whitespace().count() <= 2
                        && t.chars().any(|ch| ch.is_ascii_digit())
                        && !t.contains("201")
                        && !t.contains("202")
                })
            })
            .count();
        if !non_empty_cells.is_empty()
            && prose_like_cells * 3 >= non_empty_cells.len()
            && short_numeric_rows * 2 < grid.len()
        {
            return None;
        }
    }

    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    for r in &candidate_rows {
        for c in &r.cells {
            let idx = assign_cell_to_band(c, &bands);
            if idx < col_start || idx >= col_end {
                continue;
            }
            min_x = min_x.min(c.x0);
            min_y = min_y.min(c.y0);
            max_x = max_x.max(c.x1);
            max_y = max_y.max(c.y1);
        }
    }

    if grid.len() < 2 || !min_x.is_finite() {
        return None;
    }

    let headers = grid.remove(0);
    let data = grid;
    let w = (max_x - min_x).max(0.0);
    let h = (max_y - min_y).max(0.0);

    *next_table_index += 1;
    Some(ExtractedTable {
        page: page_num,
        table_index: *next_table_index,
        bbox: [min_x, min_y, w, h],
        bbox_citation: Some(BBox {
            page: page_num as usize,
            x: min_x,
            y: min_y,
            w,
            h,
        }),
        rows: data.len(),
        cols: num_cols,
        headers,
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture_path(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tests")
            .join("fixtures")
            .join("issue428")
            .join(name)
    }

    #[test]
    fn test_borderless_table4_2201_09044_p9() {
        let path = fixture_path("2201.09044.pdf");
        if !path.exists() {
            eprintln!("Skipping: missing fixture {}", path.display());
            return;
        }
        let bytes = std::fs::read(&path).expect("fixture 2201.09044.pdf must exist");
        let tables = extract_tables_coords_bytes(&bytes, Some(&[9]))
            .expect("coord table extraction should succeed");

        assert!(
            !tables.is_empty(),
            "Expected at least 1 borderless table on 2201.09044.pdf p9 (Table 4), got 0"
        );
        let t = &tables[0];
        assert!(
            t.cols >= 2 && t.rows >= 2,
            "Expected Table 4 to have >= 2 cols and >= 2 rows, got {}x{}",
            t.rows,
            t.cols
        );
        assert!(
            t.bbox_citation.is_some(),
            "Expected tight bbox_citation on extracted table"
        );
    }

    #[test]
    fn test_header_and_avgrank_2109_15103_p7() {
        let path = fixture_path("2109.15103.pdf");
        if !path.exists() {
            eprintln!("Skipping: missing fixture {}", path.display());
            return;
        }
        let bytes = std::fs::read(&path).expect("fixture 2109.15103.pdf must exist");
        let tables = extract_tables_coords_bytes(&bytes, Some(&[7]))
            .expect("coord table extraction should succeed");

        assert!(
            !tables.is_empty(),
            "Expected at least 1 table on 2109.15103.pdf p7, got 0"
        );

        let has_avgrank = tables.iter().any(|t| {
            t.data.iter().any(|row| {
                row.iter().any(|cell| {
                    let lower = cell.to_lowercase();
                    lower.contains("avgrank") || lower.contains("avg rank")
                })
            })
        });
        assert!(
            has_avgrank,
            "Expected trailing AvgRank summary row on 2109.15103.pdf p7"
        );

        let has_model_headers = tables.iter().any(|t| {
            t.headers
                .iter()
                .filter(|h| !h.trim().is_empty())
                .count()
                >= 3
                && t.headers
                    .iter()
                    .any(|h| h.chars().any(|c| c.is_ascii_alphabetic()))
        });
        assert!(
            has_model_headers,
            "Expected non-empty alphabetic model-names header row on 2109.15103.pdf p7"
        );
    }

    #[test]
    fn test_stacked_tables_5_and_6_distinct_bbox_2201_09044_p10() {
        let path = fixture_path("2201.09044.pdf");
        if !path.exists() {
            eprintln!("Skipping: missing fixture {}", path.display());
            return;
        }
        let bytes = std::fs::read(&path).expect("fixture 2201.09044.pdf must exist");
        let tables = extract_tables_coords_bytes(&bytes, Some(&[10]))
            .expect("coord table extraction should succeed");

        assert!(
            tables.len() >= 2,
            "Expected at least 2 distinct tables (Tables 5 & 6) on 2201.09044.pdf p10, got {}",
            tables.len()
        );

        let b0 = tables[0].bbox;
        let b1 = tables[1].bbox;
        assert_ne!(
            b0, b1,
            "Tables 5 & 6 on 2201.09044.pdf p10 must have distinct bboxes"
        );
        assert!(
            (b0[1] - b1[1]).abs() > 10.0,
            "Expected Tables 5 & 6 to be vertically separated, got bboxes {:?} and {:?}",
            b0,
            b1
        );
    }

    #[test]
    fn test_no_2col_prose_false_positives_on_arxiv_papers() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures");
        let bert = root.join("bert/1810.04805.pdf");
        let bytes = std::fs::read(&bert).unwrap();
        let tables = extract_tables_coords_bytes(&bytes, None).unwrap();
        assert!(
            tables.len() <= 12,
            "BERT 1810.04805.pdf should not have ~18-20 prose false-positive tables, got {}",
            tables.len()
        );

        let bahdanau = root.join("corpus/1409.0473.pdf");
        let bytes = std::fs::read(&bahdanau).unwrap();
        let tables = extract_tables_coords_bytes(&bytes, Some(&[13])).unwrap();
        assert!(
            tables.is_empty(),
            "1409.0473.pdf p13 math appendix should not be detected as a table, got {:?}",
            tables
        );
    }

    #[test]
    fn test_dense_small_font_tables_split() {
        // Dense 4pt-height rows with a 12pt gap between two tables:
        // (2.5 * 4.0).max(6.0) = 10.0 < 12.0, so they should split into 2 segments.
        let make_row = |y_center: f32, text: &str| TextRow {
            y_center,
            y0: y_center - 2.0,
            y1: y_center + 2.0,
            cells: vec![SpanCell {
                x0: 50.0,
                x1: 90.0,
                y0: y_center - 2.0,
                y1: y_center + 2.0,
                text: text.to_string(),
            }],
            full_text: text.to_string(),
        };
        let rows = vec![
            make_row(200.0, "ColA"),
            make_row(196.0, "10"),
            make_row(180.0, "ColC"),
            make_row(176.0, "30"),
        ];
        let median_row_h = compute_median_row_height(&rows);
        let segments = split_rows_into_segments(&rows, median_row_h);
        assert_eq!(segments.len(), 2, "Expected 2 split segments for dense 7pt layout, got {}", segments.len());
    }

    #[test]
    fn test_wide_landscape_table_column_bands() {
        // On a 1600pt wide page, a 220pt cell is 13.75% of page width (< 30%) and should form a column band.
        let make_span = |x: f32, y: f32, w: f32, text: &str| TextSpan {
            text: text.to_string(),
            bbox: pdf_oxide::geometry::Rect::new(x, y, w, 10.0),
            font_name: "Helvetica".to_string(),
            font_size: 10.0,
            font_weight: pdf_oxide::layout::FontWeight::Normal,
            is_italic: false,
            is_monospace: false,
            color: pdf_oxide::layout::Color::black(),
            mcid: None,
            sequence: 0,
            ..Default::default()
        };
        let spans = vec![
            make_span(50.0, 500.0, 220.0, "Wide Metric Name"),
            make_span(1300.0, 500.0, 100.0, "Score A"),
            make_span(1450.0, 500.0, 100.0, "Score B"),
            make_span(50.0, 485.0, 220.0, "Model Alpha"),
            make_span(1300.0, 485.0, 100.0, "99.5"),
            make_span(1450.0, 485.0, 100.0, "98.1"),
        ];
        let mut next_idx = 0;
        let tables = extract_tables_from_spans(1, &spans, &mut next_idx);
        assert_eq!(tables.len(), 1, "Expected 1 table on wide landscape page");
        assert_eq!(tables[0].cols, 3, "Expected 3 columns on wide landscape page");
    }
}
