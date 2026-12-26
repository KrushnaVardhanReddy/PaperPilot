//! Figure / chart / diagram caption pairing for PDF documents (Spec 212).
//!
//! Uses `pdf_oxide::api::Pdf::extract_spans` to detect `Figure N:` / `Fig. N:`
//! captions (including multi-line continuations) without false positives from
//! inline prose mentions, and pairs each caption with a nearby embedded image /
//! Form XObject bounding box extracted via `lopdf` when available.
//! Pure Rust, zero new dependencies.

use std::collections::HashMap;
use std::path::Path;

use lopdf::content::Content;
use lopdf::{Document, Object, ObjectId};
use paperpilot_core::error::PdfError;
use pdf_oxide::layout::TextSpan;
use serde::{Deserialize, Serialize};

/// Axis-aligned bounding box in PDF points (`y` increases upward).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FigureBBox {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl FigureBBox {
    /// Returns `true` if all coordinates are finite and the box has positive width and height.
    pub fn is_valid(&self) -> bool {
        self.x0.is_finite()
            && self.y0.is_finite()
            && self.x1.is_finite()
            && self.y1.is_finite()
            && self.x1 > self.x0
            && self.y1 > self.y0
    }

    pub fn width(&self) -> f32 {
        (self.x1 - self.x0).max(0.0)
    }

    pub fn height(&self) -> f32 {
        (self.y1 - self.y0).max(0.0)
    }

    pub fn union(&self, other: &Self) -> Self {
        Self {
            x0: self.x0.min(other.x0),
            y0: self.y0.min(other.y0),
            x1: self.x1.max(other.x1),
            y1: self.y1.max(other.y1),
        }
    }

    fn horizontal_overlap(&self, other: &Self) -> f32 {
        (self.x1.min(other.x1) - self.x0.max(other.x0)).max(0.0)
    }
}

/// A detected figure caption paired with an optional nearby figure/image region.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FigureCaptionPair {
    /// 1-indexed page number.
    pub page: u32,
    /// Normalized label, e.g. `"Figure 1"` or `"Fig. 2"`.
    pub label: String,
    /// Full caption text (multi-line captions joined with single spaces).
    pub caption: String,
    /// Tight bounding box around the caption text spans.
    pub caption_bbox: FigureBBox,
    /// Nearby embedded image / Form XObject bounding box, if detected.
    pub figure_bbox: Option<FigureBBox>,
    /// Union of `caption_bbox` and `figure_bbox` (or `caption_bbox` if no figure bbox).
    pub combined_bbox: FigureBBox,
}

#[derive(Debug, Clone)]
struct TextLine {
    text: String,
    bbox: FigureBBox,
    font_size: f32,
}

/// Extract figure/caption pairs from a PDF file on disk.
pub fn extract_figure_captions_path(path: impl AsRef<Path>) -> Result<Vec<FigureCaptionPair>, PdfError> {
    let bytes = std::fs::read(path.as_ref())
        .map_err(|e| PdfError::Other(format!("failed to read {}: {e}", path.as_ref().display())))?;
    extract_figure_captions_bytes(&bytes)
}

/// Extract figure/caption pairs from in-memory PDF bytes.
pub fn extract_figure_captions_bytes(bytes: &[u8]) -> Result<Vec<FigureCaptionPair>, PdfError> {
    extract_figure_captions_bytes_for_pages(bytes, None)
}

/// Extract figure/caption pairs from in-memory PDF bytes, optionally filtered to 1-based `pages`.
pub fn extract_figure_captions_bytes_for_pages(
    bytes: &[u8],
    pages: Option<&[u32]>,
) -> Result<Vec<FigureCaptionPair>, PdfError> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }

    let mut pdf = pdf_oxide::api::Pdf::from_bytes(bytes.to_vec())
        .map_err(|e| PdfError::Other(format!("pdf_oxide failed to open PDF: {e}")))?;

    let page_count = pdf
        .page_count()
        .map_err(|e| PdfError::Other(format!("pdf_oxide page_count failed: {e}")))?;

    let image_bboxes_by_page = extract_image_bboxes_by_page(bytes);
    let mut results = Vec::new();

    for page_idx in 0..page_count {
        let page_num = (page_idx + 1) as u32;
        if let Some(filter) = pages {
            if !filter.contains(&page_num) {
                continue;
            }
        }
        let spans = match pdf.extract_spans(page_idx) {
            Ok(s) => s,
            Err(_) => continue,
        };
        if spans.is_empty() {
            continue;
        }
        let image_bboxes = image_bboxes_by_page
            .get(&page_num)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        results.extend(extract_figure_captions_from_spans(page_num, &spans, image_bboxes));
    }

    Ok(results)
}

/// Extract figure/caption pairs from a single page's `TextSpan`s and optional image bboxes.
pub fn extract_figure_captions_from_spans(
    page: u32,
    spans: &[TextSpan],
    image_bboxes: &[FigureBBox],
) -> Vec<FigureCaptionPair> {
    let lines = group_spans_into_lines(spans);
    if lines.is_empty() {
        return Vec::new();
    }

    let valid_images: Vec<FigureBBox> = image_bboxes
        .iter()
        .copied()
        .filter(FigureBBox::is_valid)
        .collect();

    let mut pairs = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        if let Some((label, first_body)) = parse_caption_start(&lines[i].text) {
            let mut caption_bbox = lines[i].bbox;
            let mut caption_parts = Vec::new();
            if !first_body.is_empty() {
                caption_parts.push(first_body.to_string());
            }
            let base_font = lines[i].font_size;
            let base_x0 = lines[i].bbox.x0;
            let mut prev_bbox = lines[i].bbox;
            let mut line_count = 1usize;

            let mut j = i + 1;
            while j < lines.len() && line_count < 12 {
                let next = &lines[j];
                if parse_caption_start(&next.text).is_some()
                    || is_table_caption_start(&next.text)
                    || next.text.trim().is_empty()
                {
                    break;
                }
                let page_width = lines
                    .iter()
                    .map(|l| l.bbox.x1)
                    .fold(0.0_f32, f32::max)
                    .max(612.0);
                let aligned = (next.bbox.x0 - base_x0).abs() <= page_width * 0.20
                    || next.bbox.horizontal_overlap(&caption_bbox) > base_font * 1.0;
                let vertical_gap = prev_bbox.y0 - next.bbox.y1;
                let max_gap = (base_font * 1.8).max(18.0);
                if vertical_gap < -base_font * 0.5 && !aligned {
                    j += 1;
                    continue;
                }
                if vertical_gap < -base_font * 0.5 || vertical_gap > max_gap {
                    break;
                }
                // Stop if font size jumps significantly larger (likely a heading or body reset).
                if base_font > 0.0 && next.font_size > base_font * 1.25 {
                    break;
                }
                // Require reasonable horizontal alignment with the caption block.
                if !aligned {
                    break;
                }

                let joined_len: usize = caption_parts.iter().map(|s| s.len() + 1).sum();
                if joined_len + next.text.len() > 1200 {
                    break;
                }

                caption_parts.push(next.text.trim().to_string());
                caption_bbox = caption_bbox.union(&next.bbox);
                prev_bbox = next.bbox;
                line_count += 1;
                j += 1;
            }

            if caption_bbox.is_valid() {
                let page_width = lines
                    .iter()
                    .map(|l| l.bbox.x1)
                    .fold(0.0_f32, f32::max)
                    .max(612.0);
                let page_height = lines
                    .iter()
                    .map(|l| l.bbox.y1)
                    .fold(0.0_f32, f32::max)
                    .max(792.0);
                let caption = caption_parts.join(" ").trim().to_string();
                let figure_bbox = find_nearby_figure_bbox(
                    &caption_bbox,
                    &valid_images,
                    page_width,
                    page_height,
                )
                .or_else(|| Some(fallback_figure_bbox(&caption_bbox, page_width, page_height)));
                let combined_bbox = figure_bbox.map_or(caption_bbox, |fb| caption_bbox.union(&fb));
                pairs.push(FigureCaptionPair {
                    page,
                    label,
                    caption,
                    caption_bbox,
                    figure_bbox,
                    combined_bbox,
                });
            }

            i = j;
        } else {
            i += 1;
        }
    }

    pairs
}

fn group_spans_into_lines(spans: &[TextSpan]) -> Vec<TextLine> {
    let mut valid_spans: Vec<&TextSpan> = spans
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

    if valid_spans.is_empty() {
        return Vec::new();
    }

    // Sort top-to-bottom (higher y first in PDF coordinates), then left-to-right.
    valid_spans.sort_by(|a, b| {
        b.bbox
            .y
            .total_cmp(&a.bbox.y)
            .then_with(|| a.bbox.x.total_cmp(&b.bbox.x))
    });

    let mut groups: Vec<Vec<&TextSpan>> = Vec::new();
    for span in valid_spans {
        let span_cy = span.bbox.y + span.bbox.height * 0.5;
        let placed = groups.last_mut().and_then(|group| {
            let ref_span = group[0];
            let prev_span = group[group.len() - 1];
            let ref_cy = ref_span.bbox.y + ref_span.bbox.height * 0.5;
            let tol = ref_span.bbox.height.max(span.bbox.height).max(6.0) * 0.45;
            let h_gap = span.bbox.x - (prev_span.bbox.x + prev_span.bbox.width);
            let gutter_tol = (ref_span.bbox.height.max(span.bbox.height).max(6.0) * 3.0).max(20.0);
            if (span_cy - ref_cy).abs() <= tol && h_gap <= gutter_tol {
                group.push(span);
                Some(())
            } else {
                None
            }
        });
        if placed.is_none() {
            groups.push(vec![span]);
        }
    }

    groups
        .into_iter()
        .filter_map(|mut group| {
            group.sort_by(|a, b| a.bbox.x.total_cmp(&b.bbox.x));
            let mut text = String::new();
            let mut x0 = f32::INFINITY;
            let mut y0 = f32::INFINITY;
            let mut x1 = f32::NEG_INFINITY;
            let mut y1 = f32::NEG_INFINITY;
            let mut font_sum = 0.0f32;
            let mut prev_x1: Option<f32> = None;

            for span in &group {
                let s_x0 = span.bbox.x;
                let s_y0 = span.bbox.y;
                let s_x1 = span.bbox.x + span.bbox.width;
                let s_y1 = span.bbox.y + span.bbox.height;
                let fs = if span.font_size.is_finite() && span.font_size > 0.0 {
                    span.font_size
                } else {
                    span.bbox.height
                };

                if let Some(px1) = prev_x1 {
                    let gap = s_x0 - px1;
                    if gap > fs * 0.12 && !text.ends_with(' ') && !span.text.starts_with(' ') {
                        text.push(' ');
                    }
                }
                text.push_str(&span.text);
                x0 = x0.min(s_x0);
                y0 = y0.min(s_y0);
                x1 = x1.max(s_x1);
                y1 = y1.max(s_y1);
                font_sum += fs;
                prev_x1 = Some(s_x1);
            }

            let trimmed = text.trim().to_string();
            let bbox = FigureBBox { x0, y0, x1, y1 };
            if trimmed.is_empty() || !bbox.is_valid() {
                return None;
            }
            Some(TextLine {
                text: trimmed,
                bbox,
                font_size: font_sum / group.len() as f32,
            })
        })
        .collect()
}

/// Parses a line that starts with a figure caption label such as:
/// - `"Figure 1: The Transformer - model architecture."`
/// - `"Fig. 2. Scaled Dot-Product Attention"`
/// Returns `Some((normalized_label, rest_of_line))` or `None`.
fn parse_caption_start(line: &str) -> Option<(String, &str)> {
    let trimmed = line.trim_start();
    let (prefix_label, after_prefix) = if let Some(rest) = strip_prefix_ascii_case(trimmed, "Figure") {
        ("Figure", rest)
    } else if let Some(rest) = strip_prefix_ascii_case(trimmed, "Fig.") {
        ("Fig.", rest)
    } else if let Some(rest) = strip_prefix_ascii_case(trimmed, "Fig") {
        // Require whitespace immediately after "Fig" to avoid matching words like "Fighting".
        if rest.starts_with(char::is_whitespace) {
            ("Fig.", rest)
        } else {
            return None;
        }
    } else {
        return None;
    };

    let after_ws = after_prefix.trim_start();
    if after_ws.is_empty() {
        return None;
    }

    // Consume figure number: digits, optional `.digits`, optional single letter suffix (e.g. `1a`).
    let bytes = after_ws.as_bytes();
    let mut idx = 0;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if idx == 0 {
        return None;
    }
    if idx + 1 < bytes.len() && bytes[idx] == b'.' && bytes[idx + 1].is_ascii_digit() {
        idx += 1;
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            idx += 1;
        }
    }
    if idx < bytes.len() && bytes[idx].is_ascii_alphabetic() {
        // Allow suffix like `1a` only if followed by delimiter/whitespace.
        let next_is_boundary = idx + 1 == bytes.len()
            || matches!(bytes[idx + 1], b':' | b'.' | b'-' | b' ' | b'\t');
        if next_is_boundary {
            idx += 1;
        }
    }

    let number = &after_ws[..idx];
    let after_num = &after_ws[idx..];
    let after_num_ws = after_num.trim_start();

    // Require an explicit caption delimiter (`:`, `.`, `-`, `–`, `—`) right after the label
    // so wrapped prose lines like "Figure 1 shows that..." are not misclassified as captions.
    let body = if let Some(rest) = after_num_ws.strip_prefix(':') {
        rest.trim_start()
    } else if let Some(rest) = after_num_ws.strip_prefix('.') {
        rest.trim_start()
    } else if let Some(rest) = after_num_ws
        .strip_prefix('-')
        .or_else(|| after_num_ws.strip_prefix('–'))
        .or_else(|| after_num_ws.strip_prefix('—'))
    {
        rest.trim_start()
    } else {
        return None;
    };

    Some((format!("{prefix_label} {number}"), body))
}

fn is_table_caption_start(line: &str) -> bool {
    let trimmed = line.trim_start();
    if let Some(rest) = strip_prefix_ascii_case(trimmed, "Table") {
        let after_ws = rest.trim_start();
        after_ws.as_bytes().first().is_some_and(u8::is_ascii_digit)
    } else {
        false
    }
}

fn strip_prefix_ascii_case<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.get(..prefix.len())
        .filter(|head| head.eq_ignore_ascii_case(prefix))
        .map(|_| &s[prefix.len()..])
}

/// Finds the closest valid image/XObject bbox positioned above `caption_bbox`.
fn fallback_figure_bbox(caption: &FigureBBox, page_width: f32, page_height: f32) -> FigureBBox {
    let x0 = caption.x0.min(page_width * 0.1).max(0.0);
    let x1 = caption.x1.max(page_width * 0.9).min(page_width);
    let region_h = (page_height * 0.25).max(80.0);
    let (y0, y1) = if caption.y1 + region_h <= page_height {
        (caption.y1, caption.y1 + region_h)
    } else if caption.y0 >= region_h {
        (caption.y0 - region_h, caption.y0)
    } else {
        (0.0, page_height)
    };
    FigureBBox { x0, y0, x1, y1 }
}

fn find_nearby_figure_bbox(
    caption_bbox: &FigureBBox,
    images: &[FigureBBox],
    page_width: f32,
    page_height: f32,
) -> Option<FigureBBox> {
    let mut best: Option<(f32, FigureBBox)> = None;
    for &img in images {
        // In PDF bottom-up coordinates, an image above the caption has img.y0 near or above caption.y1.
        let vertical_gap = img.y0 - caption_bbox.y1;
        if vertical_gap < -12.0 || vertical_gap > page_height * 0.55 {
            continue;
        }
        let overlap = img.horizontal_overlap(caption_bbox);
        let center_dist =
            ((img.x0 + img.x1) * 0.5 - (caption_bbox.x0 + caption_bbox.x1) * 0.5).abs();
        if overlap <= 0.0 && center_dist > page_width * 0.35 {
            continue;
        }
        let score = vertical_gap.max(0.0) + center_dist * 0.1;
        if best.is_none_or(|(best_score, _)| score < best_score) {
            best = Some((score, img));
        }
    }
    best.map(|(_, img)| img)
}

/// Extracts image and Form XObject bounding boxes per 1-indexed page using `lopdf`.
fn extract_image_bboxes_by_page(bytes: &[u8]) -> HashMap<u32, Vec<FigureBBox>> {
    let doc = match Document::load_mem(bytes) {
        Ok(d) => d,
        Err(_) => return HashMap::new(),
    };

    let mut result = HashMap::new();
    for (page_num, page_id) in doc.get_pages() {
        let content_bytes = doc.get_page_content(page_id);
        if content_bytes.is_empty() {
            continue;
        }
        let content = match Content::decode(&content_bytes) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let xobjects = collect_page_xobjects(&doc, page_id);
        if xobjects.is_empty() {
            continue;
        }

        let mut ctm = [1.0f32, 0.0, 0.0, 1.0, 0.0, 0.0];
        let mut stack: Vec<[f32; 6]> = Vec::new();
        let mut bboxes = Vec::new();

        for op in &content.operations {
            match op.operator.as_str() {
                "q" => {
                    const MAX_GSTATE_DEPTH: usize = 256;
                    if stack.len() < MAX_GSTATE_DEPTH {
                        stack.push(ctm);
                    }
                }
                "Q" => {
                    if let Some(prev) = stack.pop() {
                        ctm = prev;
                    }
                }
                "cm" if op.operands.len() == 6 => {
                    if let Some(m) = parse_matrix(&op.operands) {
                        ctm = mul_matrix(m, ctm);
                    }
                }
                "Do" if !op.operands.is_empty() => {
                    if let Ok(name) = op.operands[0].as_name()
                        && let Some((bbox, form_matrix)) = xobjects.get(name)
                    {
                        let effective_ctm = mul_matrix(*form_matrix, ctm);
                        let transformed = transform_bbox(*bbox, effective_ctm);
                        if transformed.is_valid() {
                            bboxes.push(transformed);
                        }
                    }
                }
                _ => {}
            }
        }

        if !bboxes.is_empty() {
            result.insert(page_num, bboxes);
        }
    }

    result
}

fn collect_page_xobjects(doc: &Document, page_id: ObjectId) -> HashMap<Vec<u8>, (FigureBBox, [f32; 6])> {
    let mut map = HashMap::new();
    let (direct_res, res_ids) = match doc.get_page_resources(page_id) {
        Ok(res) => res,
        _ => return map,
    };
    let resources = direct_res.or_else(|| {
        res_ids
            .iter()
            .find_map(|id| doc.get_object(*id).ok().and_then(|o| o.as_dict().ok()))
    });
    let Some(resources) = resources else {
        return map;
    };
    let xobj_dict = match resources.get(b"XObject") {
        Ok(Object::Reference(id)) => doc.get_object(*id).ok().and_then(|o| o.as_dict().ok()),
        Ok(obj) => obj.as_dict().ok(),
        Err(_) => None,
    };
    let Some(xobj_dict) = xobj_dict else {
        return map;
    };

    for (name, obj) in xobj_dict.iter() {
        let stream = match obj {
            Object::Reference(id) => doc.get_object(*id).ok().and_then(|o| o.as_stream().ok()),
            Object::Stream(s) => Some(s),
            _ => None,
        };
        let Some(stream) = stream else { continue };
        let subtype = stream.dict.get(b"Subtype").ok().and_then(|o| o.as_name().ok());
        match subtype {
            Some(b"Image") => {
                // In PDF, images are painted into the unit square [0,0]..[1,1] transformed by CTM.
                map.insert(
                    name.clone(),
                    (
                        FigureBBox {
                            x0: 0.0,
                            y0: 0.0,
                            x1: 1.0,
                            y1: 1.0,
                        },
                        [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
                    ),
                );
            }
            Some(b"Form") => {
                if let Ok(arr) = stream.dict.get(b"BBox").and_then(|o| o.as_array())
                    && arr.len() == 4
                    && let (Some(x0), Some(y0), Some(x1), Some(y1)) = (
                        obj_to_f32(&arr[0]),
                        obj_to_f32(&arr[1]),
                        obj_to_f32(&arr[2]),
                        obj_to_f32(&arr[3]),
                    )
                {
                    let b = FigureBBox {
                        x0: x0.min(x1),
                        y0: y0.min(y1),
                        x1: x0.max(x1),
                        y1: y0.max(y1),
                    };
                    let form_matrix = if let Ok(m_arr) =
                        stream.dict.get(b"Matrix").and_then(|o| o.as_array())
                        && m_arr.len() == 6
                        && let (Some(a), Some(b_m), Some(c), Some(d), Some(e), Some(f)) = (
                            obj_to_f32(&m_arr[0]),
                            obj_to_f32(&m_arr[1]),
                            obj_to_f32(&m_arr[2]),
                            obj_to_f32(&m_arr[3]),
                            obj_to_f32(&m_arr[4]),
                            obj_to_f32(&m_arr[5]),
                        ) {
                        [a, b_m, c, d, e, f]
                    } else {
                        [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]
                    };
                    if b.is_valid() {
                        map.insert(name.clone(), (b, form_matrix));
                    }
                }
            }
            _ => {}
        }
    }

    map
}

fn obj_to_f32(obj: &Object) -> Option<f32> {
    match obj {
        Object::Integer(i) => Some(*i as f32),
        Object::Real(r) if r.is_finite() => Some(*r),
        _ => None,
    }
}

fn parse_matrix(operands: &[Object]) -> Option<[f32; 6]> {
    Some([
        obj_to_f32(&operands[0])?,
        obj_to_f32(&operands[1])?,
        obj_to_f32(&operands[2])?,
        obj_to_f32(&operands[3])?,
        obj_to_f32(&operands[4])?,
        obj_to_f32(&operands[5])?,
    ])
}

fn mul_matrix(m: [f32; 6], n: [f32; 6]) -> [f32; 6] {
    [
        m[0] * n[0] + m[1] * n[2],
        m[0] * n[1] + m[1] * n[3],
        m[2] * n[0] + m[3] * n[2],
        m[2] * n[1] + m[3] * n[3],
        m[4] * n[0] + m[5] * n[2] + n[4],
        m[4] * n[1] + m[5] * n[3] + n[5],
    ]
}

fn transform_bbox(b: FigureBBox, m: [f32; 6]) -> FigureBBox {
    let corners = [
        (b.x0, b.y0),
        (b.x1, b.y0),
        (b.x0, b.y1),
        (b.x1, b.y1),
    ];
    let mut x0 = f32::INFINITY;
    let mut y0 = f32::INFINITY;
    let mut x1 = f32::NEG_INFINITY;
    let mut y1 = f32::NEG_INFINITY;
    for (x, y) in corners {
        let tx = m[0] * x + m[2] * y + m[4];
        let ty = m[1] * x + m[3] * y + m[5];
        if !tx.is_finite() || !ty.is_finite() {
            return FigureBBox {
                x0: f32::NAN,
                y0: f32::NAN,
                x1: f32::NAN,
                y1: f32::NAN,
            };
        }
        x0 = x0.min(tx);
        y0 = y0.min(ty);
        x1 = x1.max(tx);
        y1 = y1.max(ty);
    }
    FigureBBox { x0, y0, x1, y1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_path(rel: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .join(rel)
    }

    #[test]
    fn test_parse_caption_start_ignores_prose_mentions() {
        assert_eq!(
            parse_caption_start("Figure 1: The Transformer - model architecture."),
            Some(("Figure 1".to_string(), "The Transformer - model architecture."))
        );
        assert_eq!(
            parse_caption_start("Fig. 2. Scaled Dot-Product Attention"),
            Some(("Fig. 2".to_string(), "Scaled Dot-Product Attention"))
        );
        assert_eq!(parse_caption_start("as shown in Figure 1, we observe"), None);
        assert_eq!(parse_caption_start("Figure 1 shows that attention works."), None);
        assert_eq!(parse_caption_start("Fighting overfitting in neural nets"), None);
    }

    #[test]
    fn test_empty_bytes_returns_empty_vec() {
        let pairs = extract_figure_captions_bytes(&[]).expect("empty bytes handled");
        assert!(pairs.is_empty());
    }

    #[test]
    fn test_extract_figure_captions_bytes_for_pages_filters_pages() {
        let path = fixture_path("tests/fixtures/math/1706.03762.pdf");
        let bytes = std::fs::read(&path).expect("read 1706.03762.pdf");
        let all_pairs = extract_figure_captions_bytes(&bytes).expect("extract all");
        assert!(all_pairs.len() >= 2);
        let page3_only =
            extract_figure_captions_bytes_for_pages(&bytes, Some(&[3])).expect("extract page 3");
        assert!(
            !page3_only.is_empty(),
            "1706.03762.pdf page 3 has Figure 1"
        );
        assert!(
            page3_only.iter().all(|p| p.page == 3),
            "all returned figures must be on page 3"
        );
        assert!(
            page3_only.len() < all_pairs.len(),
            "page-filtered result should be smaller than full document"
        );
    }

    #[test]
    fn test_fixture_1706_03762_attention_figures() {
        let path = fixture_path("tests/fixtures/math/1706.03762.pdf");
        let pairs = extract_figure_captions_path(&path).expect("extract 1706.03762.pdf");
        println!(
            "1706.03762.pdf extracted {} figure pairs:\n{}",
            pairs.len(),
            serde_json::to_string_pretty(&pairs).unwrap()
        );

        let fig1 = pairs
            .iter()
            .find(|p| p.page == 3 && p.label == "Figure 1")
            .expect("must detect Figure 1 on page 3");
        assert!(
            fig1.caption.contains("Transformer") && fig1.caption.contains("architecture"),
            "unexpected Figure 1 caption: {}",
            fig1.caption
        );
        assert!(fig1.caption_bbox.is_valid());
        assert!(fig1.combined_bbox.is_valid());

        let fig2 = pairs
            .iter()
            .find(|p| p.page == 4 && p.label == "Figure 2")
            .expect("must detect Figure 2 on page 4");
        assert!(
            fig2.caption.contains("Scaled Dot-Product Attention")
                || fig2.caption.contains("Multi-Head Attention"),
            "unexpected Figure 2 caption: {}",
            fig2.caption
        );
        assert!(fig2.caption_bbox.is_valid());
        assert!(fig2.combined_bbox.is_valid());
    }

    #[test]
    fn test_fixture_issue428_2201_09044_and_2109_15103() {
        for rel in [
            "tests/fixtures/issue428/2201.09044.pdf",
            "tests/fixtures/issue428/2109.15103.pdf",
        ] {
            let path = fixture_path(rel);
            if !path.exists() {
                eprintln!("Skipping: missing fixture {}", path.display());
                continue;
            }
            let pairs = extract_figure_captions_path(&path).expect("extract issue428 fixture");
            println!(
                "{rel} extracted {} figure pairs:\n{}",
                pairs.len(),
                serde_json::to_string_pretty(&pairs).unwrap()
            );
            for p in &pairs {
                assert!(p.caption_bbox.is_valid(), "invalid caption_bbox on page {}", p.page);
                assert!(p.combined_bbox.is_valid(), "invalid combined_bbox on page {}", p.page);
                assert!(
                    !p.caption.to_lowercase().starts_with("shows "),
                    "false positive prose match: {}",
                    p.caption
                );
            }
        }
    }

    #[test]
    fn test_wide_poster_figure_caption_matching() {
        // On a 1800x2400 poster, an image 600pt above and 300pt horizontally offset
        // is within page_height * 0.55 (1320pt) and page_width * 0.35 (630pt).
        let caption = FigureBBox {
            x0: 200.0,
            y0: 200.0,
            x1: 500.0,
            y1: 220.0,
        };
        let image = FigureBBox {
            x0: 550.0,
            y0: 820.0, // vertical_gap = 600.0
            x1: 750.0, // center = 650 vs caption center = 350 -> center_dist = 300.0
            y1: 1200.0,
        };
        let matched = find_nearby_figure_bbox(&caption, &[image], 1800.0, 2400.0);
        assert!(matched.is_some(), "Expected poster image within dynamic thresholds to match");
    }
}
