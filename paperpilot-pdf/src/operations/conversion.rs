use crate::document::LopdfDocument;
use lopdf::dictionary;
use paperpilot_core::error::{OperationResult, PdfError};
use paperpilot_core::traits::{PdfDocument, PdfOperation};
#[cfg(feature = "office")]
use rust_xlsxwriter::{Color, Format, FormatBorder, Workbook};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

pub const CSS_PRESET_GITHUB: &str = r#"
@page { margin: 20mm; size: A4; }
body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
    font-size: 14px;
    line-height: 1.6;
    color: #24292e;
    background-color: #ffffff;
}
h1, h2, h3, h4, h5, h6 {
    margin-top: 24px;
    margin-bottom: 16px;
    font-weight: 600;
    line-height: 1.25;
    color: #1f2328;
}
h1 { font-size: 2em; border-bottom: 1px solid #eaecef; padding-bottom: 0.3em; }
h2 { font-size: 1.5em; border-bottom: 1px solid #eaecef; padding-bottom: 0.3em; }
code {
    background-color: rgba(175, 184, 193, 0.2);
    border-radius: 4px;
    padding: 0.2em 0.4em;
    font-family: ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas, monospace;
    font-size: 85%;
}
pre {
    background-color: #f6f8fa;
    border-radius: 6px;
    padding: 16px;
    overflow: auto;
    line-height: 1.45;
}
table {
    border-collapse: collapse;
    width: 100%;
    margin: 16px 0;
}
table th, table td {
    padding: 8px 12px;
    border: 1px solid #d0d7de;
}
table th {
    background-color: #f6f8fa;
    font-weight: 600;
}
table tr:nth-child(2n) {
    background-color: #f6f8fa;
}
thead { display: table-header-group; }
tr { page-break-inside: avoid; }
"#;

pub const CSS_PRESET_ELEGANT: &str = r#"
@page { margin: 25mm; size: A4; }
body {
    font-family: "Georgia", "Merriweather", serif;
    font-size: 15px;
    line-height: 1.7;
    color: #2c3e50;
    background-color: #ffffff;
}
h1, h2, h3 {
    font-family: "Palatino Linotype", "Book Antiqua", Palatino, serif;
    color: #1a252f;
    letter-spacing: 0.02em;
}
h1 { font-size: 2.2em; text-align: center; margin-bottom: 1.5em; }
h2 { font-size: 1.6em; border-bottom: 2px solid #8e44ad; padding-bottom: 6px; margin-top: 1.8em; }
table {
    border-collapse: collapse;
    width: 100%;
    margin: 20px 0;
}
table th {
    border-bottom: 2px solid #2c3e50;
    padding: 10px 14px;
    font-size: 14px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
}
table td {
    border-bottom: 1px solid #ecf0f1;
    padding: 10px 14px;
}
"#;

pub const CSS_PRESET_MINIMAL: &str = r#"
@page { margin: 18mm; size: A4; }
body {
    font-family: "Helvetica Neue", Helvetica, Arial, sans-serif;
    font-size: 13px;
    line-height: 1.5;
    color: #111111;
}
h1, h2, h3 { font-weight: 700; color: #000000; }
h1 { font-size: 1.8em; }
h2 { font-size: 1.4em; }
table { width: 100%; border-collapse: collapse; margin: 16px 0; }
table th, table td { padding: 6px 10px; border-bottom: 1px solid #000; text-align: left; }
table th { font-weight: 700; border-top: 1px solid #000; }
"#;

pub const CSS_PRESET_BRANDED: &str = r#"
@page { margin: 20mm; size: A4; }
body {
    font-family: "Inter", -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    font-size: 13.5px;
    line-height: 1.6;
    color: #1e293b;
}
h1 { font-size: 2em; color: #4361ee; border-left: 4px solid #4361ee; padding-left: 12px; }
h2 { font-size: 1.4em; color: #3a0ca3; margin-top: 1.5em; }
table { width: 100%; border-collapse: separate; border-spacing: 0; border-radius: 8px; overflow: hidden; border: 1px solid #e2e8f0; margin: 16px 0; }
table th { background: #4361ee; color: #ffffff; padding: 10px 14px; font-weight: 600; text-align: left; }
table td { padding: 8px 14px; border-bottom: 1px solid #f1f5f9; }
table tr:nth-child(even) td { background-color: #f8fafc; }
"#;

pub const CSS_PRESET_COMPACT: &str = r#"
@page { margin: 12mm; size: A4; }
body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    font-size: 11px;
    line-height: 1.35;
    color: #1f2937;
}
h1 { font-size: 1.4em; margin-bottom: 8px; }
h2 { font-size: 1.2em; margin-top: 12px; margin-bottom: 6px; }
table { width: 100%; border-collapse: collapse; margin: 8px 0; font-size: 10.5px; }
table th, table td { padding: 4px 6px; border: 1px solid #d1d5db; }
table th { background: #f3f4f6; font-weight: 600; }
thead { display: table-header-group; }
tr { page-break-inside: avoid; }
"#;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HtmlToPdfOptions {
    pub preset: Option<String>, // "github", "elegant", "minimal", "branded", "compact"
    pub custom_css: Option<String>, // inline CSS string
    pub page_size: Option<String>, // "A4", "Letter", etc.
    pub margin_mm: Option<f32>, // default 20mm
    pub orientation: Option<String>, // "portrait", "landscape"
}

impl Default for HtmlToPdfOptions {
    fn default() -> Self {
        Self {
            preset: Some("github".to_string()),
            custom_css: None,
            page_size: Some("A4".to_string()),
            margin_mm: Some(20.0),
            orientation: None,
        }
    }
}

pub fn resolve_css(preset: Option<&str>, custom_css: Option<&str>) -> String {
    resolve_css_with_options(preset, custom_css, None, None)
}

pub fn resolve_css_with_options(
    preset: Option<&str>,
    custom_css: Option<&str>,
    page_size: Option<&str>,
    orientation: Option<&str>,
) -> String {
    let preset_css = match preset.unwrap_or("github") {
        "elegant" | "academic" => CSS_PRESET_ELEGANT,
        "minimal" | "minimalist" => CSS_PRESET_MINIMAL,
        "branded" | "corporate" => CSS_PRESET_BRANDED,
        "compact" => CSS_PRESET_COMPACT,
        _ => CSS_PRESET_GITHUB,
    };

    let mut css = preset_css.to_string();

    if let Some(custom) = custom_css
        && !custom.trim().is_empty()
    {
        css.push_str("\n/* Custom CSS */\n");
        css.push_str(custom);
    }

    if let Some(orient) = orientation {
        let norm_orient = orient.trim().to_lowercase();
        if norm_orient == "landscape" || norm_orient == "portrait" {
            let psize = page_size.unwrap_or("A4");
            css.push_str(&format!("\n@page {{ size: {} {}; }}\n", psize, norm_orient));
        }
    }

    css
}

pub fn inject_css_into_html(html: &str, css: &str) -> String {
    let style_tag = format!("<style id=\"paperpilot-injected-css\">\n{}\n</style>", css);
    if let Some(pos) = html.find("<head>") {
        // Inject right after opening <head> so user styles declared inside <head> take cascade precedence
        let after_head = pos + 6;
        let mut out = html[..after_head].to_string();
        out.push_str(&style_tag);
        out.push_str(&html[after_head..]);
        out
    } else if let Some(pos) = html.find("</head>") {
        let mut out = html[..pos].to_string();
        out.push_str(&style_tag);
        out.push_str(&html[pos..]);
        out
    } else {
        format!(
            "<!DOCTYPE html><html><head>{}</head><body>{}</body></html>",
            style_tag, html
        )
    }
}

pub struct HtmlToPdfOperation {
    pub input_html: String,
    pub output_path: PathBuf,
    pub options: HtmlToPdfOptions,
}

impl HtmlToPdfOperation {
    pub fn new(input_html: String, output_path: PathBuf, options: HtmlToPdfOptions) -> Self {
        Self {
            input_html,
            output_path,
            options,
        }
    }

    pub fn render(&self) -> OperationResult<()> {
        let css = resolve_css_with_options(
            self.options.preset.as_deref(),
            self.options.custom_css.as_deref(),
            self.options.page_size.as_deref(),
            self.options.orientation.as_deref(),
        );
        let styled_html = inject_css_into_html(&self.input_html, &css);

        let img_re = regex::Regex::new(r#"(?i)(<img\b[^>]*?\bsrc\s*=\s*['"])(.*?)(['"])"#).unwrap();

        let bundle_cell =
            std::sync::Arc::new(std::sync::Mutex::new(fulgur::asset::AssetBundle::new()));
        let counter_cell = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));

        let new_styled_html = img_re
            .replace_all(&styled_html, |caps: &regex::Captures| {
                let prefix = &caps[1];
                let src = &caps[2];
                let suffix = &caps[3];

                let mut replaced_src = src.to_string();

                if src.starts_with("data:image/") {
                    if let Some(pos) = src.find(";base64,") {
                        let b64 = &src[pos + 8..];
                        use base64::{Engine as _, engine::general_purpose};
                        if let Ok(bytes) = general_purpose::STANDARD.decode(b64) {
                            let counter =
                                counter_cell.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                            let asset_name = format!("inline_img_{}", counter);
                            if let Ok(mut b) = bundle_cell.lock() {
                                b.add_image(asset_name.clone(), bytes);
                            }
                            replaced_src = asset_name;
                        } else {
                            eprintln!("Warning: Failed to decode base64 image payload");
                        }
                    }
                } else if !src.starts_with("http://") && !src.starts_with("https://") {
                    let resolved_path = if let Some(parent) = self.output_path.parent() {
                        parent.join(src)
                    } else {
                        std::path::PathBuf::from(src)
                    };

                    if resolved_path.exists() {
                        match std::fs::read(&resolved_path) {
                            Ok(bytes) => {
                                let counter =
                                    counter_cell.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                let asset_name = format!("local_img_{}", counter);
                                if let Ok(mut b) = bundle_cell.lock() {
                                    b.add_image(asset_name.clone(), bytes);
                                }
                                replaced_src = asset_name;
                            }
                            Err(e) => {
                                eprintln!(
                                    "Warning: Failed to read local image {}: {}",
                                    resolved_path.display(),
                                    e
                                );
                            }
                        }
                    } else {
                        eprintln!(
                            "Warning: Local image not found at {}",
                            resolved_path.display()
                        );
                    }
                }

                format!("{}{}{}", prefix, replaced_src, suffix)
            })
            .into_owned();

        let bundle = match std::sync::Arc::try_unwrap(bundle_cell) {
            Ok(mutex) => match mutex.into_inner() {
                Ok(b) => b,
                Err(_) => return Err(PdfError::Other("Mutex poisoned".to_string())),
            },
            Err(_) => {
                return Err(PdfError::Other(
                    "Arc still has multiple references".to_string(),
                ));
            }
        };

        let engine = fulgur::Engine::builder().assets(bundle).build();
        let pdf_data = engine
            .render(&new_styled_html)
            .map_err(|e| PdfError::Other(format!("Failed to render pdf: {:?}", e)))?;

        if pdf_data.is_empty() || !pdf_data.starts_with(b"%PDF-") {
            return Err(PdfError::Other(
                "Fulgur rendered invalid or empty PDF bytes".to_string(),
            ));
        }

        std::fs::write(&self.output_path, pdf_data)
            .map_err(|e| PdfError::Other(format!("Failed to write pdf file: {}", e)))?;

        Ok(())
    }
}

pub struct MarkdownToPdfOperation {
    pub input_md: String,
    pub output_path: PathBuf,
    pub options: HtmlToPdfOptions,
}

impl MarkdownToPdfOperation {
    pub fn new(input_md: String, output_path: PathBuf, options: HtmlToPdfOptions) -> Self {
        Self {
            input_md,
            output_path,
            options,
        }
    }

    pub fn render(&self) -> OperationResult<()> {
        use pulldown_cmark::{Options, Parser, html};
        let mut parser_options = Options::empty();
        parser_options.insert(Options::ENABLE_TABLES);
        parser_options.insert(Options::ENABLE_STRIKETHROUGH);
        parser_options.insert(Options::ENABLE_TASKLISTS);
        parser_options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

        let parser = Parser::new_ext(&self.input_md, parser_options);
        let mut html_output = String::new();
        html::push_html(&mut html_output, parser);

        let full_html = format!(
            "<!DOCTYPE html><html><head><meta charset=\"utf-8\"></head><body>{}</body></html>",
            html_output
        );

        let html_op =
            HtmlToPdfOperation::new(full_html, self.output_path.clone(), self.options.clone());
        html_op.render()
    }
}

pub struct ExcelToStyledHtmlOperation {
    pub input_path: PathBuf,
    pub output_path: PathBuf,
    pub options: HtmlToPdfOptions,
}

impl ExcelToStyledHtmlOperation {
    pub fn new(input_path: PathBuf, output_path: PathBuf, options: HtmlToPdfOptions) -> Self {
        Self {
            input_path,
            output_path,
            options,
        }
    }

    pub fn render(&self) -> OperationResult<()> {
        let mut html =
            String::from("<!DOCTYPE html><html><head><meta charset=\"utf-8\"></head><body>");

        let mut max_cols = 0;

        if self.input_path.extension().and_then(|s| s.to_str()) == Some("csv") {
            let mut rdr = csv::Reader::from_path(&self.input_path)
                .map_err(|e| PdfError::Other(format!("Failed to parse CSV: {}", e)))?;

            html.push_str("<table>");
            if let Ok(headers) = rdr.headers() {
                max_cols = max_cols.max(headers.len());
                html.push_str("<tr>");
                for h in headers {
                    html.push_str(&format!("<th>{}</th>", html_escape::encode_text(h)));
                }
                html.push_str("</tr>");
            }

            for record in rdr.records().flatten() {
                max_cols = max_cols.max(record.len());
                html.push_str("<tr>");
                for field in record.iter() {
                    html.push_str(&format!("<td>{}</td>", html_escape::encode_text(field)));
                }
                html.push_str("</tr>");
            }
            html.push_str("</table>");
        } else {
            #[cfg(feature = "office")]
            {
                use calamine::{Data, Reader, open_workbook_auto};
                let mut workbook = open_workbook_auto(&self.input_path)
                    .map_err(|e| PdfError::Other(format!("Failed to open workbook: {}", e)))?;

                let sheets = workbook.sheet_names().to_owned();
                for sheet_name in sheets {
                    html.push_str(&format!(
                        "<h2>{}</h2>",
                        html_escape::encode_text(&sheet_name)
                    ));
                    if let Ok(range) = workbook.worksheet_range(&sheet_name) {
                        html.push_str("<table>");
                        let mut is_first_row = true;
                        for row in range.rows() {
                            max_cols = max_cols.max(row.len());
                            html.push_str("<tr>");
                            for cell in row {
                                let cell_tag = if is_first_row { "th" } else { "td" };
                                let cell_val = match cell {
                                    Data::String(s) => s.to_string(),
                                    Data::Float(f) => f.to_string(),
                                    Data::Int(i) => i.to_string(),
                                    Data::Bool(b) => b.to_string(),
                                    Data::Error(e) => format!("Error: {:?}", e),
                                    Data::Empty => String::new(),
                                    Data::DateTime(d) => d.as_f64().to_string(),
                                    Data::DateTimeIso(d) => d.to_string(),
                                    Data::DurationIso(d) => d.to_string(),
                                };
                                html.push_str(&format!(
                                    "<{}>{}</{}>",
                                    cell_tag,
                                    html_escape::encode_text(&cell_val),
                                    cell_tag
                                ));
                            }
                            html.push_str("</tr>");
                            is_first_row = false;
                        }
                        html.push_str("</table>");
                    }
                }
            }
            #[cfg(not(feature = "office"))]
            {
                return Err(PdfError::UnsupportedOperation(
                    "Office Excel parsing is not enabled in this build".to_string(),
                ));
            }
        }
        html.push_str("</body></html>");

        let mut options = self.options.clone();
        let is_auto_or_none = match &options.orientation {
            None => true,
            Some(o) => {
                let trimmed = o.trim().to_lowercase();
                trimmed.is_empty() || trimmed == "auto"
            }
        };

        if max_cols > 5 && is_auto_or_none {
            options.orientation = Some("landscape".to_string());
        }

        let html_op = HtmlToPdfOperation::new(html, self.output_path.clone(), options);
        html_op.render()
    }
}

use std::collections::HashMap;

#[derive(Clone, Copy)]
struct Ctm([f32; 6]);
impl Ctm {
    fn transform(&self, m: [f32; 6]) -> Self {
        Self([
            self.0[0] * m[0] + self.0[1] * m[2],
            self.0[0] * m[1] + self.0[1] * m[3],
            self.0[2] * m[0] + self.0[3] * m[2],
            self.0[2] * m[1] + self.0[3] * m[3],
            self.0[4] * m[0] + self.0[5] * m[2] + m[4],
            self.0[4] * m[1] + self.0[5] * m[3] + m[5],
        ])
    }
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (
            x * self.0[0] + y * self.0[2] + self.0[4],
            x * self.0[1] + y * self.0[3] + self.0[5],
        )
    }
}

fn extract_page_media(
    lopdf_doc: &lopdf::Document,
    page_id: (u32, u16),
    original_bytes: &[u8],
    page_index: usize,
) -> OperationResult<Vec<(String, String, f32, f32)>> {
    let mut extracted = Vec::new();

    let page_dict = match lopdf_doc.get_object(page_id).and_then(|obj| obj.as_dict()) {
        Ok(dict) => dict,
        Err(_) => return Ok(extracted),
    };

    let resources_dict = match page_dict.get(b"Resources").and_then(|res| match res {
        lopdf::Object::Reference(res_id) => {
            lopdf_doc.get_object(*res_id).and_then(|obj| obj.as_dict())
        }
        lopdf::Object::Dictionary(dict) => Ok(dict),
        _ => Err(lopdf::Error::DictKey("Invalid resources".to_string())),
    }) {
        Ok(dict) => dict,
        Err(_) => return Ok(extracted),
    };

    let xobject_dict = match resources_dict.get(b"XObject").and_then(|xobj| match xobj {
        lopdf::Object::Reference(xobj_id) => {
            lopdf_doc.get_object(*xobj_id).and_then(|obj| obj.as_dict())
        }
        lopdf::Object::Dictionary(dict) => Ok(dict),
        _ => Err(lopdf::Error::DictKey("Invalid XObject".to_string())),
    }) {
        Ok(dict) => dict,
        Err(_) => return Ok(extracted),
    };

    let mut has_forms = false;
    let mut form_xobjects = Vec::new();

    for (name, obj) in xobject_dict.iter() {
        let stream_id = match obj.as_reference() {
            Ok(id) => id,
            Err(_) => continue,
        };

        let stream = match lopdf_doc
            .get_object(stream_id)
            .and_then(|obj| obj.as_stream())
        {
            Ok(stream) => stream,
            Err(_) => continue,
        };

        let subtype = match stream.dict.get(b"Subtype").and_then(|name| name.as_name()) {
            Ok(name) => name,
            Err(_) => continue,
        };

        let name_str = String::from_utf8_lossy(name).to_string();

        if subtype == b"Form" {
            has_forms = true;
            if let Ok(bbox_obj) = stream.dict.get(b"BBox").and_then(|o| o.as_array())
                && bbox_obj.len() == 4
            {
                let mut bbox = [0.0; 4];
                for i in 0..4 {
                    match bbox_obj[i] {
                        lopdf::Object::Real(f) => bbox[i] = f as f64,
                        lopdf::Object::Integer(i_val) => bbox[i] = i_val as f64,
                        _ => {}
                    }
                }
                form_xobjects.push((name_str, bbox));
            }
        }
    }

    if has_forms
        && original_bytes.len() <= crate::operations::extract_text::MAX_PDF_OXIDE_HEAP_BYTES
        && let Ok(hayro_pdf) = hayro_syntax::Pdf::new(original_bytes.to_vec())
    {
        let pages = hayro_pdf.pages();
        if let Some(page) = pages.get(page_index) {
            let cache = hayro::RenderCache::new();
            let render_settings = hayro::RenderSettings::default();
            let mut pixmap_settings = hayro::PixmapSettings::default();

            let dpi = 150.0;
            let scale = dpi / 72.0;
            pixmap_settings.x_scale = scale;
            pixmap_settings.y_scale = scale;

            let pixmap = hayro::render(
                page,
                &cache,
                &Default::default(),
                &render_settings,
                &pixmap_settings,
            );

            let width = pixmap.width();
            let height = pixmap.height();

            let data = bytemuck::cast_slice(pixmap.data());

            if let Some(mut skia_pixmap) = tiny_skia::Pixmap::new(width as u32, height as u32) {
                skia_pixmap.data_mut().copy_from_slice(data);

                let mut media_h = 0.0;
                if let Ok(media_box) = page_dict.get(b"MediaBox").and_then(|o| o.as_array())
                    && media_box.len() == 4
                {
                    let y0 = match media_box[1] {
                        lopdf::Object::Real(f) => f,
                        lopdf::Object::Integer(i) => i as f32,
                        _ => 0.0,
                    };
                    let y1 = match media_box[3] {
                        lopdf::Object::Real(f) => f,
                        lopdf::Object::Integer(i) => i as f32,
                        _ => 0.0,
                    };
                    media_h = (y1 - y0).abs();
                }

                let mut on_page_bboxes = HashMap::new();

                let content_bytes = lopdf_doc.get_page_content(page_id);
                if let Ok(content) = lopdf::content::Content::decode(&content_bytes) {
                    let mut ctm_stack = vec![Ctm([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])];

                    for op in content.operations {
                        match op.operator.as_str() {
                            "q" => {
                                let current = *ctm_stack.last().unwrap();
                                ctm_stack.push(current);
                            }
                            "Q" => {
                                if ctm_stack.len() > 1 {
                                    ctm_stack.pop();
                                }
                            }
                            "cm" => {
                                if op.operands.len() == 6 {
                                    let get_f32 = |obj: &lopdf::Object| -> f32 {
                                        match obj {
                                            lopdf::Object::Real(f) => *f,
                                            lopdf::Object::Integer(i) => *i as f32,
                                            _ => 0.0,
                                        }
                                    };
                                    let m = [
                                        get_f32(&op.operands[0]),
                                        get_f32(&op.operands[1]),
                                        get_f32(&op.operands[2]),
                                        get_f32(&op.operands[3]),
                                        get_f32(&op.operands[4]),
                                        get_f32(&op.operands[5]),
                                    ];
                                    let current = *ctm_stack.last().unwrap();
                                    let last = ctm_stack.last_mut().unwrap();
                                    *last = current.transform(m);
                                }
                            }
                            "Do" => {
                                if op.operands.len() == 1
                                    && let Ok(name) = op.operands[0].as_name()
                                {
                                    let name_str = String::from_utf8_lossy(name).to_string();
                                    let current = *ctm_stack.last().unwrap();
                                    on_page_bboxes.insert(name_str, current);
                                }
                            }
                            _ => {}
                        }
                    }
                }

                for (form_name, form_bbox) in form_xobjects {
                    if let Some(ctm) = on_page_bboxes.get(&form_name) {
                        let (x0, y0) = ctm.point(form_bbox[0] as f32, form_bbox[1] as f32);
                        let (x1, y1) = ctm.point(form_bbox[2] as f32, form_bbox[3] as f32);

                        let orig_y0 = y0.min(y1);
                        let orig_y1 = y0.max(y1);
                        let px_x0 = x0.min(x1);
                        let px_x1 = x0.max(x1);

                        let px_y0 = media_h - orig_y1;
                        let px_y1 = media_h - orig_y0;

                        let left = (px_x0 * scale).floor() as u32;
                        let top = (px_y0 * scale).floor() as u32;
                        let right = (px_x1 * scale).ceil() as u32;
                        let bottom = (px_y1 * scale).ceil() as u32;

                        let crop_rect = tiny_skia::IntRect::from_ltrb(
                            left.min(width as u32) as i32,
                            top.min(height as u32) as i32,
                            right.min(width as u32) as i32,
                            bottom.min(height as u32) as i32,
                        );

                        if let Some(rect) = crop_rect
                            && let Some(cropped) = skia_pixmap.clone_rect(rect)
                            && let Ok(png_bytes) = cropped.encode_png()
                        {
                            use base64::{Engine as _, engine::general_purpose};
                            let b64 = general_purpose::STANDARD.encode(&png_bytes);
                            extracted.push((
                                form_name,
                                format!("data:image/png;base64,{}", b64),
                                orig_y0,
                                orig_y1,
                            ));
                        }
                    }
                }
            }
        }
    }

    Ok(extracted)
}

pub const DEFAULT_PDF_HTML_CSS: &str = r#"
@page {
    margin: 20mm;
    size: A4;
}
@media print {
    body {
        background-color: transparent !important;
        padding: 0 !important;
    }
    .page {
        page-break-after: always;
        break-after: page;
        box-shadow: none !important;
        margin: 0 !important;
        padding: 0 !important;
        max-width: 100% !important;
    }
}
body {
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
    font-size: 14px;
    line-height: 1.6;
    color: #1e293b;
    background-color: #f8fafc;
    margin: 0;
    padding: 24px 16px;
    display: flex;
    flex-direction: column;
    align-items: center;
}
.page {
    background-color: #ffffff;
    max-width: 850px;
    width: 100%;
    margin: 0 auto 32px auto;
    padding: 40px 48px;
    box-sizing: border-box;
    box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.08), 0 2px 4px -2px rgba(0, 0, 0, 0.05);
    border-radius: 6px;
    position: relative;
    page-break-after: always;
    break-after: page;
}
.page:last-child {
    page-break-after: auto;
    break-after: auto;
    margin-bottom: 0;
}
h1, h2, h3, h4, h5, h6 {
    margin-top: 20px;
    margin-bottom: 12px;
    font-weight: 600;
    line-height: 1.3;
    color: #0f172a;
}
h1 { font-size: 2em; }
h2 { font-size: 1.5em; }
h3 { font-size: 1.25em; }
p {
    margin-top: 0;
    margin-bottom: 12px;
}
table {
    border-collapse: collapse;
    width: 100%;
    margin: 16px 0;
    font-size: 13.5px;
}
table th, table td {
    border: 1px solid #cbd5e1;
    padding: 10px 14px;
    text-align: left;
}
table th {
    background-color: #f8fafc;
    font-weight: 600;
    color: #334155;
}
tr:nth-child(even) td {
    background-color: #fcfdfd;
}
img {
    max-width: 100%;
    height: auto;
    display: block;
}
"#;

fn normalize_search_text(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

fn color_to_hex(c: &pdf_oxide::layout::Color) -> String {
    let r = (c.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (c.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (c.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("{:02X}{:02X}{:02X}", r, g, b)
}

/// Strips empty trailing `<td>` cells from rows in HTML tables.
fn cleanup_trailing_empty_table_cells(html: &str) -> String {
    let tr_regex = regex::Regex::new(r"(?is)(<tr\b[^>]*>)(.*?)(</tr>)").unwrap();
    let empty_td_regex = regex::Regex::new(r"(?is)(?:<td\b[^>]*>\s*</td>\s*)+$").unwrap();

    tr_regex
        .replace_all(html, |caps: &regex::Captures| {
            let open_tr = &caps[1];
            let row_content = &caps[2];
            let close_tr = &caps[3];

            let cleaned_content = empty_td_regex.replace(row_content, "");
            format!("{}{}{}", open_tr, cleaned_content, close_tr)
        })
        .into_owned()
}

/// Applies text colors extracted from PDF spans to matching HTML tags (e.g. `<h1>`, `<h2>`, `<p>`).
fn apply_span_colors_to_html(html: &str, spans: &[pdf_oxide::layout::TextSpan]) -> String {
    let tag_names = ["h1", "h2", "h3", "h4", "h5", "h6", "p", "span", "td", "th"];
    let strip_tags_regex = regex::Regex::new(r"<[^>]*>").unwrap();
    let style_attr_regex = regex::Regex::new(r#"style="([^"]*)""#).unwrap();

    let mut result = html.to_string();

    for tag in tag_names {
        let pattern = format!(r"(?is)<({}\b[^>]*)>(.*?)</{}>", tag, tag);
        if let Ok(re) = regex::Regex::new(&pattern) {
            result = re
                .replace_all(&result, |caps: &regex::Captures| {
                    let open_tag = &caps[1];
                    let inner_html = &caps[2];

                    let text_stripped = strip_tags_regex.replace_all(inner_html, "");
                    let norm_text = normalize_search_text(&text_stripped);

                    if norm_text.is_empty() {
                        return caps[0].to_string();
                    }

                    let mut matched_color = None;
                    for span in spans {
                        let span_norm = normalize_search_text(&span.text);
                        if span_norm.is_empty() {
                            continue;
                        }
                        if span_norm.contains(&norm_text) || norm_text.contains(&span_norm) {
                            let hex = color_to_hex(&span.color);
                            matched_color = Some(hex);
                            break;
                        }
                    }

                    if let Some(hex) = matched_color {
                        if open_tag.contains("style=") {
                            let new_open =
                                style_attr_regex.replace(open_tag, |scaps: &regex::Captures| {
                                    let existing = &scaps[1];
                                    format!("style=\"color: #{}; {}\"", hex, existing)
                                });
                            format!("<{}>{}</{}>", new_open, inner_html, tag)
                        } else {
                            format!(
                                "<{} style=\"color: #{};\">{}</{}>",
                                open_tag, hex, inner_html, tag
                            )
                        }
                    } else {
                        caps[0].to_string()
                    }
                })
                .into_owned();
        }
    }

    result
}

#[derive(Clone)]
pub struct PdfToHtmlOperation {
    pub extracted_html: Arc<Mutex<Option<String>>>,
    pub preset: Option<String>,
    pub custom_css: Option<String>,
    pub include_images: bool,
}

impl Default for PdfToHtmlOperation {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfToHtmlOperation {
    pub fn new() -> Self {
        Self {
            extracted_html: Arc::new(Mutex::new(None)),
            preset: None,
            custom_css: None,
            include_images: true,
        }
    }

    pub fn with_options(preset: Option<String>, custom_css: Option<String>) -> Self {
        Self {
            extracted_html: Arc::new(Mutex::new(None)),
            preset,
            custom_css,
            include_images: true,
        }
    }

    pub(crate) fn without_images() -> Self {
        Self {
            include_images: false,
            ..Self::new()
        }
    }
}

impl PdfOperation for PdfToHtmlOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document must be an LopdfDocument".to_string())
            })?;

        let mut html = String::new();

        // Resolve CSS using custom_css / preset or default PDF HTML CSS
        let css = if self.preset.is_some() || self.custom_css.is_some() {
            resolve_css(self.preset.as_deref(), self.custom_css.as_deref())
        } else {
            DEFAULT_PDF_HTML_CSS.trim().to_string()
        };

        let is_mmap = lopdf_doc.is_mmap();
        let raw_bytes = lopdf_doc.source_bytes();
        if let Some(bytes) = raw_bytes
            && !bytes.is_empty()
            && (!is_mmap
                || bytes.len() <= crate::operations::extract_text::MAX_PDF_OXIDE_HEAP_BYTES)
            && let Ok(mut pdf) = pdf_oxide::api::Pdf::from_bytes(bytes.to_vec())
            && let Ok(page_count) = pdf.page_count()
        {
            let mut page_nums: Vec<u32> = lopdf_doc.inner.get_pages().keys().copied().collect();
            page_nums.sort();

            html.push_str("<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>PDF Export</title>\n");
            html.push_str(&format!("<style>\n{}\n</style>\n", css));
            html.push_str("</head>\n<body>\n");

            for i in 0..page_count {
                let page_id = i + 1;

                let obj_id = if i < page_nums.len() {
                    let pid = page_nums[i];
                    *lopdf_doc.inner.get_pages().get(&pid).unwrap()
                } else {
                    (0, 0)
                };

                let page_media = if self.include_images && obj_id.0 != 0 {
                    extract_page_media(&lopdf_doc.inner, obj_id, bytes, i).unwrap_or_default()
                } else {
                    Vec::new()
                };

                html.push_str(&format!(
                    "<div class=\"page\" id=\"page-{}\" data-page=\"{}\">\n",
                    page_id, page_id
                ));

                let mut page_content = String::new();
                if let Ok(page_html) = pdf.to_html(i) {
                    page_content = page_html;
                }

                let mut all_images: Vec<(String, String, f32, f32)> = page_media;
                if self.include_images
                    && let Ok(pdf_images) = pdf.extract_images(i)
                {
                    let encode_image = |(img_idx, img): (usize, &pdf_oxide::extractors::PdfImage)| {
                        let bbox = img.bbox()?;
                        use base64::{Engine as _, engine::general_purpose};
                        let (ext, b64) = match img.data() {
                            pdf_oxide::extractors::ImageData::Jpeg(jpeg_data) => {
                                ("jpeg", general_purpose::STANDARD.encode(jpeg_data))
                            }
                            pdf_oxide::extractors::ImageData::Raw { pixels, format } => {
                                let color = match format {
                                    pdf_oxide::extractors::PixelFormat::RGB => {
                                        image::ColorType::Rgb8
                                    }
                                    pdf_oxide::extractors::PixelFormat::Grayscale => {
                                        image::ColorType::L8
                                    }
                                    pdf_oxide::extractors::PixelFormat::CMYK => {
                                        image::ColorType::Rgb8
                                    }
                                };
                                let mut png_bytes = Vec::new();
                                use image::ImageEncoder;
                                use image::codecs::png::{
                                    CompressionType, FilterType, PngEncoder,
                                };
                                if PngEncoder::new_with_quality(
                                    &mut png_bytes,
                                    CompressionType::Fast,
                                    FilterType::NoFilter,
                                )
                                .write_image(
                                    pixels,
                                    img.width(),
                                    img.height(),
                                    color.into(),
                                )
                                .is_ok()
                                {
                                    ("png", general_purpose::STANDARD.encode(&png_bytes))
                                } else {
                                    ("png", String::new())
                                }
                            }
                        };
                        if b64.is_empty() {
                            None
                        } else {
                            Some((
                                format!("Image_{}", img_idx),
                                format!("data:image/{};base64,{}", ext, b64),
                                bbox.y,
                                bbox.y + bbox.height,
                            ))
                        }
                    };

                    #[cfg(not(target_arch = "wasm32"))]
                    let encoded: Vec<(String, String, f32, f32)> = {
                        use rayon::prelude::*;
                        pdf_images
                            .par_iter()
                            .enumerate()
                            .filter_map(encode_image)
                            .collect()
                    };

                    #[cfg(target_arch = "wasm32")]
                    let encoded: Vec<(String, String, f32, f32)> = pdf_images
                        .iter()
                        .enumerate()
                        .filter_map(encode_image)
                        .collect();

                    all_images.extend(encoded);
                }

                let spans = pdf.extract_spans(i).unwrap_or_default();
                let mut image_insertions: Vec<(usize, String)> = Vec::new();

                for (name, b64, _, y1) in all_images {
                    let markup = format!(
                        "<img src=\"{}\" alt=\"Illustration {}\" style=\"max-width: 100%; border-radius: 4px; margin-top: 10px;\" />\n",
                        b64, name
                    );
                    let mut closest_span = None;
                    let mut min_dist = f32::MAX;

                    for span in &spans {
                        let span_y0 = span.bbox.y;
                        let dist = span_y0 - y1;
                        if dist >= -5.0 && dist < min_dist {
                            min_dist = dist;
                            closest_span = Some(span);
                        }
                    }

                    if let Some(span) = closest_span {
                        if let Some(pos) = page_content.find(&span.text) {
                            let mut insert_pos = pos + span.text.len();
                            while insert_pos < page_content.len()
                                && page_content.as_bytes()[insert_pos] != b'\n'
                            {
                                insert_pos += 1;
                            }
                            image_insertions.push((insert_pos, markup));
                        } else {
                            image_insertions.push((page_content.len(), markup));
                        }
                    } else {
                        image_insertions.push((0, markup));
                    }
                }

                image_insertions.sort_by(|a, b| b.0.cmp(&a.0));
                let mut final_html = page_content;
                for (pos, markup) in image_insertions {
                    let insert_pos = if final_html.is_char_boundary(pos) {
                        pos
                    } else {
                        let mut p = pos;
                        while p > 0 && !final_html.is_char_boundary(p) {
                            p -= 1;
                        }
                        p
                    };
                    final_html.insert_str(insert_pos, &format!("\n{}\n", markup));
                }

                // Preserve colors from spans
                let mut colored_html = apply_span_colors_to_html(&final_html, &spans);

                // Clean up trailing empty cells in tables
                colored_html = cleanup_trailing_empty_table_cells(&colored_html);

                html.push_str(&colored_html);

                html.push_str("</div>\n");
            }
            html.push_str("</body>\n</html>");
        }

        if html.is_empty() {
            let inner = &lopdf_doc.inner;
            let all_pages: Vec<u32> = inner.get_pages().keys().copied().collect();

            html = format!(
                "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>PDF Export</title>\n<style>\n{}\n</style>\n</head>\n<body>\n",
                css
            );

            let extract_html_block = |page_id: u32| -> OperationResult<String> {
                let text = inner.extract_text(&[page_id]).map_err(|e| {
                    PdfError::Other(format!(
                        "Failed to extract text from page {}: {}",
                        page_id, e
                    ))
                })?;
                let mut block = format!(
                    "<div class=\"page\" id=\"page-{}\" data-page=\"{}\">\n",
                    page_id, page_id
                );
                for line in text.lines() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        let escaped = trimmed
                            .replace('&', "&amp;")
                            .replace('<', "&lt;")
                            .replace('>', "&gt;");
                        block.push_str(&format!("<p>{}</p>\n", escaped));
                    }
                }
                block.push_str("</div>\n");
                Ok(block)
            };

            #[cfg(not(target_arch = "wasm32"))]
            let page_blocks: Vec<String> = {
                use rayon::prelude::*;
                all_pages
                    .par_iter()
                    .map(|&page_id| extract_html_block(page_id))
                    .collect::<OperationResult<Vec<String>>>()?
            };
            #[cfg(target_arch = "wasm32")]
            let page_blocks: Vec<String> = all_pages
                .iter()
                .map(|&page_id| extract_html_block(page_id))
                .collect::<OperationResult<Vec<String>>>()?;

            for block in page_blocks {
                html.push_str(&block);
            }

            html.push_str("</body>\n</html>");
        }

        if let Ok(mut lock) = self.extracted_html.lock() {
            *lock = Some(html);
        } else {
            return Err(PdfError::Other("Failed to acquire mutex lock".to_string()));
        }

        Ok(())
    }
}

/// Parse a 1-based inclusive page range specification (e.g. `"3"`, `"1-5,10"`, or `"all"`)
/// against `total_pages`, returning sorted, deduplicated 1-based page numbers.
pub fn parse_page_range_1based(spec: &str, total_pages: usize) -> OperationResult<Vec<usize>> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Err(PdfError::InvalidInput("Page range cannot be empty".to_string()));
    }
    if trimmed.eq_ignore_ascii_case("all") {
        return Ok((1..=total_pages).collect());
    }

    let mut pages = std::collections::BTreeSet::new();
    for part in trimmed.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return Err(PdfError::InvalidInput(format!("Invalid page range: '{spec}'")));
        }
        if let Some((start_str, end_str)) = part.split_once('-') {
            let start: usize = start_str.trim().parse().map_err(|_| {
                PdfError::InvalidInput(format!("Invalid page number in range: '{part}'"))
            })?;
            let end: usize = end_str.trim().parse().map_err(|_| {
                PdfError::InvalidInput(format!("Invalid page number in range: '{part}'"))
            })?;
            if start == 0 || end == 0 || start > end || end > total_pages {
                return Err(PdfError::InvalidInput(format!(
                    "Page range '{part}' is out of bounds (document has {total_pages} pages)"
                )));
            }
            for p in start..=end {
                pages.insert(p);
            }
        } else {
            let page: usize = part.parse().map_err(|_| {
                PdfError::InvalidInput(format!("Invalid page number: '{part}'"))
            })?;
            if page == 0 || page > total_pages {
                return Err(PdfError::InvalidInput(format!(
                    "Page {page} is out of bounds (document has {total_pages} pages)"
                )));
            }
            pages.insert(page);
        }
    }

    Ok(pages.into_iter().collect())
}

#[derive(Default)]
pub struct PdfToMarkdownOperation {
    pub pages: Option<String>,
    pub extracted_markdown: Arc<Mutex<Option<String>>>,
    pub extracted_pages: Arc<Mutex<Option<Vec<String>>>>,
}

impl PdfToMarkdownOperation {
    pub fn new() -> Self {
        Self {
            pages: None,
            extracted_markdown: Arc::new(Mutex::new(None)),
            extracted_pages: Arc::new(Mutex::new(None)),
        }
    }

    pub fn with_pages(mut self, pages: impl Into<String>) -> Self {
        self.pages = Some(pages.into());
        self
    }
}

impl PdfOperation for PdfToMarkdownOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document must be an LopdfDocument".to_string())
            })?;

        let mut md = String::new();
        let mut extracted_pages_vec: Vec<String> = Vec::new();

        let is_mmap = lopdf_doc.is_mmap();
        let raw_bytes = lopdf_doc.source_bytes();
        if let Some(bytes) = raw_bytes
            && !bytes.is_empty()
            && (!is_mmap
                || bytes.len() <= crate::operations::extract_text::MAX_PDF_OXIDE_HEAP_BYTES)
            && let Ok(mut pdf) = pdf_oxide::api::Pdf::from_bytes(bytes.to_vec())
            && let Ok(page_count) = pdf.page_count()
        {
            let mut page_nums: Vec<u32> = lopdf_doc.inner.get_pages().keys().copied().collect();
            page_nums.sort();

            let selected_pages: Vec<usize> = match self.pages.as_deref() {
                Some(spec) => parse_page_range_1based(spec, page_count)?,
                None => (1..=page_count).collect(),
            };

            let mut page_spans_cache = Vec::with_capacity(selected_pages.len());
            let mut pages_for_repeating = Vec::with_capacity(selected_pages.len());
            for &page_id in &selected_pages {
                let i = page_id - 1;
                let spans = pdf.extract_spans(i).unwrap_or_default();
                let layout_spans: Vec<crate::operations::xycut::LayoutSpan> = spans
                    .iter()
                    .map(|s| crate::operations::xycut::LayoutSpan {
                        x: s.bbox.x,
                        y: s.bbox.y,
                        width: s.bbox.width,
                        height: s.bbox.height,
                        font_size: s.font_size,
                        text: s.text.clone(),
                    })
                    .collect();
                let media_box_height = crate::operations::to_tree::page_media_box(
                    &lopdf_doc.inner,
                    page_id as u32,
                )
                .h;
                let page_height = if media_box_height > 0.0 {
                    media_box_height
                } else {
                    layout_spans
                        .iter()
                        .map(|s| s.y + s.height)
                        .fold(792.0_f32, f32::max)
                };
                pages_for_repeating.push((layout_spans.clone(), page_height));
                page_spans_cache.push((spans, layout_spans, page_height));
            }
            let repeating_margin_patterns =
                crate::operations::xycut::detect_repeating_margin_headers_footers(
                    &pages_for_repeating,
                );

            for (idx, &page_id) in selected_pages.iter().enumerate() {
                let i = page_id - 1;

                let obj_id = if i < page_nums.len() {
                    let pid = page_nums[i];
                    *lopdf_doc.inner.get_pages().get(&pid).unwrap()
                } else {
                    (0, 0)
                };

                let page_media = if obj_id.0 != 0 {
                    extract_page_media(&lopdf_doc.inner, obj_id, bytes, i).unwrap_or_default()
                } else {
                    Vec::new()
                };

                let mut all_images: Vec<(String, String, f32, f32)> = page_media;
                if let Ok(pdf_images) = pdf.extract_images(i) {
                    for (img_idx, img) in pdf_images.iter().enumerate() {
                        if let Some(bbox) = img.bbox() {
                            let (ext, b64) = match img.data() {
                                pdf_oxide::extractors::ImageData::Jpeg(jpeg_data) => {
                                    use base64::{Engine as _, engine::general_purpose};
                                    ("jpeg", general_purpose::STANDARD.encode(jpeg_data))
                                }
                                pdf_oxide::extractors::ImageData::Raw { pixels, format } => {
                                    let color = match format {
                                        pdf_oxide::extractors::PixelFormat::RGB => {
                                            image::ColorType::Rgb8
                                        }
                                        pdf_oxide::extractors::PixelFormat::Grayscale => {
                                            image::ColorType::L8
                                        }
                                        pdf_oxide::extractors::PixelFormat::CMYK => {
                                            image::ColorType::Rgb8
                                        }
                                    };
                                    let mut png_bytes = Vec::new();
                                    use image::ImageEncoder;
                                    if image::codecs::png::PngEncoder::new(&mut png_bytes)
                                        .write_image(
                                            pixels,
                                            img.width(),
                                            img.height(),
                                            color.into(),
                                        )
                                        .is_ok()
                                    {
                                        use base64::{Engine as _, engine::general_purpose};
                                        ("png", general_purpose::STANDARD.encode(&png_bytes))
                                    } else {
                                        ("png", String::new())
                                    }
                                }
                            };
                            if !b64.is_empty() {
                                all_images.push((
                                    format!("Image_{}", img_idx),
                                    format!("data:image/{};base64,{}", ext, b64),
                                    bbox.y,
                                    bbox.y + bbox.height,
                                ));
                            }
                        }
                    }
                }

                if let Ok(raw_page_md) = pdf.to_markdown(i) {
                    let page_header = format!("# Page {}\n\n", page_id);
                    md.push_str(&page_header);

                    let (spans, layout_spans, page_height) = &page_spans_cache[idx];
                    let xycut_md =
                        crate::operations::xycut::order_page_spans_to_markdown_with_repeating(
                            layout_spans,
                            *page_height,
                            &repeating_margin_patterns,
                        );
                    let has_structured_md = raw_page_md.lines().any(|line| {
                        let t = line.trim_start();
                        t.starts_with('#')
                            || t.starts_with('|')
                            || t.starts_with("- ")
                            || t.starts_with("* ")
                            || t.starts_with("> ")
                            || t.starts_with("```")
                    });
                    let page_md = if has_structured_md || xycut_md.is_empty() {
                        if repeating_margin_patterns.is_empty() {
                            raw_page_md
                        } else {
                            raw_page_md
                                .lines()
                                .filter(|line| {
                                    let trimmed = line.trim();
                                    let inner = trimmed
                                        .strip_prefix("**")
                                        .and_then(|s| s.strip_suffix("**"))
                                        .unwrap_or(trimmed)
                                        .trim();
                                    let is_page_num = !inner.is_empty()
                                        && inner.len() <= 4
                                        && inner.chars().all(|c| c.is_ascii_digit());
                                    if is_page_num {
                                        return false;
                                    }
                                    let norm = crate::operations::xycut::normalize_digits(trimmed);
                                    norm.is_empty()
                                        || !repeating_margin_patterns.iter().any(|(p, _)| p == &norm)
                                })
                                .collect::<Vec<_>>()
                                .join("\n")
                        }
                    } else {
                        xycut_md
                    };
                    let mut image_insertions: Vec<(usize, String)> = Vec::new();

                    for (name, b64, _, y1) in all_images {
                        let markup = format!("![Illustration {}]({})", name, b64);
                        let mut closest_span = None;
                        let mut min_dist = f32::MAX;

                        for span in spans {
                            let span_y0 = span.bbox.y;
                            let dist = span_y0 - y1;
                            if dist >= -5.0 && dist < min_dist {
                                min_dist = dist;
                                closest_span = Some(span);
                            }
                        }

                        if let Some(span) = closest_span {
                            if let Some(pos) = page_md.find(&span.text) {
                                let mut insert_pos = pos + span.text.len();
                                while insert_pos < page_md.len()
                                    && page_md.as_bytes()[insert_pos] != b'\n'
                                {
                                    insert_pos += 1;
                                }
                                image_insertions.push((insert_pos, markup));
                            } else {
                                image_insertions.push((page_md.len(), markup));
                            }
                        } else {
                            image_insertions.push((0, markup));
                        }
                    }

                    image_insertions.sort_by(|a, b| b.0.cmp(&a.0));
                    let mut final_md = page_md;
                    for (pos, markup) in image_insertions {
                        let insert_pos = if final_md.is_char_boundary(pos) {
                            pos
                        } else {
                            let mut p = pos;
                            while p > 0 && !final_md.is_char_boundary(p) {
                                p -= 1;
                            }
                            p
                        };
                        final_md.insert_str(insert_pos, &format!("\n\n{}\n\n", markup));
                    }

                    final_md = strip_arxiv_margin_stamps(&final_md);
                    final_md = dehyphenate_markdown(&final_md);
                    if page_id == 1 {
                        final_md = normalize_page1_title_block(&final_md);
                    }

                    let doc_ast = crate::operations::docast::LayoutExtractor::parse_text(&final_md);
                    let structured_md = doc_ast.to_markdown();
                    let mut page_block = page_header;
                    if !structured_md.is_empty() {
                        page_block.push_str(&structured_md);
                    } else {
                        page_block.push_str(final_md.trim());
                    }
                    page_block.push_str("\n\n");
                    md.push_str(&page_block[format!("# Page {}\n\n", page_id).len()..]);
                    extracted_pages_vec.push(page_block);
                }
            }
        }

        if md.is_empty() {
            let inner = &lopdf_doc.inner;
            let all_pages: Vec<u32> = match self.pages.as_deref() {
                Some(spec) => {
                    let total = inner.get_pages().len();
                    parse_page_range_1based(spec, total)?
                        .into_iter()
                        .map(|p| p as u32)
                        .collect()
                }
                None => inner.get_pages().keys().copied().collect(),
            };

            let extract_md_block = |page_id: u32| -> OperationResult<String> {
                let text = inner.extract_text(&[page_id]).map_err(|e| {
                    PdfError::Other(format!(
                        "Failed to extract text from page {}: {}",
                        page_id, e
                    ))
                })?;
                let doc_ast = crate::operations::docast::LayoutExtractor::parse_text(&text);
                let page_md = doc_ast.to_markdown();
                let mut block = format!("# Page {}\n\n", page_id);
                if page_md.is_empty() {
                    block.push_str(text.trim());
                } else {
                    block.push_str(&page_md);
                }
                block.push_str("\n\n");
                Ok(block)
            };

            #[cfg(not(target_arch = "wasm32"))]
            let page_blocks: Vec<String> = {
                use rayon::prelude::*;
                all_pages
                    .par_iter()
                    .map(|&page_id| extract_md_block(page_id))
                    .collect::<OperationResult<Vec<String>>>()?
            };
            #[cfg(target_arch = "wasm32")]
            let page_blocks: Vec<String> = all_pages
                .iter()
                .map(|&page_id| extract_md_block(page_id))
                .collect::<OperationResult<Vec<String>>>()?;

            for block in &page_blocks {
                md.push_str(block);
            }

            extracted_pages_vec = page_blocks;
        }

        let stitched_md = stitch_multipage_markdown_tables(&extracted_pages_vec);

        if let Ok(mut lock) = self.extracted_pages.lock() {
            *lock = Some(extracted_pages_vec);
        } else {
            return Err(PdfError::Other("Failed to acquire mutex lock".to_string()));
        }

        if let Ok(mut lock) = self.extracted_markdown.lock() {
            *lock = Some(stitched_md);
        } else {
            return Err(PdfError::Other("Failed to acquire mutex lock".to_string()));
        }

        Ok(())
    }
}

fn is_markdown_table_row(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with('|') && trimmed.len() > 1
}

fn parse_markdown_table_cells(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'|') {
            current.push('\\');
            current.push('|');
            chars.next();
        } else if c == '|' {
            cells.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(c);
        }
    }
    cells.push(current.trim().to_string());
    cells
}

fn is_markdown_separator_row(line: &str) -> bool {
    if !is_markdown_table_row(line) {
        return false;
    }
    let cells = parse_markdown_table_cells(line);
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'))
}

/// Stitch Markdown tables that split across consecutive page breaks.
///
/// If page `N` ends with a Markdown table and page `N+1` starts with a Markdown table
/// having the same column count, they are merged into one table. Repeated header + separator
/// rows at the start of page `N+1`'s table are deduplicated.
pub fn stitch_multipage_markdown_tables(pages_md: &[String]) -> String {
    if pages_md.is_empty() {
        return String::new();
    }

    let mut acc_lines: Vec<String> = pages_md[0].lines().map(String::from).collect();
    let mut ends_with_newline = pages_md[0].ends_with('\n');

    for page in &pages_md[1..] {
        let page_lines: Vec<&str> = page.lines().collect();
        let next_ends_with_newline = page.ends_with('\n');

        let prev_table = {
            let mut end = acc_lines.len();
            while end > 0 && acc_lines[end - 1].trim().is_empty() {
                end -= 1;
            }
            if end > 0 && is_markdown_table_row(&acc_lines[end - 1]) {
                let mut start = end - 1;
                while start > 0 && is_markdown_table_row(&acc_lines[start - 1]) {
                    start -= 1;
                }
                let header_cells = parse_markdown_table_cells(&acc_lines[start]);
                Some((end, header_cells))
            } else {
                None
            }
        };

        let next_table = {
            let mut start = 0;
            while start < page_lines.len() && page_lines[start].trim().is_empty() {
                start += 1;
            }
            if start < page_lines.len() && is_markdown_table_row(page_lines[start]) {
                let mut end = start;
                while end + 1 < page_lines.len() && is_markdown_table_row(page_lines[end + 1]) {
                    end += 1;
                }
                let header_cells = parse_markdown_table_cells(page_lines[start]);
                Some((start, end, header_cells))
            } else {
                None
            }
        };

        if let (Some((prev_end, prev_header)), Some((next_start, next_end, next_header))) =
            (&prev_table, &next_table)
            && !prev_header.is_empty()
            && prev_header.len() == next_header.len()
        {
            acc_lines.truncate(*prev_end);
            let mut skip_until = *next_start;
            if next_header == prev_header {
                skip_until += 1;
                if skip_until <= *next_end && is_markdown_separator_row(page_lines[skip_until]) {
                    skip_until += 1;
                }
            }
            for line in &page_lines[skip_until..] {
                acc_lines.push((*line).to_string());
            }
        } else {
            if prev_table.is_some()
                && next_table.is_some()
                && !acc_lines.last().is_some_and(|l| l.trim().is_empty())
                && !page_lines.first().is_some_and(|l| l.trim().is_empty())
            {
                acc_lines.push(String::new());
            }
            for line in &page_lines {
                acc_lines.push((*line).to_string());
            }
        }

        ends_with_newline = next_ends_with_newline;
    }

    let mut out = acc_lines.join("\n");
    if ends_with_newline && !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// Strips standalone `arXiv:NNNN.NNNNN[vN] [cat] ...` margin stamp lines
/// without touching inline citations inside reference entries.
pub fn strip_arxiv_margin_stamps(md: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for line in md.lines() {
        if is_standalone_arxiv_stamp(line.trim()) {
            continue;
        }
        out.push(line);
    }
    let mut joined = out.join("\n");
    if md.ends_with('\n') && !joined.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

pub(crate) fn is_standalone_arxiv_stamp(trimmed: &str) -> bool {
    if trimmed.len() < 12 {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("arxiv:") else {
        return false;
    };
    let bytes = rest.as_bytes();
    let mut i = 0;
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i - start != 4 || bytes.get(i) != Some(&b'.') {
        return false;
    }
    i += 1;
    let frac_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let frac_len = i - frac_start;
    if !(4..=5).contains(&frac_len) {
        return false;
    }
    if bytes.get(i) == Some(&b'v') {
        i += 1;
        let v_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == v_start {
            return false;
        }
    }
    let tail = rest[i..].trim_start();
    tail.is_empty() || tail.starts_with('[')
}

/// Merges mid-word soft line-break hyphens (e.g. `representa-tion` -> `representation`)
/// while skipping fenced code blocks, inline code spans, URLs, and known compound words.
pub fn dehyphenate_markdown(md: &str) -> String {
    let lines: Vec<&str> = md.lines().collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut fence: Option<(char, usize)> = None;
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();
        if let Some((fc, flen)) = fence {
            let close_len = trimmed.chars().take_while(|&c| c == fc).count();
            if close_len >= flen && trimmed[close_len..].trim().is_empty() {
                fence = None;
            }
            out.push(line.to_string());
            i += 1;
            continue;
        }
        if let Some(first) = trimmed.chars().next()
            && (first == '`' || first == '~')
        {
            let open_len = trimmed.chars().take_while(|&c| c == first).count();
            if open_len >= 3 && (first == '~' || !trimmed[open_len..].contains('`')) {
                fence = Some((first, open_len));
                out.push(line.to_string());
                i += 1;
                continue;
            }
        }
        let mut current = line.to_string();
        while i + 1 < lines.len() {
            let line_trim_end = current.trim_end();
            let next_trim_start = lines[i + 1].trim_start();
            if line_trim_end.ends_with('-')
                && !line_trim_end.ends_with("--")
                && should_join_hyphenated_line(line_trim_end)
                && line_trim_end
                    .strip_suffix('-')
                    .and_then(|s| s.chars().last())
                    .is_some_and(|c| c.is_alphabetic())
                && next_trim_start
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_lowercase())
            {
                let prefix = line_trim_end.strip_suffix('-').unwrap_or(line_trim_end);
                current = format!("{}{}", prefix, next_trim_start);
                i += 1;
            } else {
                break;
            }
        }
        out.push(dehyphenate_prose_line(&current));
        i += 1;
    }

    let mut joined = out.join("\n");
    if md.ends_with('\n') && !joined.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

fn should_join_hyphenated_line(line_trim_end: &str) -> bool {
    let chars: Vec<char> = line_trim_end.chars().collect();
    let mut i = 0;
    let mut inline_backticks: Option<usize> = None;
    while i < chars.len() {
        if chars[i] == '`' {
            let mut run_len = 0;
            while i + run_len < chars.len() && chars[i + run_len] == '`' {
                run_len += 1;
            }
            match inline_backticks {
                None => {
                    // Only treat as opening inline code if a matching closing run exists later in the line.
                    let mut j = i + run_len;
                    let mut has_closing = false;
                    while j < chars.len() {
                        if chars[j] == '`' {
                            let mut close_len = 0;
                            while j + close_len < chars.len() && chars[j + close_len] == '`' {
                                close_len += 1;
                            }
                            if close_len == run_len {
                                has_closing = true;
                                break;
                            }
                            j += close_len;
                        } else {
                            j += 1;
                        }
                    }
                    if has_closing {
                        inline_backticks = Some(run_len);
                    }
                }
                Some(open_len) if run_len == open_len => inline_backticks = None,
                Some(_) => {}
            }
            i += run_len;
        } else {
            i += 1;
        }
    }
    if inline_backticks.is_some() {
        return false;
    }
    let last_tok = line_trim_end.split_whitespace().last().unwrap_or("");
    !last_tok.contains("://") && !last_tok.starts_with("www.") && !last_tok.contains('`')
}

fn dehyphenate_prose_line(line: &str) -> String {
    if !line.contains('-') {
        return line.to_string();
    }
    let mut out = String::with_capacity(line.len());
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut inline_backticks: Option<usize> = None;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '`' {
            let mut run_len = 0;
            while i + run_len < chars.len() && chars[i + run_len] == '`' {
                run_len += 1;
            }
            match inline_backticks {
                None => {
                    // Only treat as opening inline code if a matching closing run exists later in the line.
                    let mut j = i + run_len;
                    let mut has_closing = false;
                    while j < chars.len() {
                        if chars[j] == '`' {
                            let mut close_len = 0;
                            while j + close_len < chars.len() && chars[j + close_len] == '`' {
                                close_len += 1;
                            }
                            if close_len == run_len {
                                has_closing = true;
                                break;
                            }
                            j += close_len;
                        } else {
                            j += 1;
                        }
                    }
                    if has_closing {
                        inline_backticks = Some(run_len);
                    }
                }
                Some(open_len) if run_len == open_len => inline_backticks = None,
                Some(_) => {}
            }
            for _ in 0..run_len {
                out.push('`');
            }
            i += run_len;
            continue;
        }
        if inline_backticks.is_some() {
            out.push(ch);
            i += 1;
            continue;
        }
        if ch.is_whitespace() {
            out.push(ch);
            i += 1;
            continue;
        }

        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '`' {
            i += 1;
        }
        let token: String = chars[start..i].iter().collect();
        out.push_str(&dehyphenate_token(&token));
    }
    out
}

fn dehyphenate_token(token: &str) -> String {
    let lower = token.to_ascii_lowercase();
    if lower.contains("://")
        || lower.starts_with("www.")
        || lower.starts_with("http:")
        || lower.starts_with("https:")
        || token.contains('@')
        || token.contains('/')
    {
        return token.to_string();
    }

    let core_start = token
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(token.len());
    let core_end = token
        .rfind(|c: char| c.is_ascii_alphabetic())
        .map(|p| p + 1)
        .unwrap_or(core_start);
    if core_start >= core_end {
        return token.to_string();
    }
    let prefix = &token[..core_start];
    let core = &token[core_start..core_end];
    let suffix = &token[core_end..];

    let Some((left, right)) = core.split_once('-') else {
        return token.to_string();
    };
    if right.contains('-') {
        return token.to_string();
    }
    if left.len() < 2
        || right.len() < 2
        || !left.bytes().all(|b| b.is_ascii_alphabetic())
        || !right.bytes().all(|b| b.is_ascii_lowercase())
    {
        return token.to_string();
    }

    let left_lower = left.to_ascii_lowercase();
    let compound_prefixes = [
        "pre", "post", "non", "sub", "multi", "anti", "co", "de", "semi", "self", "cross",
        "inter", "intra", "over", "under", "out", "well", "high", "low", "real", "open", "end",
        "fine", "task", "token", "sentence", "word", "left", "right", "state", "feature",
        "zero", "one", "two", "three", "four", "five", "long", "short", "full", "half", "meta",
        "hyper", "micro", "macro", "auto", "bio", "geo", "neo", "pro", "single", "dual",
        "first", "second", "third", "best", "worst", "next", "last", "back", "front",
        "top", "bottom", "hard", "soft", "fast", "slow", "wide", "deep", "large", "small",
        "base", "data", "text", "char", "byte", "bit", "line", "page", "part", "step", "time",
        "case", "role", "type", "code", "rule", "loss", "cost", "risk", "user", "test", "train",
        "dev", "val", "model", "layer", "head", "node", "edge", "tree", "path", "span", "pair",
        "set", "map", "key", "min", "max", "avg", "std", "var", "log", "exp", "sin", "cos",
        "un", "bi", "tri", "quad", "poly", "mono", "omni", "equi", "iso", "mid", "off",
        "all", "any", "per", "peer", "double", "via", "few", "many", "most", "both", "each", "own", "new", "old",
    ];
    let compound_suffixes = [
        "based", "level", "specific", "tuning", "tuned", "trained", "training", "attention",
        "optimal", "source", "world", "known", "linear", "entropy", "directional", "scale",
        "term", "time", "step", "way", "side", "end", "line", "art", "out", "off", "up", "in",
        "free", "wise", "like", "only", "rich", "safe", "fast", "slow", "wide", "deep", "high",
        "low", "long", "short", "hard", "soft", "full", "half", "part", "mode", "type", "form",
        "size", "rate", "loss", "cost", "rank", "sort", "mask", "head", "node", "edge",
        "pair", "span", "word", "text", "data", "code", "rule", "task", "test", "fold", "shot",
        "pass", "norm", "pool", "gram", "byte", "char", "bits", "keys", "sets", "maps", "reviewed", "blind",
    ];
    let is_known_compound = compound_prefixes.contains(&left_lower.as_str())
        || compound_suffixes.contains(&right);
    if is_known_compound {
        return token.to_string();
    }

    format!("{}{}{}{}", prefix, left, right, suffix)
}

/// Reorders interleaved page-1 title chunks ahead of author/affiliation blocks
/// (e.g., `### BERT: Pre-training`, `#### Jacob Devlin`, `**of** **Deep**`,
/// `### Language Understanding` -> title line followed by author lines).
pub fn normalize_page1_title_block(md: &str) -> String {
    let blocks: Vec<&str> = md.split("\n\n").collect();
    if blocks.len() < 3 {
        return md.to_string();
    }

    let abs_idx = blocks
        .iter()
        .position(|b| {
            let t = b.trim().trim_start_matches('#').trim();
            t.eq_ignore_ascii_case("abstract")
        });
    let Some(abs_idx) = abs_idx else {
        return md.to_string();
    };
    if abs_idx < 2 {
        return md.to_string();
    }

    let head = &blocks[..abs_idx];
    let first_trim = head[0].trim();
    if !first_trim.starts_with("### ") && !first_trim.starts_with("## ") && !first_trim.starts_with("# ") {
        return md.to_string();
    }
    let title_prefix_hashes = first_trim.bytes().take_while(|&b| b == b'#').count();
    let title_prefix = &first_trim[..title_prefix_hashes];

    let mut title_parts: Vec<String> = Vec::new();
    let mut other_parts: Vec<&str> = Vec::new();
    let mut saw_interleave = false;
    let mut saw_non_title = false;

    for block in head {
        let t = block.trim();
        if t.is_empty() {
            continue;
        }
        let hashes = t.bytes().take_while(|&b| b == b'#').count();
        let is_same_level_title =
            hashes == title_prefix_hashes && t.as_bytes().get(hashes) == Some(&b' ');
        let is_bold_connector = t.starts_with("**")
            && t.ends_with("**")
            && t.split_whitespace().count() <= 4
            && !t.contains(',')
            && t.trim_start_matches('*')
                .trim_start()
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_lowercase());

        if is_same_level_title {
            if saw_non_title {
                saw_interleave = true;
            }
            let text = t[hashes..].trim();
            if !text.is_empty() {
                title_parts.push(text.to_string());
            }
        } else if is_bold_connector && saw_non_title {
            saw_interleave = true;
            let cleaned = t.replace("**", "");
            let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
            if !cleaned.is_empty() {
                title_parts.push(cleaned);
            }
        } else {
            saw_non_title = true;
            other_parts.push(block);
        }
    }

    if !saw_interleave || title_parts.len() < 2 {
        return md.to_string();
    }

    let mut rebuilt: Vec<String> = Vec::new();
    rebuilt.push(format!("{} {}", title_prefix, title_parts.join(" ")));
    for other in other_parts {
        rebuilt.push((*other).to_string());
    }
    for rest in &blocks[abs_idx..] {
        rebuilt.push((*rest).to_string());
    }
    rebuilt.join("\n\n")
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PageMetadata {
    pub page_number: u32,
    pub char_count: usize,
    pub word_count: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LlmExportMetadata {
    pub total_pages: usize,
    pub total_chars: usize,
    pub total_words: usize,
    pub pages: Vec<PageMetadata>,
}

#[derive(Default)]
pub struct PdfToLlmExportOperation {
    pub extracted_markdown: Arc<Mutex<Option<String>>>,
    pub metadata: Arc<Mutex<Option<LlmExportMetadata>>>,
}

impl PdfToLlmExportOperation {
    pub fn new() -> Self {
        Self {
            extracted_markdown: Arc::new(Mutex::new(None)),
            metadata: Arc::new(Mutex::new(None)),
        }
    }
}

impl PdfOperation for PdfToLlmExportOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document must be an LopdfDocument".to_string())
            })?;

        let inner = &lopdf_doc.inner;
        let all_pages: Vec<u32> = inner.get_pages().keys().copied().collect();

        let process_llm_page = |page_id: u32| -> OperationResult<(PageMetadata, String)> {
            let text = inner.extract_text(&[page_id]).map_err(|e| {
                PdfError::Other(format!(
                    "Failed to extract text from page {}: {}",
                    page_id, e
                ))
            })?;
            let doc_ast = crate::operations::docast::LayoutExtractor::parse_text(&text);
            let page_md = doc_ast.to_markdown();
            let content = if page_md.is_empty() {
                text.trim().to_string()
            } else {
                page_md
            };

            let chars = content.chars().count();
            let words = content.split_whitespace().count();
            let meta = PageMetadata {
                page_number: page_id,
                char_count: chars,
                word_count: words,
            };
            let section = format!("## Page {}\n\n{}\n\n---\n\n", page_id, content);
            Ok((meta, section))
        };

        #[cfg(not(target_arch = "wasm32"))]
        let page_results: Vec<(PageMetadata, String)> = {
            use rayon::prelude::*;
            all_pages
                .par_iter()
                .map(|&page_id| process_llm_page(page_id))
                .collect::<OperationResult<Vec<_>>>()?
        };
        #[cfg(target_arch = "wasm32")]
        let page_results: Vec<(PageMetadata, String)> = all_pages
            .iter()
            .map(|&page_id| process_llm_page(page_id))
            .collect::<OperationResult<Vec<_>>>()?;

        let mut md = String::new();
        let mut pages_meta = Vec::with_capacity(page_results.len());
        let mut total_chars = 0;
        let mut total_words = 0;

        for (pm, section) in page_results {
            total_chars += pm.char_count;
            total_words += pm.word_count;
            pages_meta.push(pm);
            md.push_str(&section);
        }

        let meta = LlmExportMetadata {
            total_pages: all_pages.len(),
            total_chars,
            total_words,
            pages: pages_meta,
        };

        if let Ok(mut lock) = self.extracted_markdown.lock() {
            *lock = Some(md);
        } else {
            return Err(PdfError::Other("Failed to acquire mutex lock".to_string()));
        }

        if let Ok(mut lock) = self.metadata.lock() {
            *lock = Some(meta);
        } else {
            return Err(PdfError::Other("Failed to acquire mutex lock".to_string()));
        }

        Ok(())
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JsonImage {
    pub id: String,
    pub page_number: u32,
    pub format: String, // "png" or "jpeg"
    pub width: u32,
    pub height: u32,
    pub bbox: Option<[f32; 4]>, // [x0, y0, x1, y1] coordinates on page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base64_data: Option<String>, // "data:image/png;base64,..." or raw base64
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JsonPage {
    pub page_number: u32,
    pub text: String,
    #[serde(default)]
    pub char_count: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<JsonImage>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JsonDocument {
    pub document_name: String,
    pub pages: Vec<JsonPage>,
}

pub struct PdfToJsonOperation {
    pub document_name: String,
    pub extracted_json: Arc<Mutex<Option<String>>>,
}

impl PdfToJsonOperation {
    pub fn new(document_name: String) -> Self {
        Self {
            document_name,
            extracted_json: Arc::new(Mutex::new(None)),
        }
    }
}

impl PdfOperation for PdfToJsonOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document must be an LopdfDocument".to_string())
            })?;

        let inner = &lopdf_doc.inner;
        let all_pages: Vec<u32> = inner.get_pages().keys().copied().collect();

        let build_json_page = |page_id: u32| -> OperationResult<JsonPage> {
            let text = inner.extract_text(&[page_id]).map_err(|e| {
                PdfError::Other(format!(
                    "Failed to extract text from page {}: {}",
                    page_id, e
                ))
            })?;
            let chars = text.chars().count();
            Ok(JsonPage {
                page_number: page_id,
                text,
                char_count: chars,
                images: vec![],
            })
        };

        #[cfg(not(target_arch = "wasm32"))]
        let pages_data: Vec<JsonPage> = {
            use rayon::prelude::*;
            all_pages
                .par_iter()
                .map(|&page_id| build_json_page(page_id))
                .collect::<OperationResult<Vec<JsonPage>>>()?
        };
        #[cfg(target_arch = "wasm32")]
        let pages_data: Vec<JsonPage> = all_pages
            .iter()
            .map(|&page_id| build_json_page(page_id))
            .collect::<OperationResult<Vec<JsonPage>>>()?;

        let doc_struct = JsonDocument {
            document_name: self.document_name.clone(),
            pages: pages_data,
        };

        let json_str = serde_json::to_string_pretty(&doc_struct)
            .map_err(|e| PdfError::Other(format!("Failed to serialize JSON: {}", e)))?;

        if let Ok(mut lock) = self.extracted_json.lock() {
            *lock = Some(json_str);
        } else {
            return Err(PdfError::Other("Failed to acquire mutex lock".to_string()));
        }

        Ok(())
    }
}

pub struct JsonToPdfOperation {
    pub json_content: String,
}

impl JsonToPdfOperation {
    pub fn new(json_content: String) -> Self {
        Self { json_content }
    }
}

impl PdfOperation for JsonToPdfOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document must be an LopdfDocument".to_string())
            })?;

        let doc_struct: JsonDocument = serde_json::from_str(&self.json_content)
            .map_err(|e| PdfError::Other(format!("Failed to parse JSON: {}", e)))?;

        let mut inner = lopdf::Document::with_version("1.5");

        let font_id = inner.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
        });

        let pages_id = inner.new_object_id();
        let mut page_ids = vec![];

        for json_page in doc_struct.pages {
            let mut ops = vec![
                lopdf::content::Operation::new("BT", vec![]),
                lopdf::content::Operation::new("Tf", vec!["F1".into(), 12.into()]),
                lopdf::content::Operation::new("Td", vec![50.into(), 750.into()]),
            ];

            for line in json_page.text.lines() {
                ops.push(lopdf::content::Operation::new(
                    "Tj",
                    vec![lopdf::Object::string_literal(line)],
                ));
                ops.push(lopdf::content::Operation::new(
                    "Td",
                    vec![0.into(), (-15).into()],
                ));
            }

            ops.push(lopdf::content::Operation::new("ET", vec![]));

            let mut resources = dictionary! {
                "Font" => dictionary! {
                    "F1" => font_id,
                },
            };

            let mut xobjects = lopdf::Dictionary::new();

            // Handle images if any
            for (idx, img) in json_page.images.iter().enumerate() {
                let img_name = format!("Im{}", idx);
                let (width, height, image_bytes) = if let Some(b64) = &img.base64_data {
                    let b64_str = if b64.starts_with("data:image/") {
                        b64.split(',').nth(1).unwrap_or(b64)
                    } else {
                        b64
                    };

                    use base64::{Engine as _, engine::general_purpose};
                    let bytes = general_purpose::STANDARD
                        .decode(b64_str)
                        .map_err(|e| PdfError::Other(format!("Failed to decode base64: {}", e)))?;

                    let img_reader = image::load_from_memory(&bytes)
                        .map_err(|e| PdfError::Other(format!("Failed to parse image: {}", e)))?;

                    let img_rgb = img_reader.to_rgb8();
                    let (w, h) = img_rgb.dimensions();
                    (w, h, img_rgb.into_raw())
                } else if let Some(path) = &img.file_path {
                    let img_reader = image::open(path).map_err(|e| {
                        PdfError::Other(format!("Failed to load image from path: {}", e))
                    })?;
                    let img_rgb = img_reader.to_rgb8();
                    let (w, h) = img_rgb.dimensions();
                    (w, h, img_rgb.into_raw())
                } else {
                    continue;
                };

                let mut compressed = Vec::new();
                {
                    use flate2::Compression;
                    use flate2::write::ZlibEncoder;
                    use std::io::Write;
                    let mut encoder = ZlibEncoder::new(&mut compressed, Compression::default());
                    encoder
                        .write_all(&image_bytes)
                        .map_err(|e: std::io::Error| PdfError::Other(e.to_string()))?;
                }

                let image_dict = dictionary! {
                    "Type" => "XObject",
                    "Subtype" => "Image",
                    "Width" => width as i64,
                    "Height" => height as i64,
                    "ColorSpace" => "DeviceRGB",
                    "BitsPerComponent" => 8,
                    "Filter" => "FlateDecode",
                };

                let img_stream = lopdf::Stream::new(image_dict, compressed);
                let img_id = inner.add_object(img_stream);

                xobjects.set(img_name.clone(), img_id);

                if let Some(bbox) = img.bbox {
                    let (x0, y0, x1, y1) = (bbox[0], bbox[1], bbox[2], bbox[3]);
                    let w = x1 - x0;
                    let h = y1 - y0;

                    ops.push(lopdf::content::Operation::new("q", vec![]));
                    ops.push(lopdf::content::Operation::new(
                        "cm",
                        vec![w.into(), 0.into(), 0.into(), h.into(), x0.into(), y0.into()],
                    ));
                    ops.push(lopdf::content::Operation::new("Do", vec![img_name.into()]));
                    ops.push(lopdf::content::Operation::new("Q", vec![]));
                }
            }

            if !xobjects.is_empty() {
                resources.set("XObject", xobjects);
            }

            let content_stream = lopdf::content::Content { operations: ops };
            let content_id = inner.add_object(lopdf::Stream::new(
                dictionary! {},
                content_stream
                    .encode()
                    .map_err(|e| PdfError::Other(e.to_string()))?,
            ));

            let page_dict = dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
                "Contents" => content_id,
                "Resources" => resources,
            };

            let page_id = inner.add_object(page_dict);
            page_ids.push(page_id);
        }

        let pages_dict = dictionary! {
            "Type" => "Pages",
            "Kids" => page_ids.clone().into_iter().map(lopdf::Object::Reference).collect::<Vec<_>>(),
            "Count" => page_ids.len() as i32,
        };
        inner
            .objects
            .insert(pages_id, lopdf::Object::Dictionary(pages_dict));

        let catalog_id = inner.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });

        inner.trailer.set("Root", catalog_id);

        lopdf_doc.inner = inner;

        Ok(())
    }
}

pub struct PdfToDocxOperation {
    pub output_path: std::path::PathBuf,
}

impl PdfToDocxOperation {
    pub fn new(output_path: std::path::PathBuf) -> Self {
        Self { output_path }
    }
}

#[derive(Debug, Clone)]
pub struct TextSpan {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub is_bold: bool,
    pub is_italic: bool,
    pub color_hex: String,
}

#[allow(dead_code)]
fn sanitize_xml_text(s: &str) -> String {
    s.chars()
        .filter(|&c| {
            c == '\t'
                || c == '\n'
                || c == '\r'
                || ('\u{0020}'..='\u{D7FF}').contains(&c)
                || ('\u{E000}'..='\u{FFFD}').contains(&c)
        })
        .collect()
}

pub fn sanitize_font_name(raw_name: &str) -> String {
    // 1. Strip 6-char random subset prefix e.g. "JFGNNE+SourceSansPro-Bold" -> "SourceSansPro-Bold"
    let cleaned = if let Some((prefix, rest)) = raw_name.split_once('+') {
        if prefix.len() == 6 && prefix.chars().all(|c| c.is_ascii_uppercase()) {
            rest
        } else {
            raw_name
        }
    } else {
        raw_name
    };

    // 2. Separate font family from weight suffix
    let family = cleaned
        .trim_end_matches("-Bold")
        .trim_end_matches("-Regular")
        .trim_end_matches("-Italic")
        .trim_end_matches("-BoldItalic")
        .trim_end_matches(",Bold")
        .trim_end_matches(",Italic");

    // 3. Insert spaces between CamelCase words if needed (e.g., "SourceSansPro" -> "Source Sans Pro")
    let mut normalized = String::new();
    let chars: Vec<char> = family.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        if i > 0 && ch.is_ascii_uppercase() && chars[i - 1].is_ascii_lowercase() {
            normalized.push(' ');
        }
        normalized.push(ch);
    }

    if normalized.is_empty() || (normalized.starts_with('F') && normalized.len() <= 3) {
        "Arial".to_string()
    } else {
        normalized
    }
}

#[derive(Debug, Clone)]
pub enum LayoutItem {
    Paragraph(Vec<TextSpan>),
    Table(Vec<Vec<Vec<TextSpan>>>),
}

/// EMU scaling constants for OpenXML DrawingML
pub const EMUS_PER_INCH: u32 = 914_400;
pub const MAX_DOCX_PAGE_WIDTH_EMUS: u32 = 4_500_000;

fn parse_inline_css(style_str: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for part in style_str.split(';') {
        if let Some((k, v)) = part.split_once(':') {
            map.insert(k.trim().to_lowercase(), v.trim().to_string());
        }
    }
    map
}

fn extract_hex_color_from_style(style_str: &str) -> Option<String> {
    let styles = parse_inline_css(style_str);
    if let Some(color) = styles.get("color") {
        let trimmed = color.trim().trim_start_matches('#');
        if trimmed.len() == 6 && trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(trimmed.to_ascii_uppercase());
        }
    }
    None
}

pub fn decode_data_uri(uri: &str) -> Option<(String, Vec<u8>)> {
    if !uri.starts_with("data:image/") {
        return None;
    }
    let parts: Vec<&str> = uri.splitn(2, ',').collect();
    if parts.len() != 2 {
        return None;
    }
    let mime = parts[0]
        .strip_prefix("data:image/")?
        .strip_suffix(";base64")?;
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let bytes = STANDARD.decode(parts[1]).ok()?;
    Some((mime.to_string(), bytes))
}

impl PdfOperation for PdfToDocxOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        // Run PdfToHtmlOperation as Universal Intermediate Representation (IR)
        let html_op = PdfToHtmlOperation::new();
        html_op.execute(document)?;
        let html = {
            let guard = html_op.extracted_html.lock().unwrap();
            guard.clone().unwrap_or_default()
        };

        let _lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document must be an LopdfDocument".to_string())
            })?;

        use docx_rs::{
            AlignmentType, BorderType, Docx, Paragraph, Run, RunFonts, Shading, Table, TableBorder,
            TableBorderPosition, TableBorders, TableCell, TableCellMargins, TableRow,
        };

        let mut docx = Docx::new().page_margin(
            docx_rs::PageMargin::new()
                .top(720)
                .bottom(720)
                .left(720)
                .right(720),
        );

        let parsed_doc = scraper::Html::parse_document(&html);
        let page_sel = scraper::Selector::parse("div.page").unwrap();
        let block_sel = scraper::Selector::parse("h1, h2, h3, h4, h5, h6, p, table, img").unwrap();
        let tr_sel = scraper::Selector::parse("tr").unwrap();
        let cell_sel = scraper::Selector::parse("th, td").unwrap();

        // Helper to extract styled runs recursively from an HTML element
        fn extract_runs_from_element(
            node: scraper::ElementRef,
            parent_bold: bool,
            parent_italic: bool,
            parent_color: Option<&str>,
            font_size: usize,
        ) -> Vec<Run> {
            let mut runs = Vec::new();

            for child in node.children() {
                if let Some(text_node) = child.value().as_text() {
                    let text = text_node.text.as_ref();
                    if !text.is_empty() {
                        let color_val = parent_color.unwrap_or("334155");
                        let mut r = Run::new()
                            .add_text(text)
                            .fonts(RunFonts::new().ascii("Arial").hi_ansi("Arial"))
                            .size(font_size)
                            .color(color_val);
                        if parent_bold {
                            r = r.bold();
                        }
                        if parent_italic {
                            r = r.italic();
                        }
                        runs.push(r);
                    }
                } else if let Some(el_node) = child.value().as_element() {
                    if let Some(child_ref) = scraper::ElementRef::wrap(child) {
                        let tag = el_node.name();
                        let is_bold = parent_bold || tag == "strong" || tag == "b";
                        let is_italic = parent_italic || tag == "em" || tag == "i";
                        let child_style = el_node.attr("style").unwrap_or_default();
                        let child_color = extract_hex_color_from_style(child_style);
                        let effective_color = child_color.as_deref().or(parent_color);

                        runs.extend(extract_runs_from_element(
                            child_ref,
                            is_bold,
                            is_italic,
                            effective_color,
                            font_size,
                        ));
                    }
                }
            }

            runs
        }

        let mut pages: Vec<scraper::ElementRef> = parsed_doc.select(&page_sel).collect();
        // Fallback: if no div.page, parse root
        let root_ref = parsed_doc.root_element();
        let dummy_pages = vec![root_ref];
        if pages.is_empty() {
            pages = dummy_pages;
        }

        for page in pages {
            for block in page.select(&block_sel) {
                // Ensure we only process direct/top block elements of this page
                let parent = block.parent().and_then(scraper::ElementRef::wrap);
                if let Some(p) = parent {
                    let p_name = p.value().name();
                    if p_name != "div" && p_name != "body" && p_name != "html" {
                        // Skip nested elements (like tr inside table, p inside td)
                        continue;
                    }
                }

                let tag_name = block.value().name();
                let inline_style = block.value().attr("style").unwrap_or_default();
                let inline_color = extract_hex_color_from_style(inline_style);

                match tag_name {
                    "h1" => {
                        let color = inline_color.unwrap_or_else(|| "1E293B".to_string());
                        let runs = extract_runs_from_element(block, true, false, Some(&color), 44);
                        let mut p = Paragraph::new().align(AlignmentType::Center);
                        for r in runs {
                            p = p.add_run(r);
                        }
                        docx = docx.add_paragraph(p);
                    }
                    "h2" => {
                        let color = inline_color.unwrap_or_else(|| "2563EB".to_string());
                        // Blue section headings
                        let effective_color = if color == "000000" || color.is_empty() {
                            "2563EB".to_string()
                        } else {
                            color
                        };
                        let runs = extract_runs_from_element(
                            block,
                            true,
                            false,
                            Some(&effective_color),
                            30,
                        );
                        let mut p = Paragraph::new();
                        for r in runs {
                            p = p.add_run(r);
                        }
                        docx = docx.add_paragraph(p);
                    }
                    "h3" | "h4" => {
                        let color = inline_color.unwrap_or_else(|| "1E293B".to_string());
                        let runs = extract_runs_from_element(block, true, false, Some(&color), 24);
                        let mut p = Paragraph::new();
                        for r in runs {
                            p = p.add_run(r);
                        }
                        docx = docx.add_paragraph(p);
                    }
                    "h5" | "h6" => {
                        let color = inline_color.unwrap_or_else(|| "1E293B".to_string());
                        let runs = extract_runs_from_element(block, true, false, Some(&color), 22);
                        let mut p = Paragraph::new();
                        for r in runs {
                            p = p.add_run(r);
                        }
                        docx = docx.add_paragraph(p);
                    }
                    "p" => {
                        let color = inline_color.unwrap_or_else(|| "334155".to_string());
                        let runs = extract_runs_from_element(block, false, false, Some(&color), 22);
                        if !runs.is_empty() {
                            let mut p = Paragraph::new();
                            for r in runs {
                                p = p.add_run(r);
                            }
                            docx = docx.add_paragraph(p);
                        }
                    }
                    "img" => {
                        if let Some(src) = block.value().attr("src") {
                            if let Some((_, bytes)) = decode_data_uri(src) {
                                if let Ok(img) = image::load_from_memory(&bytes) {
                                    let width_px = img.width() as f64;
                                    let height_px = img.height() as f64;
                                    let scale = 914_400.0 / 150.0;
                                    let mut width_emu = (width_px * scale) as u32;
                                    let mut height_emu = (height_px * scale) as u32;

                                    if width_emu > MAX_DOCX_PAGE_WIDTH_EMUS {
                                        let ratio =
                                            MAX_DOCX_PAGE_WIDTH_EMUS as f64 / width_emu as f64;
                                        width_emu = MAX_DOCX_PAGE_WIDTH_EMUS;
                                        height_emu = (height_emu as f64 * ratio) as u32;
                                    }
                                    use docx_rs::Pic;
                                    let pic = Pic::new(&bytes).size(width_emu, height_emu);
                                    let pic_run = Run::new().add_image(pic);
                                    let pic_para = Paragraph::new()
                                        .align(AlignmentType::Center)
                                        .add_run(pic_run);
                                    docx = docx.add_paragraph(pic_para);
                                }
                            }
                        }
                    }
                    "table" => {
                        let mut table_rows: Vec<TableRow> = Vec::new();
                        let mut row_idx = 0;

                        for tr in block.select(&tr_sel) {
                            let mut row_cells: Vec<TableCell> = Vec::new();
                            let is_first_row = row_idx == 0;

                            for cell_node in tr.select(&cell_sel) {
                                let tag = cell_node.value().name();
                                let is_th = tag == "th" || is_first_row;
                                let cell_style =
                                    cell_node.value().attr("style").unwrap_or_default();
                                let cell_color = extract_hex_color_from_style(cell_style);

                                let mut cell = TableCell::new();
                                if is_th {
                                    cell = cell.shading(Shading::new().fill("1E293B"));
                                } else if row_idx % 2 == 1 {
                                    cell = cell.shading(Shading::new().fill("F8FAFC"));
                                } else {
                                    cell = cell.shading(Shading::new().fill("FFFFFF"));
                                }

                                let text_color = if is_th {
                                    "FFFFFF"
                                } else if let Some(ref c) = cell_color {
                                    c.as_str()
                                } else {
                                    "334155"
                                };

                                let font_size = if is_th { 20 } else { 18 };
                                let runs = extract_runs_from_element(
                                    cell_node,
                                    is_th,
                                    false,
                                    Some(text_color),
                                    font_size,
                                );

                                let mut p = Paragraph::new();
                                for r in runs {
                                    p = p.add_run(r);
                                }
                                cell = cell.add_paragraph(p);
                                row_cells.push(cell);
                            }

                            if !row_cells.is_empty() {
                                table_rows.push(TableRow::new(row_cells));
                                row_idx += 1;
                            }
                        }

                        if !table_rows.is_empty() {
                            let borders = TableBorders::new()
                                .set(
                                    TableBorder::new(TableBorderPosition::Top)
                                        .color("CBD5E1")
                                        .size(4)
                                        .border_type(BorderType::Single),
                                )
                                .set(
                                    TableBorder::new(TableBorderPosition::Bottom)
                                        .color("CBD5E1")
                                        .size(4)
                                        .border_type(BorderType::Single),
                                )
                                .set(
                                    TableBorder::new(TableBorderPosition::Left)
                                        .color("CBD5E1")
                                        .size(4)
                                        .border_type(BorderType::Single),
                                )
                                .set(
                                    TableBorder::new(TableBorderPosition::Right)
                                        .color("CBD5E1")
                                        .size(4)
                                        .border_type(BorderType::Single),
                                )
                                .set(
                                    TableBorder::new(TableBorderPosition::InsideH)
                                        .color("CBD5E1")
                                        .size(4)
                                        .border_type(BorderType::Single),
                                )
                                .set(
                                    TableBorder::new(TableBorderPosition::InsideV)
                                        .color("CBD5E1")
                                        .size(4)
                                        .border_type(BorderType::Single),
                                );

                            let table = Table::new(table_rows)
                                .set_borders(borders)
                                .layout(docx_rs::TableLayoutType::Fixed)
                                .margins(TableCellMargins::new().margin(100, 150, 100, 150));
                            docx = docx.add_table(table);
                        }
                    }
                    _ => {}
                }
            }
        }

        let file = std::fs::File::create(&self.output_path)
            .map_err(|e| PdfError::Other(format!("Failed to create DOCX file: {e}")))?;
        docx.build()
            .pack(file)
            .map_err(|e| PdfError::Other(format!("Failed to pack DOCX file: {e}")))?;

        Ok(())
    }
}

pub struct PdfToXlsxOperation {
    pub output_path: std::path::PathBuf,
}

impl PdfToXlsxOperation {
    pub fn new(output_path: std::path::PathBuf) -> Self {
        Self { output_path }
    }
}

#[cfg(feature = "office")]
impl PdfOperation for PdfToXlsxOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        // Run PdfToHtmlOperation as Universal Intermediate Representation (IR)
        let html_op = PdfToHtmlOperation::new();
        html_op.execute(document)?;
        let html = {
            let guard = html_op.extracted_html.lock().unwrap();
            guard.clone().unwrap_or_default()
        };

        let lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document must be an LopdfDocument".to_string())
            })?;

        let mut workbook = Workbook::new();
        let worksheet = workbook.add_worksheet();

        let header_format = Format::new()
            .set_bold()
            .set_background_color(Color::RGB(0x1E293B))
            .set_font_color(Color::RGB(0xFFFFFF))
            .set_border(FormatBorder::Thin);

        let data_format = Format::new().set_border(FormatBorder::Thin);

        let mut current_row: u32 = 0;
        let mut table_count = 0;

        let parsed_doc = scraper::Html::parse_document(&html);
        let table_sel = scraper::Selector::parse("table").unwrap();
        let tr_sel = scraper::Selector::parse("tr").unwrap();
        let cell_sel = scraper::Selector::parse("th, td").unwrap();
        let strong_sel = scraper::Selector::parse("strong, b").unwrap();

        for table in parsed_doc.select(&table_sel) {
            let mut is_first_row = true;
            for tr in table.select(&tr_sel) {
                let mut row_cells: Vec<(String, bool)> = Vec::new();

                for cell in tr.select(&cell_sel) {
                    let is_th = cell.value().name() == "th"
                        || is_first_row
                        || cell.select(&strong_sel).next().is_some();
                    let text: Vec<&str> = cell
                        .text()
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                        .collect();
                    let cell_str = text.join(" ");
                    row_cells.push((cell_str, is_th));
                }

                // Strip trailing empty cells
                while let Some(last) = row_cells.last() {
                    if last.0.is_empty() {
                        row_cells.pop();
                    } else {
                        break;
                    }
                }

                if !row_cells.is_empty() {
                    for (col_idx, (text, is_th)) in row_cells.iter().enumerate() {
                        let col = col_idx as u16;
                        if *is_th {
                            worksheet
                                .write_string_with_format(current_row, col, text, &header_format)
                                .map_err(|e| {
                                    PdfError::Other(format!("Failed to write XLSX header: {e}"))
                                })?;
                        } else if let Ok(num) = text.parse::<f64>() {
                            worksheet
                                .write_number_with_format(current_row, col, num, &data_format)
                                .map_err(|e| {
                                    PdfError::Other(format!("Failed to write XLSX cell: {e}"))
                                })?;
                        } else {
                            worksheet
                                .write_string_with_format(current_row, col, text, &data_format)
                                .map_err(|e| {
                                    PdfError::Other(format!("Failed to write XLSX cell: {e}"))
                                })?;
                        }
                    }
                    current_row += 1;
                    table_count += 1;
                    is_first_row = false;
                }
            }

            if table_count > 0 {
                current_row += 1; // blank line between tables
            }
        }

        // Graceful fallback if PDF had no structured HTML tables
        if table_count == 0 {
            let inner = &mut lopdf_doc.inner;
            let mut all_pages: Vec<u32> = inner.get_pages().keys().copied().collect();
            all_pages.sort_unstable();

            let ws_regex = regex::Regex::new(r"\s{3,}").unwrap();

            for page_id in all_pages {
                match inner.extract_text(&[page_id]) {
                    Ok(text) => {
                        for line in text.lines() {
                            let line_trimmed = line.trim();
                            if line_trimmed.is_empty() {
                                continue;
                            }

                            let cols: Vec<&str> = ws_regex.split(line_trimmed).collect();
                            for (col_idx, val) in cols.iter().enumerate() {
                                worksheet
                                    .write_string(current_row, col_idx as u16, *val)
                                    .map_err(|e| {
                                        PdfError::Other(format!(
                                            "Failed to write fallback XLSX cell: {e}"
                                        ))
                                    })?;
                            }
                            current_row += 1;
                        }
                    }
                    Err(e) => {
                        return Err(PdfError::Other(format!(
                            "Failed to extract fallback text from page {page_id}: {e}"
                        )));
                    }
                }
            }
        }

        workbook
            .save(&self.output_path)
            .map_err(|e| PdfError::Other(format!("Failed to save XLSX: {e}")))?;

        Ok(())
    }
}

#[cfg(not(feature = "office"))]
impl PdfOperation for PdfToXlsxOperation {
    fn execute(&self, _document: &mut dyn PdfDocument) -> OperationResult<()> {
        Err(PdfError::UnsupportedOperation(
            "Office Excel export is not enabled in this build".to_string(),
        ))
    }
}

pub struct PdfToPptxOperation {
    pub output_path: std::path::PathBuf,
}

impl PdfToPptxOperation {
    pub fn new(output_path: std::path::PathBuf) -> Self {
        Self { output_path }
    }
}

impl PdfOperation for PdfToPptxOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document must be an LopdfDocument".to_string())
            })?;

        let inner = &mut lopdf_doc.inner;
        let mut all_pages: Vec<u32> = inner.get_pages().keys().copied().collect();
        all_pages.sort_unstable();

        let file = std::fs::File::create(&self.output_path)
            .map_err(|e| PdfError::Other(format!("Failed to create PPTX file: {}", e)))?;
        let mut zip = ZipWriter::new(file);

        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(0o755);

        let mut slide_ids = String::new();
        let mut slide_relationships = String::new();
        let mut slide_content_types = String::new();
        for (i, page_id) in all_pages.iter().enumerate() {
            slide_ids.push_str(&format!(
                r#"<p:sldId id="{}" r:id="rId{}"/>"#,
                256 + i,
                i + 1
            ));
            slide_relationships.push_str(&format!(r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide{}.xml"/>"#, i + 1, i + 1));
            slide_content_types.push_str(&format!(r#"<Override PartName="/ppt/slides/slide{}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>"#, i + 1));
            let slide_name = format!("ppt/slides/slide{}.xml", i + 1);
            zip.start_file(&slide_name, options)
                .map_err(|e| PdfError::Other(format!("Failed to start ZIP file: {}", e)))?;

            let text = inner.extract_text(&[*page_id]).unwrap_or_default();
            let slide_xml = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
    <p:cSld>
        <p:spTree>
            <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
            <p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>
            <p:sp>
                <p:nvSpPr><p:cNvPr id="2" name="Page text"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr>
                <p:spPr><a:xfrm><a:off x="457200" y="457200"/><a:ext cx="8229600" cy="5943600"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr>
                <p:txBody>
                    <a:bodyPr/><a:lstStyle/>
                    <a:p>
                        <a:r>
                            <a:t>{}</a:t>
                        </a:r>
                    </a:p>
                </p:txBody>
            </p:sp>
        </p:spTree>
    </p:cSld>
</p:sld>"#,
                text.replace("&", "&amp;")
                    .replace("<", "&lt;")
                    .replace(">", "&gt;")
            );

            zip.write_all(slide_xml.as_bytes())
                .map_err(|e| PdfError::Other(format!("Failed to write slide XML: {}", e)))?;
        }

        zip.start_file("[Content_Types].xml", options)
            .map_err(|e| PdfError::Other(format!("Failed to start ZIP file: {}", e)))?;
        let content_types = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
    <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
    <Default Extension="xml" ContentType="application/xml"/>
    <Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>
    {slide_content_types}
</Types>"#
        );
        zip.write_all(content_types.as_bytes())
            .map_err(|e| PdfError::Other(format!("Failed to write content types: {}", e)))?;

        // OPC readers locate the presentation through the package relationship,
        // then locate each slide through presentation.xml's relationship IDs.
        let presentation = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<p:sldIdLst>{slide_ids}</p:sldIdLst><p:sldSz cx="9144000" cy="6858000"/><p:notesSz cx="6858000" cy="9144000"/>
</p:presentation>"#
        );
        let relationships = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{slide_relationships}</Relationships>"#
        );
        for (name, xml) in [
            (
                "_rels/.rels",
                r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/></Relationships>"#,
            ),
            ("ppt/presentation.xml", presentation.as_str()),
            ("ppt/_rels/presentation.xml.rels", relationships.as_str()),
        ] {
            zip.start_file(name, options)
                .map_err(|e| PdfError::Other(format!("Failed to start {name}: {e}")))?;
            zip.write_all(xml.as_bytes())
                .map_err(|e| PdfError::Other(format!("Failed to write {name}: {e}")))?;
        }

        zip.finish()
            .map_err(|e| PdfError::Other(format!("Failed to finish ZIP file: {}", e)))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{Dictionary, Document, Object};

    fn create_dummy_doc(pages: u32, content_str: Option<&str>) -> LopdfDocument {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let mut page_ids = vec![];

        for _ in 0..pages {
            let mut page_dict = Dictionary::new();
            page_dict.set("Type", Object::Name(b"Page".to_vec()));
            page_dict.set("Parent", Object::Reference(pages_id));

            let content = content_str.unwrap_or("BT /F1 12 Tf 0 0 Td (Test Content) Tj ET");
            let content_stream = lopdf::Stream::new(Dictionary::new(), content.as_bytes().to_vec());
            let content_id = doc.add_object(Object::Stream(content_stream));
            page_dict.set("Contents", Object::Reference(content_id));

            let mut resources_dict = Dictionary::new();
            let mut font_dict = Dictionary::new();
            let mut f1_dict = Dictionary::new();
            f1_dict.set("Type", Object::Name(b"Font".to_vec()));
            f1_dict.set("Subtype", Object::Name(b"Type1".to_vec()));
            f1_dict.set("BaseFont", Object::Name(b"Helvetica".to_vec()));
            let f1_id = doc.add_object(Object::Dictionary(f1_dict));
            font_dict.set("F1", Object::Reference(f1_id));
            resources_dict.set("Font", Object::Dictionary(font_dict));

            page_dict.set("Resources", Object::Dictionary(resources_dict));

            let page_id = doc.add_object(page_dict);
            page_ids.push(Object::Reference(page_id));
        }

        let mut pages_dict = Dictionary::new();
        pages_dict.set("Type", Object::Name(b"Pages".to_vec()));
        pages_dict.set("Count", Object::Integer(pages as i64));
        pages_dict.set("Kids", Object::Array(page_ids));

        doc.objects.insert(pages_id, Object::Dictionary(pages_dict));
        doc.trailer
            .set("Root", Object::Dictionary(Dictionary::new()));

        let mut catalog = Dictionary::new();
        catalog.set("Type", Object::Name(b"Catalog".to_vec()));
        catalog.set("Pages", Object::Reference(pages_id));
        let catalog_id = doc.add_object(catalog);
        doc.trailer.set("Root", Object::Reference(catalog_id));

        let mut bytes = Vec::new();
        doc.save_to(&mut bytes).unwrap();
        LopdfDocument {
            inner: doc,
            original_bytes: Some(bytes),
            source: None,
        }
    }

    #[test]
    fn test_css_preset_resolution() {
        let css = resolve_css(Some("elegant"), None);
        assert!(css.contains("Georgia"));
        assert!(css.contains("margin: 25mm"));

        let css2 = resolve_css(Some("github"), None);
        assert!(css2.contains("-apple-system"));
        assert!(css2.contains("margin: 20mm"));

        let css3 = resolve_css(None, None);
        assert!(css3.contains("-apple-system"));
    }

    #[test]
    fn test_custom_css_concatenation() {
        let css = resolve_css(Some("minimal"), Some("body { font-size: 20px; }"));
        assert!(css.contains("margin: 18mm"));
        assert!(css.contains("/* Custom CSS */"));
        assert!(css.contains("body { font-size: 20px; }"));
    }

    #[test]
    fn test_css_orientation_resolution() {
        let css_landscape =
            resolve_css_with_options(Some("github"), None, Some("A4"), Some("landscape"));
        assert!(css_landscape.contains("@page { size: A4 landscape; }"));

        let css_portrait =
            resolve_css_with_options(Some("github"), None, Some("Letter"), Some("portrait"));
        assert!(css_portrait.contains("@page { size: Letter portrait; }"));

        let css_none = resolve_css_with_options(Some("github"), None, Some("A4"), None);
        assert!(!css_none.contains("@page { size: A4 landscape; }"));
        assert!(!css_none.contains("@page { size: A4 portrait; }"));
    }

    #[test]
    fn test_inject_css_into_html() {
        let html = "<!DOCTYPE html><html><head><title>Test</title></head><body><h1>Hello</h1></body></html>";
        let css = "body { color: red; }";
        let injected = inject_css_into_html(html, css);

        assert!(
            injected
                .contains("<style id=\"paperpilot-injected-css\">\nbody { color: red; }\n</style>")
        );
        assert!(injected.contains("</head>"));

        let html_no_head = "<body><h1>Hello</h1></body>";
        let injected_no_head = inject_css_into_html(html_no_head, css);
        assert!(
            injected_no_head
                .starts_with("<!DOCTYPE html><html><head><style id=\"paperpilot-injected-css\">")
        );
        assert!(injected_no_head.contains("<body><body><h1>Hello</h1></body></body></html>"));
    }

    #[test]
    fn test_pdf_to_html() {
        let mut doc = create_dummy_doc(2, None);
        let op = PdfToHtmlOperation::new();
        assert!(op.execute(&mut doc).is_ok());

        let text = op.extracted_html.lock().unwrap();
        assert!(text.is_some());
        let extracted = text.as_ref().unwrap();
        assert!(extracted.contains("<!DOCTYPE html>"));
        assert!(extracted.contains("<div class=\"page\" id=\"page-1\" data-page=\"1\">"));
        assert!(!extracted.contains("<h2>Page 1</h2>"));
    }

    #[test]
    fn test_cleanup_trailing_empty_table_cells() {
        let input = "<table><tr><td>Item</td><td>Qty</td><td></td><td>   </td></tr></table>";
        let cleaned = cleanup_trailing_empty_table_cells(input);
        assert_eq!(cleaned, "<table><tr><td>Item</td><td>Qty</td></tr></table>");
    }

    #[test]
    fn test_apply_span_colors_to_html() {
        let html = "<h1>INVOICE</h1><p>Date</p>";
        let spans = vec![pdf_oxide::layout::TextSpan {
            text: "INVOICE".to_string(),
            color: pdf_oxide::layout::Color {
                r: 0.11764706,
                g: 0.22745098,
                b: 0.5411765,
            },
            ..Default::default()
        }];
        let colored = apply_span_colors_to_html(html, &spans);
        assert!(colored.contains("<h1 style=\"color: #1E3A8A;\">INVOICE</h1>"));
    }

    #[test]
    fn test_convert_invoice_fixture_to_html() {
        let input_path = std::path::Path::new(
            "/home/krushna/Project/PaperPilot/ManaulTestingFixtures/pdf_to_html/Input/invoice_template_converted.pdf",
        );
        let alt_path = std::path::Path::new(
            "/home/krushna/Project/ManaulTestingFixtures/pdf_to_html/Input/invoice_template_converted.pdf",
        );
        let path = if input_path.exists() {
            input_path
        } else {
            alt_path
        };

        let output_path = if input_path.exists() {
            "/home/krushna/Project/PaperPilot/ManaulTestingFixtures/pdf_to_html/Output/invoice_template_converted.html"
        } else {
            "/home/krushna/Project/ManaulTestingFixtures/pdf_to_html/Output/invoice_template_converted.html"
        };
        if let Ok(mut doc) = LopdfDocument::load(path) {
            let op = PdfToHtmlOperation::new();
            assert!(op.execute(&mut doc).is_ok());
            let html = op
                .extracted_html
                .lock()
                .unwrap()
                .clone()
                .unwrap_or_default();
            let _ = std::fs::write(output_path, &html);

            // Assertions
            assert!(!html.contains("<h2>Page 1</h2>"));
            assert!(html.contains("<div class=\"page\" id=\"page-1\" data-page=\"1\">"));
            assert!(html.contains("border-collapse: collapse"));
            assert!(html.contains("border: 1px solid #cbd5e1"));
            assert!(html.contains("padding: 10px 14px"));
            assert!(html.contains("#1E3A8A") || html.contains("#1e3a8a"));
            assert!(!html.contains("<td></td>"));
        }
    }

    #[test]
    fn test_pdf_to_markdown() {
        let mut doc = create_dummy_doc(2, None);
        let op = PdfToMarkdownOperation::new();
        assert!(op.execute(&mut doc).is_ok());

        let text = op.extracted_markdown.lock().unwrap();
        assert!(text.is_some());
        let extracted = text.as_ref().unwrap();
        assert!(extracted.contains("# Page 1"));
    }

    #[test]
    fn test_pdf_to_markdown_structured_elements() {
        let content = "BT /F1 18 Tf 0 100 Td (1 Introduction) Tj ET BT /F1 12 Tf 0 60 Td (This is an introduction paragraph.) Tj 0 -20 Td (• Feature A) Tj 0 -20 Td (• Feature B) Tj ET";
        let mut doc = create_dummy_doc(1, Some(content));
        let op = PdfToMarkdownOperation::new();
        assert!(op.execute(&mut doc).is_ok());

        let text = op.extracted_markdown.lock().unwrap();
        assert!(text.is_some());
        let extracted = text.as_ref().unwrap();
        assert!(extracted.contains("# Page 1"));
        assert!(extracted.contains("# 1 Introduction"), "extracted was:\n{extracted}");
        assert!(extracted.contains("- Feature A"));
        assert!(extracted.contains("- Feature B"));
    }

    #[test]
    fn test_pdf_to_markdown_pages_selection() {
        let mut doc = create_dummy_doc(3, None);
        let op = PdfToMarkdownOperation::new().with_pages("2");
        assert!(op.execute(&mut doc).is_ok());

        let text = op.extracted_markdown.lock().unwrap();
        let extracted = text.as_ref().unwrap();
        assert!(!extracted.contains("# Page 1"), "should not contain Page 1: {extracted}");
        assert!(extracted.contains("# Page 2"), "should contain Page 2: {extracted}");
        assert!(!extracted.contains("# Page 3"), "should not contain Page 3: {extracted}");
    }

    #[test]
    fn test_pdf_to_markdown_pages_range_and_list() {
        let mut doc = create_dummy_doc(4, None);
        let op = PdfToMarkdownOperation::new().with_pages("1-2,4");
        assert!(op.execute(&mut doc).is_ok());

        let text = op.extracted_markdown.lock().unwrap();
        let extracted = text.as_ref().unwrap();
        assert!(extracted.contains("# Page 1"));
        assert!(extracted.contains("# Page 2"));
        assert!(!extracted.contains("# Page 3"));
        assert!(extracted.contains("# Page 4"));
    }

    #[test]
    fn test_pdf_to_markdown_pages_invalid_returns_err() {
        let mut doc = create_dummy_doc(2, None);
        let op = PdfToMarkdownOperation::new().with_pages("0");
        assert!(op.execute(&mut doc).is_err());

        let op_oob = PdfToMarkdownOperation::new().with_pages("5");
        assert!(op_oob.execute(&mut doc).is_err());

        let op_bad = PdfToMarkdownOperation::new().with_pages("abc");
        assert!(op_bad.execute(&mut doc).is_err());
    }

    #[test]
    fn test_pdf_to_llm_export() {
        let mut doc = create_dummy_doc(1, None);
        let op = PdfToLlmExportOperation::new();
        assert!(op.execute(&mut doc).is_ok());

        let text = op.extracted_markdown.lock().unwrap();
        assert!(text.is_some());
        let extracted = text.as_ref().unwrap();
        assert!(extracted.contains("## Page 1"));

        let meta = op.metadata.lock().unwrap();
        assert!(meta.is_some());
        let extracted_meta = meta.as_ref().unwrap();
        assert_eq!(extracted_meta.total_pages, 1);
        assert_eq!(extracted_meta.pages.len(), 1);
    }

    #[test]
    fn test_pdf_to_llm_export_structured_elements() {
        let content = "BT /F1 12 Tf 0 0 Td (1.1 Overview) Tj 0 -15 Td (1. First step) Tj 0 -15 Td (2. Second step) Tj ET";
        let mut doc = create_dummy_doc(1, Some(content));
        let op = PdfToLlmExportOperation::new();
        assert!(op.execute(&mut doc).is_ok());

        let text = op.extracted_markdown.lock().unwrap();
        assert!(text.is_some());
        let extracted = text.as_ref().unwrap();
        assert!(extracted.contains("## Page 1"));
        assert!(extracted.contains("## 1.1 Overview"));
        assert!(extracted.contains("1. First step"));
        assert!(extracted.contains("1. Second step") || extracted.contains("2. Second step"));
    }

    #[test]
    fn test_pdf_to_json() {
        let mut doc = create_dummy_doc(1, None);
        let op = PdfToJsonOperation::new("test_doc.pdf".to_string());
        assert!(op.execute(&mut doc).is_ok());

        let text = op.extracted_json.lock().unwrap();
        assert!(text.is_some());
        let extracted = text.as_ref().unwrap();
        assert!(extracted.contains("\"document_name\": \"test_doc.pdf\""));
    }

    #[test]
    fn test_pdf_to_docx_with_images() {
        use crate::document::LopdfDocument;
        let fixture_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join("Get_Started_With_Smallpdf.pdf");

        if !fixture_path.exists() {
            return;
        }

        let mut doc = LopdfDocument::load(&fixture_path).unwrap();

        let dir = tempfile::tempdir().unwrap();
        let out_path = dir.path().join("output.docx");

        let op = PdfToDocxOperation::new(out_path.clone());
        assert!(op.execute(&mut doc).is_ok());
        assert!(out_path.exists());

        let file = std::fs::File::open(&out_path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let mut image_count = 0;
        for i in 0..archive.len() {
            let file = archive.by_index(i).unwrap();
            let name = file
                .name()
                .map_or_else(|_| String::new(), |n| n.to_string());
            println!("DOCX File: {}", name);
        }
        for i in 0..archive.len() {
            let file = archive.by_index(i).unwrap();
            let name = file
                .name()
                .map_or_else(|_| String::new(), |n| n.to_string());
            if name.starts_with("word/media/")
                && (name.ends_with(".png") || name.ends_with(".jpeg"))
            {
                image_count += 1;
                assert!(file.size() > 0);
            }
        }
        assert!(image_count > 0, "No images found in generated DOCX");
    }

    #[test]
    fn test_pdf_to_docx() {
        let mut doc = create_dummy_doc(1, None);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out_test.docx");

        let op = PdfToDocxOperation::new(path.clone());
        assert!(op.execute(&mut doc).is_ok());

        assert!(path.exists());
        assert!(path.metadata().unwrap().len() > 0);
    }

    #[test]
    fn test_sanitize_font_name() {
        assert_eq!(
            super::sanitize_font_name("JFGNNE+SourceSansPro-Bold"),
            "Source Sans Pro"
        );
        assert_eq!(super::sanitize_font_name("Arial-Italic"), "Arial");
        assert_eq!(
            super::sanitize_font_name("TimesNewRoman,Bold"),
            "Times New Roman"
        );
        assert_eq!(super::sanitize_font_name("F1"), "Arial");
        assert_eq!(super::sanitize_font_name("OpenSans"), "Open Sans");
    }

    #[test]
    fn test_pdf_to_xlsx() {
        let mut doc = create_dummy_doc(1, None);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out_test.xlsx");

        let op = PdfToXlsxOperation::new(path.clone());
        assert!(op.execute(&mut doc).is_ok());

        assert!(path.exists());
        assert!(path.metadata().unwrap().len() > 0);
    }

    #[test]
    fn test_pdf_to_xlsx_table_extraction() {
        let md = "# Report\n\n| Col A | Col B |\n| --- | --- |\n| 10 | hello |\n| 20 | world |\n";
        let dir = tempfile::tempdir().unwrap();
        let pdf_path = dir.path().join("table_sample.pdf");
        let xlsx_path = dir.path().join("table_sample.xlsx");

        let md_op = MarkdownToPdfOperation::new(
            md.to_string(),
            pdf_path.clone(),
            HtmlToPdfOptions::default(),
        );
        md_op.render().unwrap();

        let mut doc = LopdfDocument::load(&pdf_path).unwrap();
        let xlsx_op = PdfToXlsxOperation::new(xlsx_path.clone());
        assert!(xlsx_op.execute(&mut doc).is_ok());
        assert!(xlsx_path.exists());

        // Validate sheet content with calamine
        #[cfg(feature = "office")]
        {
            use calamine::{Data, Reader, Xlsx, open_workbook};
            let mut excel: Xlsx<_> = open_workbook(&xlsx_path).unwrap();
            let sheet = excel.worksheet_range("Sheet1").unwrap();
            assert_eq!(
                sheet.get_value((0, 0)),
                Some(&Data::String("Col A".to_string()))
            );
            assert_eq!(
                sheet.get_value((0, 1)),
                Some(&Data::String("Col B".to_string()))
            );
            assert_eq!(sheet.get_value((1, 0)), Some(&Data::Float(10.0)));
            assert_eq!(
                sheet.get_value((1, 1)),
                Some(&Data::String("hello".to_string()))
            );
        }
    }

    #[test]
    fn test_pdf_to_pptx() {
        let mut doc = create_dummy_doc(1, None);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out_test.pptx");

        let op = PdfToPptxOperation::new(path.clone());
        assert!(op.execute(&mut doc).is_ok());

        assert!(path.exists());
        assert!(path.metadata().unwrap().len() > 0);
        let mut package = zip::ZipArchive::new(std::fs::File::open(&path).unwrap()).unwrap();
        for part in [
            "_rels/.rels",
            "ppt/presentation.xml",
            "ppt/_rels/presentation.xml.rels",
            "ppt/slides/slide1.xml",
        ] {
            assert!(package.by_name(part).is_ok(), "Missing OPC part: {part}");
        }
        #[cfg(feature = "office")]
        {
            let text_path = dir.path().join("presentation.txt");
            crate::operations::office::OfficeExtractTextOperation::execute(&path, &text_path)
                .unwrap();
            assert!(
                std::fs::read_to_string(text_path)
                    .unwrap()
                    .contains("Test Content")
            );
        }
    }

    #[test]
    fn test_excel_to_html_csv() {
        let dir = tempfile::tempdir().unwrap();
        let csv_path = dir.path().join("test.csv");
        let out_path = dir.path().join("out.pdf");
        std::fs::write(&csv_path, "Name,Age\nJohn,30\nJane,25").unwrap();

        let options = HtmlToPdfOptions {
            preset: None,
            custom_css: None,
            page_size: None,
            margin_mm: None,
            orientation: None,
        };

        let op = ExcelToStyledHtmlOperation::new(csv_path.clone(), out_path.clone(), options);
        assert!(op.render().is_ok());

        assert!(out_path.exists());
        assert!(out_path.metadata().unwrap().len() > 0);
        let pdf_bytes = std::fs::read(&out_path).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_excel_to_html_csv_auto_landscape() {
        let dir = tempfile::tempdir().unwrap();
        let csv_path = dir.path().join("wide_test.csv");
        let out_path = dir.path().join("wide_out.pdf");
        // 6 columns (> 5)
        std::fs::write(&csv_path, "C1,C2,C3,C4,C5,C6\n1,2,3,4,5,6").unwrap();

        let options = HtmlToPdfOptions {
            preset: None,
            custom_css: None,
            page_size: None,
            margin_mm: None,
            orientation: None,
        };

        let op = ExcelToStyledHtmlOperation::new(csv_path.clone(), out_path.clone(), options);
        assert!(op.render().is_ok());
        assert!(out_path.exists());
        assert!(out_path.metadata().unwrap().len() > 0);
    }

    #[test]
    fn test_html_to_pdf_with_base64_image() {
        let dir = tempfile::tempdir().unwrap();
        let out_path = dir.path().join("out_html_img.pdf");
        let options = HtmlToPdfOptions {
            preset: Some("minimal".to_string()),
            custom_css: None,
            page_size: None,
            margin_mm: None,
            orientation: None,
        };

        let html = r#"
            <html><body>
            <h1>Test HTML</h1>
            <img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==" width="50" height="50">
            </body></html>
        "#.to_string();

        let op = HtmlToPdfOperation::new(html, out_path.clone(), options);
        let res = op.render();

        assert!(res.is_ok());
        assert!(out_path.exists());
        assert!(out_path.metadata().unwrap().len() > 0);

        let pdf_bytes = std::fs::read(&out_path).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_md_to_pdf_with_base64_image() {
        let dir = tempfile::tempdir().unwrap();
        let md = "![Pixel](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==)".to_string();

        let out_path = dir.path().join("out_md_img.pdf");
        let options = HtmlToPdfOptions {
            preset: Some("github".to_string()),
            custom_css: None,
            page_size: None,
            margin_mm: None,
            orientation: None,
        };
        let op = MarkdownToPdfOperation::new(md, out_path.clone(), options);
        let res = op.render();
        assert!(res.is_ok());
        assert!(out_path.exists());

        let pdf_bytes = std::fs::read(&out_path).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_html_to_pdf_graceful_missing_image() {
        let dir = tempfile::tempdir().unwrap();
        let out_path = dir.path().join("out_html_missing_img.pdf");
        let options = HtmlToPdfOptions {
            preset: Some("minimal".to_string()),
            custom_css: None,
            page_size: None,
            margin_mm: None,
            orientation: None,
        };

        let html = r#"
            <html><body>
            <h1>Test Graceful HTML</h1>
            <img src="data:image/png;base64,INVALIDBASE64$$$" width="50">
            <img src="path/does/not/exist.png">
            </body></html>
        "#
        .to_string();

        let op = HtmlToPdfOperation::new(html, out_path.clone(), options);
        let res = op.render();

        assert!(res.is_ok());
        assert!(out_path.exists());
        assert!(out_path.metadata().unwrap().len() > 0);

        let pdf_bytes = std::fs::read(&out_path).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_html_to_pdf_operation_fulgur() {
        let dir = tempfile::tempdir().unwrap();
        let out_path = dir.path().join("out_fulgur.pdf");
        let options = HtmlToPdfOptions {
            preset: Some("minimal".to_string()),
            custom_css: None,
            page_size: None,
            margin_mm: None,
            orientation: None,
        };

        let html =
            "<html><body><h1>Test HTML</h1><p>Rendering via fulgur.</p></body></html>".to_string();
        let op = HtmlToPdfOperation::new(html, out_path.clone(), options);
        let res = op.render();

        assert!(res.is_ok());
        assert!(out_path.exists());
        assert!(out_path.metadata().unwrap().len() > 0);

        let pdf_bytes = std::fs::read(&out_path).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_markdown_to_pdf_operation_fulgur() {
        let dir = tempfile::tempdir().unwrap();

        let md = "# Test Markdown\n\nRendering via **fulgur**.".to_string();
        std::fs::write(dir.path().join("in.md"), md).unwrap();
        let out_path = dir.path().join("out_md_fulgur.pdf");
        let options = HtmlToPdfOptions {
            preset: Some("github".to_string()),
            custom_css: None,
            page_size: None,
            margin_mm: None,
            orientation: None,
        };
        let op = MarkdownToPdfOperation::new(
            dir.path().join("in.md").to_string_lossy().to_string(),
            out_path.clone(),
            options,
        );
        let res = op.render();
        assert!(res.is_ok());
        assert!(out_path.exists());

        let pdf_bytes = std::fs::read(&out_path).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_json_to_pdf_operation_text() {
        use crate::document::LopdfDocument;
        use paperpilot_core::traits::PdfOperation;
        let mut doc = LopdfDocument::new();
        let json = r#"{
            "document_name": "test.pdf",
            "pages": [
                {
                    "page_number": 1,
                    "text": "Hello World",
                    "char_count": 11,
                    "images": []
                }
            ]
        }"#;
        let op = super::JsonToPdfOperation::new(json.to_string());
        assert!(op.execute(&mut doc).is_ok());
        let mut bytes = Vec::new();
        doc.inner.save_to(&mut bytes).unwrap();
        assert!(!bytes.is_empty());
        assert!(bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_fidelity_round_trip() {
        use crate::document::LopdfDocument;
        use paperpilot_core::traits::PdfOperation;
        let mut doc = LopdfDocument::new();

        let initial_json = r#"{
            "document_name": "test_rt.pdf",
            "pages": [
                {
                    "page_number": 1,
                    "text": "Round trip testing",
                    "char_count": 18,
                    "images": []
                }
            ]
        }"#;

        let op_synth = super::JsonToPdfOperation::new(initial_json.to_string());
        assert!(op_synth.execute(&mut doc).is_ok());

        let op_extract = super::PdfToJsonOperation::new("extracted_rt.pdf".to_string());
        assert!(op_extract.execute(&mut doc).is_ok());

        let extracted_str = op_extract.extracted_json.lock().unwrap().clone().unwrap();
        let extracted: super::JsonDocument = serde_json::from_str(&extracted_str).unwrap();

        assert_eq!(extracted.pages.len(), 1);
        assert!(extracted.pages[0].text.contains("Round trip testing"));
    }

    #[test]
    fn test_json_to_pdf_operation_image() {
        use crate::document::LopdfDocument;
        use paperpilot_core::traits::PdfOperation;
        let mut doc = LopdfDocument::new();

        let b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
        let json = format!(
            r#"{{
            "document_name": "test.pdf",
            "pages": [
                {{
                    "page_number": 1,
                    "text": "Image test",
                    "char_count": 10,
                    "images": [
                        {{
                            "id": "img1",
                            "page_number": 1,
                            "format": "png",
                            "width": 1,
                            "height": 1,
                            "bbox": [10.0, 10.0, 100.0, 100.0],
                            "base64_data": "data:image/png;base64,{}"
                        }}
                    ]
                }}
            ]
        }}"#,
            b64
        );

        let op = super::JsonToPdfOperation::new(json);
        assert!(op.execute(&mut doc).is_ok());
        let mut bytes = Vec::new();
        doc.inner.save_to(&mut bytes).unwrap();
        assert!(!bytes.is_empty());
        assert!(bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_stitch_multipage_tables_with_repeated_header() {
        let p1 = "# Page 1\n\n| Name | Role | Score |\n| --- | --- | --- |\n| Alice | Eng | 95 |\n\n".to_string();
        let p2 = "| Name | Role | Score |\n| --- | --- | --- |\n| Bob | PM | 88 |\n\n".to_string();
        let merged = super::stitch_multipage_markdown_tables(&[p1, p2]);
        let expected = "# Page 1\n\n| Name | Role | Score |\n| --- | --- | --- |\n| Alice | Eng | 95 |\n| Bob | PM | 88 |\n";
        assert_eq!(merged, expected);
    }

    #[test]
    fn test_stitch_multipage_tables_without_repeated_header() {
        let p1 = "| Name | Role | Score |\n| --- | --- | --- |\n| Alice | Eng | 95 |\n\n".to_string();
        let p2 = "| Bob | PM | 88 |\n| Carol | QA | 92 |\n\n".to_string();
        let merged = super::stitch_multipage_markdown_tables(&[p1, p2]);
        let expected = "| Name | Role | Score |\n| --- | --- | --- |\n| Alice | Eng | 95 |\n| Bob | PM | 88 |\n| Carol | QA | 92 |\n";
        assert_eq!(merged, expected);
    }

    #[test]
    fn test_stitch_multipage_tables_different_cols_or_prose_not_merged() {
        // Different column count
        let p1 = "| A | B |\n| --- | --- |\n| 1 | 2 |\n\n".to_string();
        let p2 = "| X | Y | Z |\n| --- | --- | --- |\n| 3 | 4 | 5 |\n\n".to_string();
        let diff_cols = super::stitch_multipage_markdown_tables(&[p1.clone(), p2]);
        assert!(diff_cols.contains("| 1 | 2 |\n\n| X | Y | Z |"));

        // Intervening prose on page 2
        let p2_prose = "Some intervening paragraph.\n\n| A | B |\n| --- | --- |\n| 3 | 4 |\n\n".to_string();
        let with_prose = super::stitch_multipage_markdown_tables(&[p1, p2_prose]);
        assert!(with_prose.contains("Some intervening paragraph."));
        assert_eq!(with_prose.matches("| --- | --- |").count(), 2);
    }

    #[test]
    fn test_strip_arxiv_margin_stamps() {
        let input = "Abstract text.\n\narXiv:1810.04805v2 [cs.CL] 24 May 2019\n\n### 1 Introduction\nSee arXiv preprint arXiv:1808.04444 for details.\n";
        let out = super::strip_arxiv_margin_stamps(input);
        assert!(!out.contains("arXiv:1810.04805v2"));
        assert!(out.contains("### 1 Introduction"));
        assert!(out.contains("arXiv preprint arXiv:1808.04444"));
    }

    #[test]
    fn test_dehyphenate_markdown_skips_code_urls_and_compounds() {
        let input = concat!(
            "A new representa-\ntion from Rad-\nford gives a re-\nsult by apply-\ning BERT.\n",
            "Keep peer-reviewed, double-blind, pre-trained, fine-tuning, state-of-the-art, and https://example.com/foo-bar.\n",
            "Inline `auto-grad` stays intact.\n",
            "```\nkeep-\nthis-code\n```\n"
        );
        let out = super::dehyphenate_markdown(input);
        assert!(out.contains("representation"));
        assert!(out.contains("Radford"));
        assert!(out.contains("result"));
        assert!(out.contains("applying"));
        assert!(out.contains("peer-reviewed"));
        assert!(out.contains("double-blind"));
        assert!(out.contains("pre-trained"));
        assert!(out.contains("fine-tuning"));
        assert!(out.contains("state-of-the-art"));
        assert!(out.contains("https://example.com/foo-bar"));
        assert!(out.contains("`auto-grad`"));
        assert!(out.contains("keep-\nthis-code"));
    }

    #[test]
    fn test_normalize_page1_title_block() {
        let input = "### BERT: Pre-training\n\n#### Jacob Devlin\n\n**of** **Deep**\n\n### Language Understanding\n\n#### Ming-Wei Chang\n\n#### Abstract\n\nBody.";
        let out = super::normalize_page1_title_block(input);
        assert!(out.starts_with("### BERT: Pre-training of Deep Language Understanding\n\n"));
        assert!(out.contains("#### Jacob Devlin"));
        assert!(out.contains("#### Ming-Wei Chang"));
    }

    #[test]
    fn test_bert_fixture_pdf_to_markdown() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/bert/1810.04805.pdf");
        let bytes = std::fs::read(&fixture).unwrap();
        let inner = lopdf::Document::load_mem(&bytes).unwrap();
        let mut doc = crate::document::LopdfDocument {
            inner,
            original_bytes: Some(bytes),
            source: None,
        };
        let op = PdfToMarkdownOperation::new();
        op.execute(&mut doc).unwrap();
        let md = op.extracted_markdown.lock().unwrap().clone().unwrap();
        assert!(!md.contains("arXiv:1810.04805v2"), "arXiv margin stamp leaked");
        assert!(!md.contains("representa-tion"), "soft hyphen leaked");
        assert!(!md.contains("Rad-ford"), "soft hyphen leaked");
        assert!(!md.contains("apply-ing"), "soft hyphen leaked");
        assert!(md.contains("BERT: Pre-training of Deep Language Understanding"));
    }
}
