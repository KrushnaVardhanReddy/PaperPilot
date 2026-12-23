//! Formula / math equation extraction to LaTeX for academic PDFs (Spec 209).
//!
//! Uses `pdf_oxide::api::Pdf::extract_spans` to detect display and inline math
//! from font cues, math symbols, subscript/superscript baseline shifts, and
//! trailing equation numbers such as `(1)`, `(2)`. Pure Rust, zero new deps.

use paperpilot_core::error::PdfError;
use pdf_oxide::layout::TextSpan;
use serde::{Deserialize, Serialize};

/// Tight bounding box in PDF points for an extracted equation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MathBBox {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl MathBBox {
    pub fn width(&self) -> f32 {
        (self.x1 - self.x0).max(0.0)
    }

    pub fn height(&self) -> f32 {
        (self.y1 - self.y0).max(0.0)
    }
}

/// A single extracted inline or display mathematical formula.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtractedEquation {
    /// 1-indexed page number.
    pub page: u32,
    /// `true` for display equations (`$$...$$`), `false` for inline (`$...$`).
    pub display: bool,
    /// Clean LaTeX string wrapped in `$...$` (inline) or `$$...$$` (display).
    pub latex: String,
    /// Optional trailing equation number detected on display lines (e.g. `"(1)"`).
    pub equation_number: Option<String>,
    /// Tight bounding box around the equation spans in PDF points.
    pub bbox: MathBBox,
}

const MATH_SYMBOL_MAP: &[(char, &str)] = &[
    // Greek lowercase
    ('α', r"\alpha"),
    ('β', r"\beta"),
    ('γ', r"\gamma"),
    ('δ', r"\delta"),
    ('ε', r"\epsilon"),
    ('ϵ', r"\varepsilon"),
    ('ζ', r"\zeta"),
    ('η', r"\eta"),
    ('θ', r"\theta"),
    ('ϑ', r"\vartheta"),
    ('ι', r"\iota"),
    ('κ', r"\kappa"),
    ('λ', r"\lambda"),
    ('μ', r"\mu"),
    ('ν', r"\nu"),
    ('ξ', r"\xi"),
    ('π', r"\pi"),
    ('ϖ', r"\varpi"),
    ('ρ', r"\rho"),
    ('ϱ', r"\varrho"),
    ('σ', r"\sigma"),
    ('ς', r"\varsigma"),
    ('τ', r"\tau"),
    ('υ', r"\upsilon"),
    ('φ', r"\phi"),
    ('ϕ', r"\varphi"),
    ('χ', r"\chi"),
    ('ψ', r"\psi"),
    ('ω', r"\omega"),
    // Greek uppercase
    ('Γ', r"\Gamma"),
    ('Δ', r"\Delta"),
    ('Θ', r"\Theta"),
    ('Λ', r"\Lambda"),
    ('Ξ', r"\Xi"),
    ('Π', r"\Pi"),
    ('Σ', r"\Sigma"),
    ('Υ', r"\Upsilon"),
    ('Φ', r"\Phi"),
    ('Ψ', r"\Psi"),
    ('Ω', r"\Omega"),
    // Big operators & calculus
    ('∑', r"\sum"),
    ('∏', r"\prod"),
    ('∫', r"\int"),
    ('∬', r"\iint"),
    ('∮', r"\oint"),
    ('∇', r"\nabla"),
    ('∂', r"\partial"),
    ('∞', r"\infty"),
    // Relations
    ('≤', r"\leq"),
    ('≥', r"\geq"),
    ('≠', r"\neq"),
    ('≈', r"\approx"),
    ('≡', r"\equiv"),
    ('∼', r"\sim"),
    ('∝', r"\propto"),
    ('∈', r"\in"),
    ('∉', r"\notin"),
    ('⊂', r"\subset"),
    ('⊆', r"\subseteq"),
    ('⊃', r"\supset"),
    ('⊇', r"\supseteq"),
    // Set / logic / operators
    ('∪', r"\cup"),
    ('∩', r"\cap"),
    ('∀', r"\forall"),
    ('∃', r"\exists"),
    ('¬', r"\neg"),
    ('∧', r"\land"),
    ('∨', r"\lor"),
    ('⊤', r"\top"),
    ('⊥', r"\bot"),
    ('±', r"\pm"),
    ('∓', r"\mp"),
    ('×', r"\times"),
    ('÷', r"\div"),
    ('·', r"\cdot"),
    ('⊗', r"\otimes"),
    ('⊕', r"\oplus"),
    // Arrows
    ('→', r"\to"),
    ('←', r"\leftarrow"),
    ('↔', r"\leftrightarrow"),
    ('⇒', r"\Rightarrow"),
    ('⇐', r"\Leftarrow"),
    ('⇔', r"\Leftrightarrow"),
    ('↦', r"\mapsto"),
    // Delimiters
    ('⟨', r"\langle"),
    ('⟩', r"\rangle"),
    ('‖', r"\|"),
    // Roots (also handled specially for √(...))
    ('√', r"\sqrt"),
];

fn is_math_symbol(c: char) -> bool {
    MATH_SYMBOL_MAP.iter().any(|(sym, _)| *sym == c)
}

fn is_math_font(font_name: &str) -> bool {
    let lower = font_name.to_ascii_lowercase();
    const MARKERS: &[&str] = &[
        "cmmi", "cmsy", "cmex", "msam", "msbm", "mtmi", "mtsy", "mtex", "math", "symbol", "stix",
        "eufr", "eufm", "eusb", "eusm", "wasy", "stmary", "lmmi", "lmsy", "lmex",
    ];
    MARKERS.iter().any(|m| lower.contains(m))
}

fn is_equation_number(text: &str) -> bool {
    let t = text.trim();
    if !(t.starts_with('(') && t.ends_with(')') && t.len() >= 3 && t.len() <= 10) {
        return false;
    }
    let inner = &t[1..t.len() - 1];
    let mut saw_digit = false;
    for c in inner.chars() {
        if c.is_ascii_digit() {
            saw_digit = true;
        } else if c != '.' && !c.is_ascii_lowercase() {
            return false;
        }
    }
    saw_digit
}

fn replace_math_symbols(text: &str) -> String {
    if !text.chars().any(|c| c == '√' || is_math_symbol(c)) {
        return text.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    let mut out = String::with_capacity(text.len() + 8);
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '√' {
            if !out.is_empty() && !out.ends_with(' ') && !out.ends_with('{') && !out.ends_with('(') {
                out.push(' ');
            }
            let mut j = i + 1;
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            if j < chars.len() && chars[j] == '(' {
                let mut depth = 0usize;
                let mut k = j;
                while k < chars.len() {
                    if chars[k] == '(' {
                        depth += 1;
                    } else if chars[k] == ')' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    k += 1;
                }
                if depth == 0 && k < chars.len() {
                    let inner: String = chars[j + 1..k].iter().collect();
                    out.push_str(r"\sqrt{");
                    out.push_str(&replace_math_symbols(&inner));
                    out.push('}');
                    i = k + 1;
                    continue;
                }
            }
            out.push_str(r"\sqrt ");
            i += 1;
            continue;
        }
        if let Some((_, latex)) = MATH_SYMBOL_MAP.iter().find(|(sym, _)| *sym == c) {
            if !out.is_empty() && !out.ends_with(' ') && !out.ends_with('{') && !out.ends_with('(') {
                out.push(' ');
            }
            out.push_str(latex);
            out.push(' ');
        } else {
            out.push(c);
        }
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Debug, Clone)]
struct IndexedSpan<'a> {
    span: &'a TextSpan,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    y_center: f32,
    font_size: f32,
    text: &'a str,
}

impl<'a> IndexedSpan<'a> {
    fn from_span(span: &'a TextSpan) -> Option<Self> {
        let text = span.text.trim();
        if text.is_empty() {
            return None;
        }
        let x0 = span.bbox.x;
        let y0 = span.bbox.y;
        let w = span.bbox.width;
        let h = span.bbox.height;
        if !(x0.is_finite() && y0.is_finite() && w.is_finite() && h.is_finite()) {
            return None;
        }
        let x1 = x0 + w.max(0.0);
        let y1 = y0 + h.max(0.0);
        let font_size = if span.font_size.is_finite() && span.font_size > 0.0 {
            span.font_size
        } else {
            h.max(1.0)
        };
        Some(Self {
            span,
            x0,
            y0,
            x1,
            y1,
            y_center: (y0 + y1) * 0.5,
            font_size,
            text,
        })
    }

    fn has_math_symbol(&self) -> bool {
        self.text.chars().any(is_math_symbol)
    }

    fn has_math_font(&self) -> bool {
        is_math_font(&self.span.font_name)
    }

    fn is_math_connector(&self) -> bool {
        let t = self.text;
        t.len() <= 3
            && t.chars().all(|c| {
                matches!(
                    c,
                    '=' | '+' | '-' | '/' | '*' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | '.' | ':' | ';' | '|' | '^' | '_'
                )
            })
    }
}

fn cluster_spans_into_lines<'a>(spans: &'a [TextSpan]) -> Vec<Vec<IndexedSpan<'a>>> {
    let mut items: Vec<IndexedSpan<'a>> = spans.iter().filter_map(IndexedSpan::from_span).collect();
    if items.is_empty() {
        return Vec::new();
    }

    // Sort top-to-bottom (descending y_center in PDF coordinates), then left-to-right.
    items.sort_by(|a, b| {
        b.y_center
            .partial_cmp(&a.y_center)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.x0.partial_cmp(&b.x0).unwrap_or(std::cmp::Ordering::Equal))
    });

    let mut lines: Vec<(f32, f32, Vec<IndexedSpan<'a>>)> = Vec::new();
    for item in items {
        let mut matched_idx = None;
        for (idx, (line_y, line_fs, _)) in lines.iter().enumerate().rev() {
            let tol = ((*line_fs).max(item.font_size) * 0.55).max(4.0);
            if (item.y_center - *line_y).abs() <= tol {
                matched_idx = Some(idx);
                break;
            }
        }
        if let Some(idx) = matched_idx {
            let (line_y, line_fs, line_items) = &mut lines[idx];
            // Keep the line baseline anchored toward the larger (non-script) font spans.
            if item.font_size > *line_fs * 1.05 {
                *line_y = item.y_center;
                *line_fs = item.font_size;
            }
            line_items.push(item);
        } else {
            lines.push((item.y_center, item.font_size, vec![item]));
        }
    }

    let mut result = Vec::new();
    for (_, line_fs, mut line) in lines {
        line.sort_by(|a, b| a.x0.partial_cmp(&b.x0).unwrap_or(std::cmp::Ordering::Equal));
        let gutter_tol = (line_fs * 4.0).max(36.0);
        let mut current: Vec<IndexedSpan<'a>> = Vec::new();
        for span in line {
            if let Some(prev) = current.last() {
                let gap = span.x0 - prev.x1;
                if gap > gutter_tol && !is_eq_number_token(span.text.trim()) {
                    result.push(std::mem::take(&mut current));
                }
            }
            current.push(span);
        }
        if !current.is_empty() {
            result.push(current);
        }
    }
    result
}

fn is_eq_number_token(s: &str) -> bool {
    (s.starts_with('(') && s.ends_with(')') && s.len() <= 10)
        || (s.starts_with('[') && s.ends_with(']') && s.len() <= 10)
}

fn is_big_operator(text: &str) -> bool {
    let t = text.trim();
    matches!(
        t,
        "∑" | "∏" | "∐" | "∫" | "∬" | "∭" | "∮" | "⋃" | "⋂" | "⋁" | "⋀" | "⨁" | "⨂" | "⨀"
    )
}

fn line_baseline_stats(line: &[IndexedSpan<'_>]) -> (f32, f32) {
    let non_op_max = line
        .iter()
        .filter(|s| !is_big_operator(s.text))
        .map(|s| s.font_size)
        .fold(0.0f32, f32::max);
    let max_font_size = if non_op_max > 0.0 {
        non_op_max
    } else {
        line.iter()
            .map(|s| s.font_size)
            .fold(0.0f32, f32::max)
            .max(1.0)
    };
    let mut normal_sizes: Vec<f32> = line
        .iter()
        .filter(|s| !is_big_operator(s.text) && s.font_size >= max_font_size * 0.85)
        .map(|s| s.font_size)
        .collect();
    normal_sizes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let base_font_size = if normal_sizes.is_empty() {
        max_font_size
    } else {
        normal_sizes[normal_sizes.len() / 2].max(1.0)
    };

    let mut ys: Vec<f32> = line
        .iter()
        .filter(|s| s.font_size >= base_font_size * 0.9)
        .map(|s| s.y_center)
        .collect();
    if ys.is_empty() {
        ys = line.iter().map(|s| s.y_center).collect();
    }
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let base_y = ys[ys.len() / 2];
    (base_y, base_font_size)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScriptKind {
    Normal,
    Sub,
    Sup,
}

fn classify_script(span: &IndexedSpan<'_>, base_y: f32, base_font_size: f32) -> ScriptKind {
    if span.font_size > base_font_size * 0.85 {
        return ScriptKind::Normal;
    }
    let dy = span.y_center - base_y;
    let threshold = (base_font_size * 0.12).max(0.8);
    if dy >= threshold {
        ScriptKind::Sup
    } else if dy <= -threshold {
        ScriptKind::Sub
    } else {
        ScriptKind::Normal
    }
}

fn compute_bbox(spans: &[IndexedSpan<'_>]) -> MathBBox {
    let mut x0 = f32::INFINITY;
    let mut y0 = f32::INFINITY;
    let mut x1 = f32::NEG_INFINITY;
    let mut y1 = f32::NEG_INFINITY;
    for s in spans {
        x0 = x0.min(s.x0);
        y0 = y0.min(s.y0);
        x1 = x1.max(s.x1);
        y1 = y1.max(s.y1);
    }
    MathBBox { x0, y0, x1, y1 }
}

fn format_spans_to_latex(spans: &[IndexedSpan<'_>], base_y: f32, base_font_size: f32) -> String {
    let mut out = String::new();
    let mut active_script: Option<ScriptKind> = None;
    for span in spans {
        let converted = replace_math_symbols(span.text);
        if converted.is_empty() {
            continue;
        }
        let kind = classify_script(span, base_y, base_font_size);
        match kind {
            ScriptKind::Sub | ScriptKind::Sup if !out.is_empty() => {
                if active_script != Some(kind) {
                    if active_script.is_some() {
                        out.push('}');
                    }
                    out.push_str(if kind == ScriptKind::Sub { "_{" } else { "^{" });
                    active_script = Some(kind);
                } else if out.ends_with(|c: char| c.is_ascii_alphabetic())
                    && converted.starts_with(|c: char| c.is_ascii_alphabetic())
                {
                    out.push(' ');
                }
                out.push_str(&converted);
            }
            _ => {
                if active_script.is_some() {
                    out.push('}');
                    active_script = None;
                }
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(&converted);
            }
        }
    }
    if active_script.is_some() {
        out.push('}');
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Extract equations from raw PDF bytes using `pdf_oxide` text spans.
///
/// `pages` is an optional list of 1-indexed page numbers to inspect.
/// When `None`, all pages are scanned.
pub fn extract_equations_bytes(
    pdf_bytes: &[u8],
    pages: Option<&[u32]>,
) -> Result<Vec<ExtractedEquation>, PdfError> {
    if pdf_bytes.is_empty() {
        return Ok(Vec::new());
    }

    let mut pdf = pdf_oxide::api::Pdf::from_bytes(pdf_bytes.to_vec())
        .map_err(|e| PdfError::Other(format!("pdf_oxide open failed: {e}")))?;

    let page_count = pdf
        .page_count()
        .map_err(|e| PdfError::Other(format!("pdf_oxide page_count failed: {e}")))?;

    let selected: Vec<u32> = match pages {
        Some(list) => list
            .iter()
            .copied()
            .filter(|&p| p >= 1 && (p as usize) <= page_count)
            .collect(),
        None => (1..=page_count as u32).collect(),
    };

    let mut equations = Vec::new();
    for page_num in selected {
        let spans = match pdf.extract_spans((page_num - 1) as usize) {
            Ok(s) => s,
            Err(_) => continue,
        };
        if spans.is_empty() {
            continue;
        }
        equations.extend(extract_equations_from_spans(page_num, &spans));
    }

    Ok(equations)
}

/// Extract equations on a single page from `pdf_oxide` `TextSpan` slices.
pub fn extract_equations_from_spans(page: u32, spans: &[TextSpan]) -> Vec<ExtractedEquation> {
    let lines = cluster_spans_into_lines(spans);
    let mut results = Vec::new();

    for line in lines {
        if line.is_empty() {
            continue;
        }
        let (base_y, base_font_size) = line_baseline_stats(&line);

        // Detect optional trailing equation number like "(1)", "(2.1)".
        let (body, eq_num) = if line.len() >= 2 && is_equation_number(line[line.len() - 1].text) {
            (
                &line[..line.len() - 1],
                Some(line[line.len() - 1].text.to_string()),
            )
        } else {
            (line.as_slice(), None)
        };
        if body.is_empty() {
            continue;
        }

        let symbol_count = body.iter().filter(|s| s.has_math_symbol()).count();
        let math_font_count = body.iter().filter(|s| s.has_math_font()).count();
        let script_count = body
            .iter()
            .filter(|s| classify_script(s, base_y, base_font_size) != ScriptKind::Normal)
            .count();

        let has_equals_in_body = body.iter().any(|s| s.text.contains('='));
        if symbol_count == 0
            && math_font_count == 0
            && script_count == 0
            && !(eq_num.is_some() && has_equals_in_body)
        {
            continue;
        }

        let full_text: String = body.iter().map(|s| s.text).collect::<Vec<_>>().join(" ");
        let word_count = full_text.split_whitespace().count();
        let has_sentence_break = full_text.contains(". ");
        let has_equals = full_text.contains('=');
        let total_chars: usize = body.iter().map(|s| s.text.chars().count()).sum();
        let math_chars: usize = body
            .iter()
            .filter(|s| {
                s.has_math_symbol()
                    || s.has_math_font()
                    || classify_script(s, base_y, base_font_size) != ScriptKind::Normal
            })
            .map(|s| s.text.chars().count())
            .sum();
        let math_char_ratio = if total_chars > 0 {
            (math_chars as f32) / (total_chars as f32)
        } else {
            0.0
        };

        let is_display = (eq_num.is_some()
            && (symbol_count > 0 || math_font_count > 0 || has_equals))
            || (!has_sentence_break
                && word_count <= 14
                && ((has_equals && (symbol_count > 0 || math_font_count > 0))
                    || math_char_ratio >= 0.5));

        if is_display {
            let inner = format_spans_to_latex(body, base_y, base_font_size);
            if !inner.is_empty() {
                results.push(ExtractedEquation {
                    page,
                    display: true,
                    latex: format!("$${inner}$$"),
                    equation_number: eq_num,
                    bbox: compute_bbox(body),
                });
            }
            continue;
        }

        // Inline math: group contiguous runs of math-like spans on this line.
        let mut i = 0;
        while i < body.len() {
            let is_math_span = |s: &IndexedSpan<'_>| {
                s.has_math_symbol()
                    || s.has_math_font()
                    || classify_script(s, base_y, base_font_size) != ScriptKind::Normal
            };
            if !is_math_span(&body[i]) {
                i += 1;
                continue;
            }
            let mut start = i;
            if start > 0
                && classify_script(&body[i], base_y, base_font_size) != ScriptKind::Normal
            {
                let prev_text = body[start - 1].span.text.trim();
                if !prev_text.is_empty()
                    && !prev_text.contains(' ')
                    && prev_text.len() <= 4
                    && prev_text.chars().all(|c| c.is_alphanumeric())
                {
                    start -= 1;
                }
            }
            let mut end = i;
            i += 1;
            while i < body.len() {
                if is_math_span(&body[i]) {
                    end = i;
                    i += 1;
                } else if body[i].is_math_connector()
                    && i + 1 < body.len()
                    && is_math_span(&body[i + 1])
                {
                    end = i + 1;
                    i += 2;
                } else {
                    break;
                }
            }
            let run = &body[start..=end];
            let has_strong_cue = run
                .iter()
                .any(|s| s.has_math_symbol() || s.has_math_font());
            if !has_strong_cue {
                continue;
            }
            let inner = format_spans_to_latex(run, base_y, base_font_size);
            if !inner.is_empty() && inner.chars().any(|c| c.is_alphanumeric()) {
                results.push(ExtractedEquation {
                    page,
                    display: false,
                    latex: format!("${inner}$"),
                    equation_number: None,
                    bbox: compute_bbox(run),
                });
            }
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdf_oxide::geometry::Rect;
    use pdf_oxide::layout::{Color, FontWeight, TextSpan};

    fn make_span(text: &str, x: f32, y: f32, w: f32, h: f32, font: &str, size: f32) -> TextSpan {
        TextSpan {
            text: text.to_string(),
            bbox: Rect {
                x,
                y,
                width: w,
                height: h,
            },
            font_name: font.to_string(),
            font_size: size,
            font_weight: FontWeight::Normal,
            is_italic: font.contains("MI") || font.contains("Italic"),
            color: Color::black(),
            ..Default::default()
        }
    }

    #[test]
    fn test_empty_pdf_bytes() {
        let eqs = extract_equations_bytes(&[], None).expect("empty bytes should succeed");
        assert!(eqs.is_empty());
    }

    #[test]
    fn test_display_equation_with_number_and_symbols() {
        let spans = vec![
            make_span("∑", 150.0, 400.0, 12.0, 12.0, "CMEX10", 12.0),
            make_span("x", 166.0, 400.0, 7.0, 10.0, "CMMI10", 10.0),
            make_span("i", 173.0, 397.0, 4.0, 7.0, "CMMI7", 7.0),
            make_span("=", 182.0, 400.0, 8.0, 10.0, "CMR10", 10.0),
            make_span("∫", 196.0, 400.0, 10.0, 12.0, "CMEX10", 12.0),
            make_span("f(x)", 208.0, 400.0, 20.0, 10.0, "CMMI10", 10.0),
            make_span("dx", 232.0, 400.0, 12.0, 10.0, "CMMI10", 10.0),
            make_span("(1)", 500.0, 400.0, 16.0, 10.0, "CMR10", 10.0),
        ];
        let eqs = extract_equations_from_spans(1, &spans);
        assert_eq!(eqs.len(), 1, "expected 1 display equation, got {eqs:?}");
        let eq = &eqs[0];
        assert_eq!(eq.page, 1);
        assert!(eq.display);
        assert_eq!(eq.equation_number.as_deref(), Some("(1)"));
        assert!(eq.latex.starts_with("$$") && eq.latex.ends_with("$$"));
        assert!(eq.latex.contains(r"\sum"), "latex: {}", eq.latex);
        assert!(eq.latex.contains(r"\int"), "latex: {}", eq.latex);
        assert!(eq.latex.contains("_{i}"), "expected subscript in {}", eq.latex);
        assert!(eq.bbox.x0 <= 150.5 && eq.bbox.x1 >= 243.5);
        assert!(eq.bbox.height() > 0.0);
    }

    #[test]
    fn test_inline_math_with_superscript_and_greek() {
        let spans = vec![
            make_span(
                "We observe that the loss",
                72.0,
                500.0,
                110.0,
                10.0,
                "Times-Roman",
                10.0,
            ),
            make_span("α", 186.0, 500.0, 6.0, 10.0, "CMMI10", 10.0),
            make_span("2", 192.0, 504.0, 4.0, 7.0, "CMR7", 7.0),
            make_span("≤", 200.0, 500.0, 8.0, 10.0, "CMSY10", 10.0),
            make_span("β", 212.0, 500.0, 6.0, 10.0, "CMMI10", 10.0),
            make_span(
                "holds for all sufficiently large datasets in practice.",
                222.0,
                500.0,
                210.0,
                10.0,
                "Times-Roman",
                10.0,
            ),
        ];
        let eqs = extract_equations_from_spans(2, &spans);
        assert_eq!(eqs.len(), 1, "expected 1 inline equation, got {eqs:?}");
        let eq = &eqs[0];
        assert_eq!(eq.page, 2);
        assert!(!eq.display);
        assert!(eq.latex.starts_with('$') && eq.latex.ends_with('$') && !eq.latex.starts_with("$$"));
        assert!(eq.latex.contains(r"\alpha"), "latex: {}", eq.latex);
        assert!(eq.latex.contains("^{2}"), "expected superscript in {}", eq.latex);
        assert!(eq.latex.contains(r"\leq"), "latex: {}", eq.latex);
        assert!(eq.latex.contains(r"\beta"), "latex: {}", eq.latex);
    }

    #[test]
    fn test_real_neurips_2201_09044_extracts_equations() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/fixtures/issue428/2201.09044.pdf"
        );
        if !std::path::Path::new(path).exists() {
            eprintln!("Skipping: missing fixture {path}");
            return;
        }
        let bytes = std::fs::read(path).expect("fixture 2201.09044.pdf must exist");
        let eqs = extract_equations_bytes(&bytes, Some(&[1, 2, 3, 4])).expect("extract failed");
        assert!(
            !eqs.is_empty(),
            "expected equations extracted from 2201.09044.pdf pages 1..=4"
        );
        for eq in &eqs {
            assert!((1..=4).contains(&eq.page));
            assert!(eq.latex.starts_with('$') && eq.latex.ends_with('$'));
            assert!(eq.bbox.width() > 0.0 && eq.bbox.height() > 0.0);
        }
        eprintln!(
            "2201.09044.pdf extracted {} equations; samples: {:?}",
            eqs.len(),
            eqs.iter().take(5).map(|e| &e.latex).collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_real_neurips_2109_15103_extracts_equations() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/fixtures/issue428/2109.15103.pdf"
        );
        if !std::path::Path::new(path).exists() {
            eprintln!("Skipping: missing fixture {path}");
            return;
        }
        let bytes = std::fs::read(path).expect("fixture 2109.15103.pdf must exist");
        let eqs = extract_equations_bytes(&bytes, Some(&[1, 2, 3, 4])).expect("extract failed");
        assert!(
            !eqs.is_empty(),
            "expected equations extracted from 2109.15103.pdf pages 1..=4"
        );
        for eq in &eqs {
            assert!((1..=4).contains(&eq.page));
            assert!(eq.latex.starts_with('$') && eq.latex.ends_with('$'));
            assert!(eq.bbox.width() > 0.0 && eq.bbox.height() > 0.0);
        }
        eprintln!(
            "2109.15103.pdf extracted {} equations; samples: {:?}",
            eqs.len(),
            eqs.iter().take(5).map(|e| &e.latex).collect::<Vec<_>>()
        );
    }

    #[test]
    fn test_real_attention_1706_03762_extracts_equations() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/fixtures/math/1706.03762.pdf"
        );
        let bytes = std::fs::read(path).expect("fixture 1706.03762.pdf must exist");
        let eqs = extract_equations_bytes(&bytes, Some(&[3, 4, 5, 6])).expect("extract failed");
        assert!(
            !eqs.is_empty(),
            "expected equations extracted from 1706.03762.pdf pages 3..=6"
        );
        for eq in &eqs {
            assert!((3..=6).contains(&eq.page));
            assert!(eq.latex.starts_with('$') && eq.latex.ends_with('$'));
            assert!(eq.bbox.width() > 0.0 && eq.bbox.height() > 0.0);
        }
        eprintln!(
            "1706.03762.pdf extracted {} equations; samples: {:?}",
            eqs.len(),
            eqs.iter()
                .filter(|e| e.display)
                .take(8)
                .map(|e| (e.page, &e.equation_number, &e.latex))
                .collect::<Vec<_>>()
        );
    }
}
