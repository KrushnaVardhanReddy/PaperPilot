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
}

/// Orders page spans using recursive XY-cut column detection and separates
/// page-bottom footnotes, returning clean Markdown text for the page.
pub(crate) fn order_page_spans_to_markdown(spans: &[LayoutSpan], page_height: f32) -> String {
    let lines = group_spans_into_lines(spans);
    if lines.is_empty() {
        return String::new();
    }

    let median_font = median_font_size(&lines);
    let bottom_threshold = if page_height > 0.0 {
        page_height * 0.25
    } else {
        180.0
    };

    let mut body_lines = Vec::new();
    let mut footnote_lines = Vec::new();

    for line in lines {
        let is_bottom = line.y0 < bottom_threshold;
        let is_smaller_font = median_font > 0.0 && line.font_size < median_font * 0.88;
        let has_marker = starts_with_footnote_marker(&line.text);
        if is_bottom && (is_smaller_font || has_marker) {
            footnote_lines.push(line);
        } else {
            body_lines.push(line);
        }
    }

    let ordered_body = xy_cut(body_lines);
    let mut out = format_lines(&ordered_body);

    if !footnote_lines.is_empty() {
        footnote_lines.sort_by(|a, b| {
            b.y1.partial_cmp(&a.y1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.x0.partial_cmp(&b.x0).unwrap_or(std::cmp::Ordering::Equal))
        });
        if !out.is_empty() {
            out.push_str("\n\n---\n**Footnotes:**\n\n");
        } else {
            out.push_str("**Footnotes:**\n\n");
        }
        out.push_str(&format_footnotes(&footnote_lines));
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
                if !last.text.ends_with(' ') && !s.text.starts_with(' ') {
                    last.text.push(' ');
                }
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
    let mut heights: Vec<f32> = lines.iter().map(|l| (l.y1 - l.y0).max(8.0)).collect();
    heights.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    heights[heights.len() / 2]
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

    // 1. Try Horizontal Cut (Y-projection): split at a clear vertical whitespace band.
    lines.sort_by(|a, b| {
        b.y1.partial_cmp(&a.y1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.x0.partial_cmp(&b.x0).unwrap_or(std::cmp::Ordering::Equal))
    });

    let y_gap_threshold = (median_line_height(&lines) * 1.5).max(16.0);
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

    // 2. Try Vertical Cut (X-projection): split at a clear vertical column gutter.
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
        let right = lines.split_off(split_idx);
        let mut result = xy_cut(lines);
        result.extend(xy_cut(right));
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
            out.push_str("\n\n");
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
}
