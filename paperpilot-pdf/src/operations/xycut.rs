/// A positioned text span extracted from a PDF page.
#[derive(Debug, Clone)]
pub(crate) struct LayoutSpan {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub text: String,
}

#[derive(Debug, Clone)]
struct TextLine {
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    font_size: f32,
    text: String,
    trailing_ws: bool,
}

/// Fraction of page height treated as a margin band for single-page running
/// header/footer heuristics (page numbers, "CONFIDENTIAL", etc.).
const RUNNING_MARGIN_BAND: f32 = 0.08;

/// Maximum vertical distance (in points) from the topmost or bottommost line
/// on a page for a line to be considered an edge header/footer candidate.
fn edge_proximity(page_height: f32, median_font: f32) -> f32 {
    (page_height * 0.03).max(median_font * 2.0)
}

/// Y-coordinate bucket size (in points) for clustering repeating headers/footers
/// at consistent vertical positions across pages.
const Y_BUCKET_PT: f32 = 6.0;

/// Minimum number of distinct pages a margin line must appear on to be stripped.
const MIN_REPEATING_PAGES: usize = 3;

fn in_margin_band(line: &TextLine, page_height: f32, band: f32) -> (bool, bool) {
    (line.y0 > page_height * (1.0 - band), line.y1 < page_height * band)
}

fn page_y_extrema(lines: &[TextLine]) -> Option<(f32, f32)> {
    let mut max_y0 = f32::NEG_INFINITY;
    let mut min_y1 = f32::INFINITY;
    for line in lines {
        if line.y0.is_finite() && line.y0 > max_y0 {
            max_y0 = line.y0;
        }
        if line.y1.is_finite() && line.y1 < min_y1 {
            min_y1 = line.y1;
        }
    }
    if max_y0.is_finite() && min_y1.is_finite() {
        Some((max_y0, min_y1))
    } else {
        None
    }
}

fn is_edge_candidate(
    line: &TextLine,
    max_y0: f32,
    min_y1: f32,
    page_height: f32,
    median_font: f32,
) -> (bool, bool) {
    let prox = edge_proximity(page_height, median_font);
    let is_top = (max_y0 - line.y0) <= prox;
    let is_bottom = (line.y1 - min_y1) <= prox;
    (is_top, is_bottom)
}

/// Orders page spans using recursive XY-cut column detection and separates
/// page-bottom footnotes, returning clean Markdown text for the page.
#[cfg(test)]
pub(crate) fn order_page_spans_to_markdown(spans: &[LayoutSpan], page_height: f32) -> String {
    order_page_spans_to_markdown_with_repeating(spans, page_height, &std::collections::HashSet::new())
}

/// Orders page spans using recursive XY-cut column detection, stripping both
/// single-page running headers/footers and document-wide repeating margin patterns.
pub(crate) fn order_page_spans_to_markdown_with_repeating(
    spans: &[LayoutSpan],
    page_height: f32,
    repeating_margin_patterns: &std::collections::HashSet<(String, i32)>,
) -> String {
    let lines = group_spans_into_lines(spans);
    if lines.is_empty() {
        return String::new();
    }

    let median_font = median_font_size(&lines);
    let line_height = median_line_height(&lines);
    let bottom_threshold = if page_height > 0.0 {
        page_height * 0.25
    } else {
        180.0
    };

    let extrema = page_y_extrema(&lines);

    let filtered_lines: Vec<TextLine> = lines
        .into_iter()
        .filter(|line| {
            if is_running_header_or_footer(line, page_height) {
                return false;
            }
            if !repeating_margin_patterns.is_empty() {
                let trimmed = line.text.trim();
                if line.y0.is_finite() {
                    let y_bucket = (line.y0 / Y_BUCKET_PT).round() as i32;
                    if repeating_margin_patterns.contains(&(normalize_digits(trimmed), y_bucket)) {
                        return false;
                    }
                }
                if let Some((max_y0, min_y1)) = extrema {
                    let (top, bottom) =
                        is_edge_candidate(line, max_y0, min_y1, page_height, line_height);
                    if top || bottom {
                        let is_standalone_page_num = !trimmed.is_empty()
                            && trimmed.len() <= 4
                            && trimmed.chars().all(|c| c.is_ascii_digit());
                        if is_standalone_page_num {
                            return false;
                        }
                    }
                }
            }
            true
        })
        .collect();

    let mut body_lines = Vec::new();
    let mut footnote_lines: Vec<(TextLine, f32, usize)> = Vec::new();
    let mut next_group_id: usize = 0;

    for line in filtered_lines {
        let is_bottom = line.y0 < bottom_threshold;
        let is_smaller_font = median_font > 0.0 && line.font_size < median_font * 0.88;
        let has_marker = starts_with_footnote_marker(&line.text);
        let matched_group = if is_bottom && !has_marker {
            footnote_lines
                .iter()
                .rev()
                .find(|(prev, _, _)| {
                    (line.x0 - prev.x0).abs() <= 40.0
                        || (line.x0 < prev.x1 && prev.x0 < line.x1)
                })
                .filter(|(prev, _, _)| {
                    let vertical_gap = prev.y0 - line.y1;
                    vertical_gap >= -4.0 && vertical_gap <= line_height.max(10.0) * 1.8
                })
                .map(|(_, col_x0, group_id)| (*col_x0, *group_id))
        } else {
            None
        };
        if let Some((group_col_x0, group_id)) = matched_group {
            footnote_lines.push((line, group_col_x0, group_id));
        } else if is_bottom && (is_smaller_font || has_marker) {
            let group_id = next_group_id;
            next_group_id += 1;
            let group_col_x0 = line.x0;
            footnote_lines.push((line, group_col_x0, group_id));
        } else {
            body_lines.push(line);
        }
    }

    let ordered_body = xy_cut(body_lines);
    let mut out = format_lines(&ordered_body);

    if !footnote_lines.is_empty() {
        footnote_lines.sort_by(|a, b| {
            a.1.partial_cmp(&b.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.2.cmp(&b.2))
                .then_with(|| b.0.y1.partial_cmp(&a.0.y1).unwrap_or(std::cmp::Ordering::Equal))
                .then_with(|| a.0.x0.partial_cmp(&b.0.x0).unwrap_or(std::cmp::Ordering::Equal))
        });
        let ordered_footnotes: Vec<TextLine> =
            footnote_lines.into_iter().map(|(line, _, _)| line).collect();
        if !out.is_empty() {
            out.push_str("\n\n---\n**Footnotes:**\n\n");
        } else {
            out.push_str("**Footnotes:**\n\n");
        }
        out.push_str(&format_footnotes(&ordered_footnotes));
    }

    out
}

fn group_spans_into_lines(spans: &[LayoutSpan]) -> Vec<TextLine> {
    let mut non_empty: Vec<&LayoutSpan> = spans
        .iter()
        .filter(|s| !s.text.trim().is_empty())
        .collect();
    if non_empty.is_empty() {
        return Vec::new();
    }

    // Sort top-to-bottom (descending y), then left-to-right (ascending x).
    non_empty.sort_by(|a, b| {
        b.y.partial_cmp(&a.y)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal))
    });

    let mut lines: Vec<TextLine> = Vec::new();
    for s in non_empty {
        let s_x0 = s.x;
        let s_x1 = s.x + s.width.max(0.0);
        let s_y0 = s.y;
        let s_y1 = s.y + s.height.max(s.font_size).max(1.0);
        let y_tol = (s.font_size.max(6.0)) * 0.4;
        let max_inline_gap = (s.font_size.max(6.0)) * 1.5;

        // Only merge into an existing line if baseline y matches AND horizontal gap is small
        // (so left-column and right-column spans at the same y stay separate lines).
        if let Some(last) = lines.last_mut() {
            let same_baseline = (last.y0 - s_y0).abs() <= y_tol;
            let inline_gap = s_x0 - last.x1;
            if same_baseline && inline_gap >= -4.0 && inline_gap <= max_inline_gap {
                let space_threshold = (s.font_size.max(6.0)) * 0.15;
                let has_explicit_space =
                    last.trailing_ws || s.text.starts_with(char::is_whitespace);
                if (has_explicit_space || inline_gap > space_threshold) && !last.text.ends_with(' ')
                {
                    last.text.push(' ');
                }
                last.trailing_ws = s.text.ends_with(char::is_whitespace);
                last.text.push_str(s.text.trim());
                last.x0 = last.x0.min(s_x0);
                last.x1 = last.x1.max(s_x1);
                last.y0 = last.y0.min(s_y0);
                last.y1 = last.y1.max(s_y1);
                last.font_size = last.font_size.max(s.font_size);
                continue;
            }
        }

        lines.push(TextLine {
            x0: s_x0,
            x1: s_x1,
            y0: s_y0,
            y1: s_y1,
            font_size: s.font_size,
            trailing_ws: s.text.ends_with(char::is_whitespace),
            text: s.text.trim().to_string(),
        });
    }

    lines
}

fn median_font_size(lines: &[TextLine]) -> f32 {
    if lines.is_empty() {
        return 0.0;
    }
    let mut sizes: Vec<f32> = lines.iter().map(|l| l.font_size).collect();
    sizes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    sizes[sizes.len() / 2]
}

fn median_line_height(lines: &[TextLine]) -> f32 {
    if lines.is_empty() {
        return 12.0;
    }
    let heights: Vec<f32> = lines.iter().map(|l| (l.y1 - l.y0).max(8.0)).collect();
    let mut heights = heights;
    heights.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    heights[heights.len() / 2]
}

/// Normalizes contiguous ASCII digit runs (`\d+`) to `#`, strips inline
/// Markdown emphasis markers (`*`, `_`), and trims whitespace.
pub(crate) fn normalize_digits(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_digits = false;
    for ch in s.trim().chars() {
        if matches!(ch, '*' | '_') {
            continue;
        }
        if ch.is_ascii_digit() {
            if !in_digits {
                out.push('#');
                in_digits = true;
            }
        } else {
            in_digits = false;
            out.push(ch);
        }
    }
    out
}

/// Detects digit-normalized edge lines that repeat at a consistent Y-position
/// across `>= 3` distinct pages using the document's own line geometry.
pub(crate) fn detect_repeating_margin_headers_footers(
    pages_spans: &[(Vec<LayoutSpan>, f32)],
) -> std::collections::HashSet<(String, i32)> {
    if pages_spans.len() < MIN_REPEATING_PAGES {
        return std::collections::HashSet::new();
    }

    let mut pattern_pages: std::collections::HashMap<
        (String, bool, i32),
        std::collections::HashSet<usize>,
    > = std::collections::HashMap::new();

    for (page_idx, (spans, page_height)) in pages_spans.iter().enumerate() {
        if *page_height <= 0.0 || !page_height.is_finite() {
            continue;
        }
        let lines = group_spans_into_lines(spans);
        let Some((max_y0, min_y1)) = page_y_extrema(&lines) else {
            continue;
        };
        let median_font = median_line_height(&lines);
        for line in lines {
            let (in_top_edge, in_bottom_edge) =
                is_edge_candidate(&line, max_y0, min_y1, *page_height, median_font);
            if !in_top_edge && !in_bottom_edge {
                continue;
            }
            if in_bottom_edge
                && !is_running_header_or_footer(&line, *page_height)
                && starts_with_footnote_marker(&line.text)
            {
                continue;
            }
            let norm = normalize_digits(&line.text);
            if !norm.is_empty() && line.y0.is_finite() {
                let y_bucket = (line.y0 / Y_BUCKET_PT).round() as i32;
                pattern_pages
                    .entry((norm, in_top_edge, y_bucket))
                    .or_default()
                    .insert(page_idx);
            }
        }
    }

    pattern_pages
        .into_iter()
        .filter(|(_, pages)| pages.len() >= MIN_REPEATING_PAGES)
        .map(|((pattern, _, y_bucket), _)| (pattern, y_bucket))
        .collect()
}

fn is_running_header_or_footer(line: &TextLine, page_height: f32) -> bool {
    if page_height <= 0.0 {
        return false;
    }
    let (in_top_margin, in_bottom_margin) = in_margin_band(line, page_height, RUNNING_MARGIN_BAND);
    if !in_top_margin && !in_bottom_margin {
        return false;
    }

    let trimmed = line.text.trim();
    if trimmed.is_empty() {
        return false;
    }

    let upper = trimmed.to_ascii_uppercase();
    if matches!(
        upper.as_str(),
        "CONFIDENTIAL" | "DRAFT" | "INTERNAL USE ONLY" | "PROPRIETARY"
    ) {
        return true;
    }

    // Match "Page N" or "Page N of M"
    if let Some(rest) = upper.strip_prefix("PAGE ") {
        let rest = rest.trim();
        let parts: Vec<&str> = rest.split_whitespace().collect();
        if parts.len() == 1 && parts[0].chars().all(|c| c.is_ascii_digit()) {
            return true;
        }
        if parts.len() == 3
            && parts[0].chars().all(|c| c.is_ascii_digit())
            && parts[1] == "OF"
            && parts[2].chars().all(|c| c.is_ascii_digit())
        {
            return true;
        }
    }

    // Match standalone page numbers like "3" or "- 3 -"
    let stripped = trimmed.trim_matches(|c: char| c == '-' || c.is_whitespace());
    if !stripped.is_empty() && stripped.len() <= 4 && stripped.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }

    // Match verso/recto running headers/footers sharing a line with a page number
    // separated by wide whitespace (2+ spaces or tab), e.g. "12  Postext Magazine" or "Chapter 3  13".
    // Require the wide separator to adjoin the candidate page number token so internal
    // spacing in bottom-margin footnotes like "1 Footnote text with  spacing." is preserved.
    if trimmed.contains("  ") || trimmed.contains('\t') {
        let is_page_num =
            |t: &str| !t.is_empty() && t.len() <= 4 && t.chars().all(|c| c.is_ascii_digit());
        if let Some(ws_idx) = trimmed.find(|c: char| c.is_whitespace()) {
            let first = &trimmed[..ws_idx];
            let after_first = &trimmed[ws_idx..];
            if is_page_num(first)
                && (after_first.starts_with("  ") || after_first.starts_with('\t'))
            {
                return true;
            }
        }
        if let Some((ws_idx, ws_ch)) = trimmed.char_indices().rev().find(|(_, c)| c.is_whitespace()) {
            let split = ws_idx + ws_ch.len_utf8();
            let last = &trimmed[split..];
            let before_last = &trimmed[..split];
            if is_page_num(last)
                && (before_last.ends_with("  ") || before_last.ends_with('\t'))
            {
                return true;
            }
        }
    }

    false
}

fn starts_with_footnote_marker(text: &str) -> bool {
    let trimmed = text.trim_start();
    if trimmed.starts_with('*') || trimmed.starts_with('†') || trimmed.starts_with('‡') {
        return true;
    }
    if trimmed.starts_with('[') {
        if let Some(close) = trimmed.find(']') {
            let inner = &trimmed[1..close];
            if !inner.is_empty() && inner.chars().all(|c| c.is_ascii_digit()) {
                return true;
            }
        }
    }
    let mut chars = trimmed.chars().peekable();
    let mut digits = 0;
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            digits += 1;
            chars.next();
        } else {
            break;
        }
    }
    digits > 0 && digits <= 3 && matches!(chars.peek(), Some(' ') | Some('.'))
}

fn xy_cut(mut lines: Vec<TextLine>) -> Vec<TextLine> {
    if lines.len() <= 1 {
        return lines;
    }

    // 1. Try Vertical Cut (X-projection) first: split at a clear vertical column gutter.
    // Preferring vertical cuts when a clear gutter exists prevents horizontal band splits
    // at column breaks from hoisting a line above the preceding paragraph.
    lines.sort_by(|a, b| {
        a.x0.partial_cmp(&b.x0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.y1.partial_cmp(&a.y1).unwrap_or(std::cmp::Ordering::Equal))
    });

    let x_gutter_threshold = 12.0;
    let mut max_x1 = lines[0].x1;
    let mut best_x_split: Option<(usize, f32)> = None;

    for (idx, line) in lines.iter().enumerate().skip(1) {
        let gap = line.x0 - max_x1;
        if gap >= x_gutter_threshold {
            if best_x_split.map_or(true, |(_, best_gap)| gap > best_gap) {
                best_x_split = Some((idx, gap));
            }
        }
        max_x1 = max_x1.max(line.x1);
    }

    if let Some((split_idx, _)) = best_x_split {
        let (left_slice, right_slice) = lines.split_at(split_idx);
        let left_min_y = left_slice.iter().map(|l| l.y0).fold(f32::INFINITY, f32::min);
        let left_max_y = left_slice.iter().map(|l| l.y1).fold(f32::NEG_INFINITY, f32::max);
        let right_min_y = right_slice.iter().map(|l| l.y0).fold(f32::INFINITY, f32::min);
        let right_max_y = right_slice.iter().map(|l| l.y1).fold(f32::NEG_INFINITY, f32::max);
        let vertically_overlapping = left_min_y <= right_max_y && right_min_y <= left_max_y;
        if vertically_overlapping {
            let right = lines.split_off(split_idx);
            let mut result = xy_cut(lines);
            result.extend(xy_cut(right));
            return result;
        }
    }

    // 2. Try Horizontal Cut (Y-projection): split at a clear vertical whitespace band.
    lines.sort_by(|a, b| {
        b.y1.partial_cmp(&a.y1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.x0.partial_cmp(&b.x0).unwrap_or(std::cmp::Ordering::Equal))
    });

    let y_gap_threshold = (median_line_height(&lines) * 1.5).max(6.0);
    let mut min_y0 = lines[0].y0;
    let mut best_y_split: Option<(usize, f32)> = None;

    for (idx, line) in lines.iter().enumerate().skip(1) {
        let gap = min_y0 - line.y1;
        if gap > y_gap_threshold {
            if best_y_split.map_or(true, |(_, best_gap)| gap > best_gap) {
                best_y_split = Some((idx, gap));
            }
        }
        min_y0 = min_y0.min(line.y0);
    }

    if let Some((split_idx, _)) = best_y_split {
        let bottom = lines.split_off(split_idx);
        let mut result = xy_cut(lines);
        result.extend(xy_cut(bottom));
        return result;
    }

    // 3. Leaf region: sort top-to-bottom, left-to-right.
    lines.sort_by(|a, b| {
        b.y1.partial_cmp(&a.y1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.x0.partial_cmp(&b.x0).unwrap_or(std::cmp::Ordering::Equal))
    });
    lines
}

fn format_lines(lines: &[TextLine]) -> String {
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            let prev = &lines[i - 1];
            let jumped_column = line.y0 > prev.y1;
            let paragraph_gap = (prev.y0 - line.y1) > line.font_size.max(6.0) * 0.8;
            if jumped_column || paragraph_gap {
                out.push_str("\n\n");
            } else {
                out.push('\n');
            }
        }
        out.push_str(&line.text);
    }
    out
}

fn format_footnotes(lines: &[TextLine]) -> String {
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            let prev = &lines[i - 1];
            let is_new_footnote = starts_with_footnote_marker(&line.text);
            let large_gap = (prev.y0 - line.y1) > line.font_size.max(6.0) * 1.8;
            if is_new_footnote || large_gap {
                out.push_str("\n\n");
            } else {
                out.push('\n');
            }
        }
        out.push_str(&line.text);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(x: f32, y: f32, width: f32, height: f32, font_size: f32, text: &str) -> LayoutSpan {
        LayoutSpan {
            x,
            y,
            width,
            height,
            font_size,
            text: text.to_string(),
        }
    }

    #[test]
    fn test_single_column_reading_order() {
        let spans = vec![
            span(72.0, 700.0, 400.0, 12.0, 12.0, "First line of single column."),
            span(72.0, 680.0, 400.0, 12.0, 12.0, "Second line of single column."),
            span(72.0, 660.0, 400.0, 12.0, 12.0, "Third line of single column."),
        ];
        let md = order_page_spans_to_markdown(&spans, 792.0);
        let pos1 = md.find("First line").expect("missing first line");
        let pos2 = md.find("Second line").expect("missing second line");
        let pos3 = md.find("Third line").expect("missing third line");
        assert!(pos1 < pos2 && pos2 < pos3, "Expected top-to-bottom order, got:\n{}", md);
    }

    #[test]
    fn test_two_column_interleaved_and_reversed_order() {
        // Content stream has right column before left column and interleaved lines.
        let spans = vec![
            span(320.0, 700.0, 200.0, 12.0, 11.0, "Right col line 1."),
            span(72.0, 700.0, 200.0, 12.0, 11.0, "Left col line 1."),
            span(320.0, 684.0, 200.0, 12.0, 11.0, "Right col line 2."),
            span(72.0, 684.0, 200.0, 12.0, 11.0, "Left col line 2."),
            span(72.0, 668.0, 200.0, 12.0, 11.0, "Left col line 3."),
            span(320.0, 668.0, 200.0, 12.0, 11.0, "Right col line 3."),
        ];
        let md = order_page_spans_to_markdown(&spans, 792.0);
        let l1 = md.find("Left col line 1.").unwrap();
        let l2 = md.find("Left col line 2.").unwrap();
        let l3 = md.find("Left col line 3.").unwrap();
        let r1 = md.find("Right col line 1.").unwrap();
        let r2 = md.find("Right col line 2.").unwrap();
        let r3 = md.find("Right col line 3.").unwrap();
        assert!(
            l1 < l2 && l2 < l3 && l3 < r1 && r1 < r2 && r2 < r3,
            "Expected all left column before right column, got:\n{}",
            md
        );
    }

    #[test]
    fn test_full_width_header_above_two_columns() {
        let spans = vec![
            span(72.0, 740.0, 450.0, 18.0, 18.0, "Paper Title Spanning Full Width"),
            span(72.0, 710.0, 450.0, 12.0, 11.0, "Abstract: This spans both columns."),
            // Left column
            span(72.0, 660.0, 200.0, 11.0, 11.0, "Left body 1."),
            span(72.0, 644.0, 200.0, 11.0, 11.0, "Left body 2."),
            // Right column
            span(320.0, 660.0, 200.0, 11.0, 11.0, "Right body 1."),
            span(320.0, 644.0, 200.0, 11.0, 11.0, "Right body 2."),
        ];
        let md = order_page_spans_to_markdown(&spans, 792.0);
        let title = md.find("Paper Title").unwrap();
        let abs = md.find("Abstract:").unwrap();
        let l1 = md.find("Left body 1.").unwrap();
        let l2 = md.find("Left body 2.").unwrap();
        let r1 = md.find("Right body 1.").unwrap();
        let r2 = md.find("Right body 2.").unwrap();
        assert!(
            title < abs && abs < l1 && l1 < l2 && l2 < r1 && r1 < r2,
            "Expected full-width header, then left col, then right col, got:\n{}",
            md
        );
    }

    #[test]
    fn test_page_bottom_footnotes_separated() {
        let spans = vec![
            // Left column body
            span(72.0, 700.0, 200.0, 11.0, 11.0, "Left body paragraph."),
            // Right column body
            span(320.0, 700.0, 200.0, 11.0, 11.0, "Right body paragraph."),
            // Bottom-left footnote (smaller font, in bottom 25% of 792pt page)
            span(72.0, 80.0, 200.0, 8.5, 8.5, "1 This is a page-bottom footnote."),
        ];
        let md = order_page_spans_to_markdown(&spans, 792.0);
        let l = md.find("Left body paragraph.").unwrap();
        let r = md.find("Right body paragraph.").unwrap();
        let fn_pos = md.find("1 This is a page-bottom footnote.").unwrap();
        assert!(
            l < r && r < fn_pos,
            "Expected footnote after both body columns, got:\n{}",
            md
        );
        assert!(
            md.contains("---\n**Footnotes:**"),
            "Expected footnote separator, got:\n{}",
            md
        );
    }

    #[test]
    fn test_three_column_and_mixed_layout() {
        // 3-column layout
        let spans_3col = vec![
            span(400.0, 700.0, 120.0, 11.0, 11.0, "Col3 line 1."),
            span(72.0, 700.0, 120.0, 11.0, 11.0, "Col1 line 1."),
            span(236.0, 700.0, 120.0, 11.0, 11.0, "Col2 line 1."),
            span(236.0, 684.0, 120.0, 11.0, 11.0, "Col2 line 2."),
            span(72.0, 684.0, 120.0, 11.0, 11.0, "Col1 line 2."),
            span(400.0, 684.0, 120.0, 11.0, 11.0, "Col3 line 2."),
        ];
        let md3 = order_page_spans_to_markdown(&spans_3col, 792.0);
        let c1_1 = md3.find("Col1 line 1.").unwrap();
        let c1_2 = md3.find("Col1 line 2.").unwrap();
        let c2_1 = md3.find("Col2 line 1.").unwrap();
        let c2_2 = md3.find("Col2 line 2.").unwrap();
        let c3_1 = md3.find("Col3 line 1.").unwrap();
        let c3_2 = md3.find("Col3 line 2.").unwrap();
        assert!(
            c1_1 < c1_2 && c1_2 < c2_1 && c2_1 < c2_2 && c2_2 < c3_1 && c3_1 < c3_2,
            "Expected 3-column reading order, got:\n{}",
            md3
        );

        // Mixed layout: full-width title -> 2-col body -> full-width block -> 2-col conclusion
        let spans_mixed = vec![
            span(72.0, 740.0, 450.0, 16.0, 16.0, "Mixed Layout Title"),
            span(320.0, 690.0, 200.0, 11.0, 11.0, "Body right 1."),
            span(72.0, 690.0, 200.0, 11.0, 11.0, "Body left 1."),
            span(72.0, 640.0, 450.0, 11.0, 11.0, "Full-width middle section."),
            span(320.0, 590.0, 200.0, 11.0, 11.0, "Conclusion right 1."),
            span(72.0, 590.0, 200.0, 11.0, 11.0, "Conclusion left 1."),
        ];
        let md_mixed = order_page_spans_to_markdown(&spans_mixed, 792.0);
        let t = md_mixed.find("Mixed Layout Title").unwrap();
        let bl = md_mixed.find("Body left 1.").unwrap();
        let br = md_mixed.find("Body right 1.").unwrap();
        let mid = md_mixed.find("Full-width middle section.").unwrap();
        let cl = md_mixed.find("Conclusion left 1.").unwrap();
        let cr = md_mixed.find("Conclusion right 1.").unwrap();
        assert!(
            t < bl && bl < br && br < mid && mid < cl && cl < cr,
            "Expected mixed layout order, got:\n{}",
            md_mixed
        );
    }

    #[test]
    fn test_multiline_footnotes_and_varied_markers() {
        let spans = vec![
            span(72.0, 700.0, 400.0, 11.0, 11.0, "Main body text."),
            // Footnote 1: wraps across 2 lines with `1.` marker
            span(72.0, 110.0, 400.0, 8.5, 8.5, "1. First footnote line one"),
            span(82.0, 99.0, 380.0, 8.5, 8.5, "continuation of first footnote."),
            // Footnote 2: `[1]` marker
            span(72.0, 82.0, 400.0, 8.5, 8.5, "[1] Bracketed footnote."),
            // Footnote 3: `*` marker
            span(72.0, 68.0, 400.0, 8.5, 8.5, "* Asterisk footnote."),
            // Footnote 4: `†` marker
            span(72.0, 54.0, 400.0, 8.5, 8.5, "† Dagger footnote."),
        ];
        let md = order_page_spans_to_markdown(&spans, 792.0);
        assert!(
            md.contains("1. First footnote line one\ncontinuation of first footnote."),
            "Expected wrapped footnote lines to stay grouped with single newline, got:\n{}",
            md
        );
        assert!(md.contains("[1] Bracketed footnote."), "got:\n{}", md);
        assert!(md.contains("* Asterisk footnote."), "got:\n{}", md);
        assert!(md.contains("† Dagger footnote."), "got:\n{}", md);
    }

    #[test]
    fn test_running_headers_footers_and_page_numbers() {
        let spans = vec![
            span(72.0, 765.0, 100.0, 9.0, 9.0, "CONFIDENTIAL"),
            span(72.0, 700.0, 400.0, 11.0, 11.0, "Body paragraph line 1."),
            span(72.0, 684.0, 400.0, 11.0, 11.0, "Body paragraph line 2."),
            span(250.0, 30.0, 80.0, 9.0, 9.0, "Page 3 of 12"),
        ];
        let md = order_page_spans_to_markdown(&spans, 792.0);
        assert!(
            !md.contains("**Footnotes:**"),
            "Running footer should not be misclassified as a footnote, got:\n{}",
            md
        );
        assert!(
            !md.contains("CONFIDENTIAL\nBody paragraph"),
            "Running header should not be spliced into body paragraph, got:\n{}",
            md
        );
        assert!(
            !md.contains("Page 3 of 12"),
            "Running page number should be stripped, got:\n{}",
            md
        );
    }

    #[test]
    fn test_wide_spanning_table_not_split_by_xycut() {
        let spans = vec![
            span(72.0, 700.0, 200.0, 11.0, 11.0, "Left col above."),
            span(320.0, 700.0, 200.0, 11.0, 11.0, "Right col above."),
            // Wide spanning table row across both columns
            span(72.0, 650.0, 450.0, 11.0, 11.0, "ColA | ColB | ColC | ColD"),
            span(72.0, 600.0, 200.0, 11.0, 11.0, "Left col below."),
            span(320.0, 600.0, 200.0, 11.0, 11.0, "Right col below."),
        ];
        let md = order_page_spans_to_markdown(&spans, 792.0);
        assert!(
            md.contains("ColA | ColB | ColC | ColD"),
            "Wide spanning table row must remain intact, got:\n{}",
            md
        );
        let above_l = md.find("Left col above.").unwrap();
        let above_r = md.find("Right col above.").unwrap();
        let table = md.find("ColA | ColB | ColC | ColD").unwrap();
        let below_l = md.find("Left col below.").unwrap();
        let below_r = md.find("Right col below.").unwrap();
        assert!(
            above_l < above_r && above_r < table && table < below_l && below_l < below_r,
            "Expected wide table between 2-column sections, got:\n{}",
            md
        );
    }

    #[test]
    fn test_verso_recto_running_headers_stripped() {
        let spans = vec![
            // Verso running header in top margin
            span(72.0, 765.0, 180.0, 9.0, 9.0, "12  Postext Magazine"),
            // Normal body heading & text (outside margin)
            span(72.0, 700.0, 200.0, 14.0, 14.0, "1. Introduction"),
            span(72.0, 680.0, 400.0, 11.0, 11.0, "Body paragraph text."),
            // Recto running footer in bottom margin
            span(400.0, 30.0, 120.0, 9.0, 9.0, "Chapter 3  13"),
        ];
        let md = order_page_spans_to_markdown(&spans, 792.0);
        assert!(
            !md.contains("Postext Magazine"),
            "Verso running header should be stripped, got:\n{}",
            md
        );
        assert!(
            !md.contains("Chapter 3"),
            "Recto running footer should be stripped, got:\n{}",
            md
        );
        assert!(
            md.contains("1. Introduction") && md.contains("Body paragraph text."),
            "Normal heading and body should remain intact, got:\n{}",
            md
        );
    }

    #[test]
    fn test_column_break_does_not_hoist_line_above_preceding_paragraph() {
        // Left column has a paragraph, a vertical gap (column break / paragraph gap),
        // and another line below it; right column has text across the gutter.
        // Vertical cut must be preferred over horizontal band split so the left column
        // stays in order and is emitted completely before the right column.
        let spans = vec![
            span(72.0, 700.0, 180.0, 11.0, 11.0, "Left para 1 line 1."),
            span(72.0, 684.0, 180.0, 11.0, 11.0, "Left para 1 line 2."),
            // Large vertical gap in left column, while right column has a line at y=692
            span(320.0, 692.0, 180.0, 11.0, 11.0, "Right col line 1."),
            span(72.0, 640.0, 180.0, 11.0, 11.0, "Left para 2 line 1."),
            span(320.0, 640.0, 180.0, 11.0, 11.0, "Right col line 2."),
        ];
        let md = order_page_spans_to_markdown(&spans, 792.0);
        let l1 = md.find("Left para 1 line 1.").unwrap();
        let l2 = md.find("Left para 1 line 2.").unwrap();
        let l3 = md.find("Left para 2 line 1.").unwrap();
        let r1 = md.find("Right col line 1.").unwrap();
        let r2 = md.find("Right col line 2.").unwrap();
        assert!(
            l1 < l2 && l2 < l3 && l3 < r1 && r1 < r2,
            "Expected left column completely before right column, got:\n{}",
            md
        );
    }

    #[test]
    fn test_cross_page_repeating_single_space_verso_recto_headers_stripped() {
        let page_height = 792.0;
        // 6 pages: even pages (0, 2, 4) have single-space verso header "12 Magazine Title",
        // odd pages (1, 3, 5) have single-space recto header "Chapter 3 13".
        // Each normalized pattern appears on 3 distinct pages -> both should be stripped,
        // while body and footnote lines are preserved.
        let mut pages = Vec::new();
        let footnote_words = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta"];
        for i in 0..6 {
            let header_text = if i % 2 == 0 {
                format!("{} Magazine Title", 10 + i)
            } else {
                format!("Chapter {} {}", i, 10 + i)
            };
            let spans = vec![
                span(72.0, 750.0, 180.0, 10.0, 10.0, &header_text),
                span(72.0, 680.0, 300.0, 12.0, 12.0, &format!("Body content on page {}.", i + 1)),
                span(72.0, 40.0, 260.0, 9.0, 9.0, &format!("{} {} footnote.", i + 1, footnote_words[i])),
            ];
            pages.push((spans, page_height));
        }

        let repeating = detect_repeating_margin_headers_footers(&pages);
        assert!(repeating.iter().any(|(p, _)| p == "# Magazine Title"));
        assert!(repeating.iter().any(|(p, _)| p == "Chapter # #"));

        for (i, (spans, h)) in pages.iter().enumerate() {
            let md = order_page_spans_to_markdown_with_repeating(spans, *h, &repeating);
            assert!(
                !md.contains("Magazine Title") && !md.contains("Chapter "),
                "Page {} running header should be stripped, got:\n{}",
                i,
                md
            );
            assert!(
                md.contains(&format!("Body content on page {}.", i + 1)),
                "Page {} body should be preserved, got:\n{}",
                i,
                md
            );
            assert!(
                md.contains(&format!("{} footnote.", footnote_words[i])),
                "Page {} footnote should be preserved, got:\n{}",
                i,
                md
            );
        }
    }

    #[test]
    fn test_cross_page_skips_short_documents() {
        let page_height = 792.0;
        let pages = vec![
            (vec![span(72.0, 750.0, 180.0, 10.0, 10.0, "12 Magazine Title")], page_height),
            (vec![span(72.0, 750.0, 180.0, 10.0, 10.0, "14 Magazine Title")], page_height),
        ];
        let repeating = detect_repeating_margin_headers_footers(&pages);
        assert!(repeating.is_empty(), "Documents with < 3 pages should not trigger cross-page stripping");
    }

    #[test]
    fn test_repeating_header_at_15_percent_from_top_detected_by_geometry() {
        let page_height = 1000.0;
        let bodies = [
            "First page body.",
            "Second page body.",
            "Third page body.",
            "Fourth page body.",
        ];
        let pages: Vec<(Vec<LayoutSpan>, f32)> = (0..4)
            .map(|i| {
                (
                    vec![
                        span(72.0, 850.0, 200.0, 10.0, 10.0, &format!("MAGAZINE 2020 · {}", i + 1)),
                        span(72.0, 700.0, 400.0, 12.0, 12.0, bodies[i]),
                    ],
                    page_height,
                )
            })
            .collect();

        let repeating = detect_repeating_margin_headers_footers(&pages);
        assert!(
            repeating.iter().any(|(p, _)| p == "MAGAZINE # · #"),
            "Expected geometry-based detector to find repeating topmost header at 15% from top, got: {:?}",
            repeating
        );

        let md = order_page_spans_to_markdown_with_repeating(&pages[0].0, page_height, &repeating);
        assert!(
            !md.contains("MAGAZINE 2020"),
            "Repeating header should be stripped, got:\n{}",
            md
        );
        assert!(md.contains("First page body."));
    }

    #[test]
    fn test_repeating_body_line_at_varying_y_not_stripped() {
        let page_height = 1000.0;
        let y_positions = [700.0, 550.0, 400.0, 620.0];
        let pages: Vec<(Vec<LayoutSpan>, f32)> = y_positions
            .iter()
            .enumerate()
            .map(|(i, &y)| {
                (
                    vec![
                        span(72.0, 900.0, 200.0, 10.0, 10.0, &format!("Unique Title {}", i)),
                        span(72.0, y, 200.0, 12.0, 12.0, "Note: see appendix."),
                        span(72.0, 100.0, 200.0, 12.0, 12.0, &format!("Footer {}", i)),
                    ],
                    page_height,
                )
            })
            .collect();

        let repeating = detect_repeating_margin_headers_footers(&pages);
        assert!(
            !repeating.iter().any(|(p, _)| p == "Note: see appendix."),
            "Body line at varying Y should not be detected as repeating header/footer"
        );
    }

    #[test]
    fn test_normalize_digits_strips_emphasis_markers() {
        assert_eq!(normalize_digits("**5**"), "#");
        assert_eq!(normalize_digits("_Page 12_"), "Page #");
    }

    #[test]
    fn test_dense_7pt_paragraphs_y_cut() {
        // Two 7pt paragraphs separated by 12pt gap (> 7.0 * 1.5 = 10.5, > 6.0 floor, < 16.0 old floor)
        let spans = vec![
            span(72.0, 700.0, 200.0, 7.0, 7.0, "Para 1 line 1."),
            span(72.0, 692.0, 200.0, 7.0, 7.0, "Para 1 line 2."),
            span(72.0, 673.0, 200.0, 7.0, 7.0, "Para 2 line 1."),
            span(72.0, 665.0, 200.0, 7.0, 7.0, "Para 2 line 2."),
        ];
        let lines = group_spans_into_lines(&spans);
        let y_gap_threshold = (median_line_height(&lines) * 1.5).max(6.0);
        assert!(
            y_gap_threshold < 14.0,
            "Expected y_gap_threshold < 14.0 for 7pt layout (below old 16pt floor), got {}",
            y_gap_threshold
        );
    }

    #[test]
    fn test_large_poster_edge_proximity() {
        // On a 2400pt poster, edge proximity is (2400 * 0.03).max(font * 2.0) = 72pt.
        // A line 50pt below max_y0 should be an edge candidate.
        let line = TextLine {
            x0: 72.0,
            y0: 2300.0,
            x1: 272.0,
            y1: 2290.0,
            font_size: 12.0,
            text: "Poster Header".to_string(),
            trailing_ws: false,
        };
        let (is_top, _) = is_edge_candidate(&line, 2350.0, 100.0, 2400.0, 12.0);
        assert!(is_top, "Expected line 50pt from top on 2400pt poster to be an edge candidate");
    }

    #[test]
    fn test_running_header_stripped_when_folio_closer_to_edge() {
        let page_height = 800.0;
        // Pages 0..3 have the running header at y0=740.0.
        // Page 3 also has a folio ("4") closer to the top edge at y0=780.0 (40pt above header).
        // Body text at y0=500.0 also happens to contain the same text on page 3, which must NOT be stripped.
        let mut pages = Vec::new();
        for i in 0..4 {
            let mut spans = vec![
                span(72.0, 740.0, 250.0, 10.0, 10.0, "CHAPTER I · THE BEGINNING"),
                span(72.0, 600.0, 400.0, 12.0, 12.0, &format!("Body paragraph on page {i}.")),
                span(72.0, 100.0, 400.0, 12.0, 12.0, &format!("Closing line {i}.")),
            ];
            if i == 3 {
                spans.push(span(500.0, 780.0, 520.0, 10.0, 10.0, "4"));
                spans.push(span(72.0, 500.0, 250.0, 12.0, 12.0, "CHAPTER I · THE BEGINNING"));
            }
            pages.push((spans, page_height));
        }

        let repeating = detect_repeating_margin_headers_footers(&pages);
        let md_page3 = order_page_spans_to_markdown_with_repeating(&pages[3].0, page_height, &repeating);
        assert!(
            md_page3.contains("Body paragraph on page 3."),
            "Expected body paragraph to be preserved"
        );
        // The running header at y0=740.0 must be stripped, while the body occurrence at y0=500.0 is preserved
        assert_eq!(
            md_page3.matches("CHAPTER I · THE BEGINNING").count(),
            1,
            "Expected running header at y0=740.0 to be stripped even with folio at y0=780.0, but body text at y0=500.0 preserved; got:\n{md_page3}"
        );
    }
}
