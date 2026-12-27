#![allow(clippy::unnecessary_cast)]
#![allow(clippy::collapsible_if)]
#![allow(clippy::redundant_closure)]
use crate::document::LopdfDocument;
use image;
use lopdf::dictionary;
use paperpilot_core::error::OperationResult;
use paperpilot_core::traits::{PdfDocument, PdfOperation};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
pub struct OcrOptions {
    pub language: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OcrBoundingBox {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OcrWord {
    pub text: String,
    pub frame: OcrBoundingBox,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct OcrResult {
    pub words: Vec<OcrWord>,
}

pub trait OcrBackend: Send + Sync {
    fn name(&self) -> &str;
    fn recognize_image(&self, image_bytes: &[u8], options: &OcrOptions) -> OperationResult<OcrResult>;
}

/// Parse `OcrOptions::language` into normalized, deduplicated script/language codes.
pub fn parse_language_list(language: Option<&str>) -> Vec<String> {
    let Some(raw) = language else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for token in raw.split(['+', ',']) {
        let normalized = token.trim().to_ascii_lowercase();
        if !normalized.is_empty() && normalized != "auto" && !result.contains(&normalized) {
            result.push(normalized);
        }
    }
    result
}

/// Discover installed script-specific recognition models (`rec_<lang>.rten` or `rec_<lang>.onnx`
/// with a matching `dict_<lang>.txt` or `ppocr_keys_<lang>.txt`) in a single directory.
pub fn discover_installed_scripts_in_dir(dir: &std::path::Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut scripts = std::collections::BTreeSet::new();
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        let lang = name
            .strip_prefix("rec_")
            .and_then(|rest| rest.strip_suffix(".rten").or_else(|| rest.strip_suffix(".onnx")));
        if let Some(lang) = lang {
            let normalized = lang.trim().to_ascii_lowercase();
            if normalized.is_empty() {
                continue;
            }
            let has_dict = dir.join(format!("dict_{normalized}.txt")).exists()
                || dir.join(format!("ppocr_keys_{normalized}.txt")).exists();
            if has_dict {
                scripts.insert(normalized);
            }
        }
    }
    scripts.into_iter().collect()
}

/// Discover all installed script-specific recognition models across the OCR model search paths.
pub fn discover_installed_scripts() -> Vec<String> {
    let mut scripts = std::collections::BTreeSet::new();
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = std::env::var("PAPERPILOT_OCR_MODELS_DIR") {
        dirs.push(PathBuf::from(dir));
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        let base = PathBuf::from(xdg).join("paperpilot");
        dirs.push(base.join("models/ocr"));
        dirs.push(base.join("ocr_models"));
    } else if let Some(home) = std::env::var_os("HOME") {
        let base = PathBuf::from(home).join(".local/share/paperpilot");
        dirs.push(base.join("models/ocr"));
        dirs.push(base.join("ocr_models"));
    }
    for rel in [
        "models/ocr",
        "models/ocr/ppocrv4",
        "models/ocr/ppocrv6",
        "../models/ocr",
        "../models/ocr/ppocrv4",
        "../../models/ocr",
        "../../models/ocr/ppocrv4",
        "../../../models/ocr",
        "../../../models/ocr/ppocrv4",
    ] {
        dirs.push(PathBuf::from(rel));
    }
    for dir in dirs {
        for script in discover_installed_scripts_in_dir(&dir) {
            scripts.insert(script);
        }
    }
    scripts.into_iter().collect()
}

/// Resolve recognition model and dictionary paths for an optional language/script code,
/// falling back to the default `rec` and `dict` models when script-specific files are absent.
pub fn resolve_script_models_with<F>(
    lang: Option<&str>,
    mut lookup: F,
) -> OperationResult<(PathBuf, PathBuf)>
where
    F: FnMut(&str) -> Option<PathBuf>,
{
    let rec_path = lang
        .and_then(|l| {
            let rten = format!("rec_{l}.rten");
            let onnx = format!("rec_{l}.onnx");
            lookup(&rten).or_else(|| lookup(&onnx))
        })
        .or_else(|| lookup("rec.rten").or_else(|| lookup("rec.onnx")));

    let dict_path = lang
        .and_then(|l| {
            let dict = format!("dict_{l}.txt");
            let keys = format!("ppocr_keys_{l}.txt");
            lookup(&dict).or_else(|| lookup(&keys))
        })
        .or_else(|| lookup("ppocr_keys_v1.txt").or_else(|| lookup("dict.txt")));

    match (rec_path, dict_path) {
        (Some(rec), Some(dict)) => Ok((rec, dict)),
        _ => Err(paperpilot_core::error::PdfError::Other(
            match lang {
                Some(l) => format!(
                    "OCR models not found for language '{l}' (and no default fallback). Run 'paperpilot ocr setup' or download the model pack from settings."
                ),
                None => "OCR models not found. Run 'paperpilot ocr setup' or download the model pack from settings.".to_string(),
            },
        )),
    }
}

fn bbox_iou(a: &OcrBoundingBox, b: &OcrBoundingBox) -> f32 {
    let x_left = a.left.max(b.left);
    let y_top = a.top.max(b.top);
    let x_right = (a.left + a.width).min(b.left + b.width);
    let y_bottom = (a.top + a.height).min(b.top + b.height);

    if x_right <= x_left || y_bottom <= y_top {
        return 0.0;
    }

    let intersection = (x_right - x_left) * (y_bottom - y_top);
    let area_a = (a.width * a.height).max(0.0);
    let area_b = (b.width * b.height).max(0.0);
    let union = area_a + area_b - intersection;
    if union <= 0.0 {
        0.0
    } else {
        intersection / union
    }
}

/// Merge `OcrWord`s from multiple script passes, deduplicating overlapping bounding boxes.
pub fn merge_ocr_words(words: Vec<OcrWord>) -> Vec<OcrWord> {
    let mut merged: Vec<OcrWord> = Vec::with_capacity(words.len());
    for word in words {
        let is_duplicate = merged
            .iter()
            .any(|existing| bbox_iou(&existing.frame, &word.frame) >= 0.5);
        if !is_duplicate {
            merged.push(word);
        }
    }
    merged
}

#[cfg(not(target_arch = "wasm32"))]
pub struct OcrsBackend {
    det_path: PathBuf,
    engines: Mutex<HashMap<String, rusto::RustO>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl OcrsBackend {
    pub fn new() -> OperationResult<Self> {
        let det_path = find_model("det.rten").or_else(|| find_model("det.onnx"));
        let Some(det) = det_path else {
            return Err(paperpilot_core::error::PdfError::Other(
                "OCR detection model not found. Run 'paperpilot ocr setup' or download the model pack from settings."
                    .to_string(),
            ));
        };

        let (rec, dict) = resolve_script_models_with(None, find_model)?;
        let config = rusto::config::InitializeConfig::ppv4(det.clone(), rec, dict);
        let engine = rusto::RustO::initialize(config).map_err(|err| {
            paperpilot_core::error::PdfError::Other(format!(
                "Failed to initialize rusto-rs OCR engine: {:?}",
                err
            ))
        })?;

        let mut engines = HashMap::new();
        engines.insert("default".to_string(), engine);

        Ok(Self {
            det_path: det,
            engines: Mutex::new(engines),
        })
    }

    fn run_with_script(
        &self,
        script_key: Option<&str>,
        image_bytes: &[u8],
        run_options: &rusto::OcrRunOptions,
    ) -> OperationResult<Vec<OcrWord>> {
        let cache_key = script_key.unwrap_or("default");
        let mut engines = self.engines.lock().map_err(|_| {
            paperpilot_core::error::PdfError::Other("OCR engine lock poisoned".to_string())
        })?;

        if !engines.contains_key(cache_key) {
            if let Some(lang) = script_key {
                ensure_script_model_downloaded(lang)?;
            }
            let (rec, dict) = resolve_script_models_with(script_key, find_model)?;
            let config = rusto::config::InitializeConfig::ppv4(self.det_path.clone(), rec, dict);
            let engine = rusto::RustO::initialize(config).map_err(|err| {
                paperpilot_core::error::PdfError::Other(format!(
                    "Failed to initialize rusto-rs OCR engine for '{cache_key}': {:?}",
                    err
                ))
            })?;
            engines.insert(cache_key.to_string(), engine);
        }

        let engine = engines.get_mut(cache_key).ok_or_else(|| {
            paperpilot_core::error::PdfError::Other("OCR engine missing from cache".to_string())
        })?;

        let ocr_results = match engine.detect_text(
            &rusto::rusto_ocr::ImageSource::Bytes(image_bytes.to_vec()),
            run_options,
        ) {
            Ok(rusto::rusto_ocr::DetectTextResult::Structured(results)) => results,
            Ok(_) => Vec::new(),
            Err(err) => {
                return Err(paperpilot_core::error::PdfError::Other(format!(
                    "OCR text detection failed: {:?}",
                    err
                )));
            }
        };

        Ok(ocr_results
            .into_iter()
            .map(|w| OcrWord {
                text: w.text,
                frame: OcrBoundingBox {
                    left: w.frame.left,
                    top: w.frame.top,
                    width: w.frame.width,
                    height: w.frame.height,
                },
            })
            .collect())
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl OcrBackend for OcrsBackend {
    fn name(&self) -> &str {
        "ocrs"
    }

    fn recognize_image(
        &self,
        image_bytes: &[u8],
        options: &OcrOptions,
    ) -> OperationResult<OcrResult> {
        let run_options = rusto::OcrRunOptions {
            output: rusto::rusto_ocr::OutputGranularity::Words,
            word_x_threshold: Some(0.3),
            line_y_threshold: Some(0.4),
            max_side_len: Some(1600.0),
            min_side_len: Some(64.0),
            detection: Some(rusto::rusto_ocr::DetectionRunOptions {
                limit_side_len: Some(960),
                limit_type: Some("max".to_string()),
                ..Default::default()
            }),
            postprocess: Some(rusto::rusto_ocr::PostprocessRunOptions {
                unclip_ratio: Some(1.6),
                use_dilation: Some(false),
                ..Default::default()
            }),
            ..Default::default()
        };

        let scripts = parse_language_list(options.language.as_deref());
        let words = if scripts.is_empty() {
            let discovered = discover_installed_scripts();
            if discovered.is_empty() {
                self.run_with_script(None, image_bytes, &run_options)?
            } else {
                let mut all_words = self.run_with_script(None, image_bytes, &run_options)?;
                for script in &discovered {
                    let pass_words =
                        self.run_with_script(Some(script), image_bytes, &run_options)?;
                    all_words.extend(pass_words);
                }
                merge_ocr_words(all_words)
            }
        } else {
            let mut all_words = Vec::new();
            for script in &scripts {
                let pass_words = self.run_with_script(Some(script), image_bytes, &run_options)?;
                all_words.extend(pass_words);
            }
            merge_ocr_words(all_words)
        };

        Ok(OcrResult { words })
    }
}

pub struct OcrOperationImpl {
    pub output_path: Option<PathBuf>,
    pub language: Option<String>,
    pub extracted_text: Arc<Mutex<Option<String>>>,
    pub backend: Option<Arc<dyn OcrBackend>>,
}

impl OcrOperationImpl {
    pub fn new() -> Self {
        Self {
            output_path: None,
            language: None,
            extracted_text: Arc::new(Mutex::new(None)),
            backend: None,
        }
    }

    pub fn with_backend(mut self, backend: Arc<dyn OcrBackend>) -> Self {
        self.backend = Some(backend);
        self
    }
}

impl Default for OcrOperationImpl {
    fn default() -> Self {
        Self::new()
    }
}

pub fn preprocess_for_ocr(mut img: image::DynamicImage) -> image::DynamicImage {
    const MAX_PREPROCESS_PIXELS: u64 = 16_000_000;
    let (orig_w, orig_h) = (img.width(), img.height());
    if orig_w == 0 || orig_h == 0 {
        return img;
    }
    let orig_pixels = (orig_w as u64).saturating_mul(orig_h as u64);
    if orig_pixels > MAX_PREPROCESS_PIXELS {
        let scale = (MAX_PREPROCESS_PIXELS as f64 / orig_pixels as f64).sqrt();
        let capped_w = ((orig_w as f64 * scale).floor() as u32).max(1);
        let capped_h = ((orig_h as f64 * scale).floor() as u32).max(1);
        img = img.resize_exact(capped_w, capped_h, image::imageops::FilterType::Triangle);
    }

    let mut rgb = if img.color().has_alpha() {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        let mut out = image::RgbImage::new(w, h);
        for (x, y, px) in rgba.enumerate_pixels() {
            let a = px[3] as u16;
            let inv = 255 - a;
            let r = ((px[0] as u16 * a + 255 * inv) / 255) as u8;
            let g = ((px[1] as u16 * a + 255 * inv) / 255) as u8;
            let b = ((px[2] as u16 * a + 255 * inv) / 255) as u8;
            out.put_pixel(x, y, image::Rgb([r, g, b]));
        }
        out
    } else {
        img.to_rgb8()
    };

    let luma = image::DynamicImage::ImageRgb8(rgb.clone()).to_luma8();
    let total_pixels = luma.len() as u64;
    let sum_luma: u64 = luma.as_raw().iter().map(|&p| p as u64).sum();
    let mean_luma = if total_pixels > 0 {
        sum_luma / total_pixels
    } else {
        255
    };

    if mean_luma < 128 {
        for p in rgb.pixels_mut() {
            p[0] = 255 - p[0];
            p[1] = 255 - p[1];
            p[2] = 255 - p[2];
        }
    }

    let dyn_img = image::DynamicImage::ImageRgb8(rgb);
    let (w, h) = (dyn_img.width(), dyn_img.height());

    // Upscale small/low-res screenshots (e.g. 2x-3x) so DBNet/CTC can resolve small characters,
    // and cap both dimensions at 1600px in a single resize to avoid oversized intermediate allocations.
    let scale_factor = if w < 600 || h < 120 {
        3u32
    } else if w < 1200 || h < 300 {
        2u32
    } else {
        1u32
    };

    let upscaled_w = w.saturating_mul(scale_factor);
    let upscaled_h = h.saturating_mul(scale_factor);
    let max_dim = 1600u32;

    let (target_w, target_h) = if upscaled_w > max_dim || upscaled_h > max_dim {
        let scale = (max_dim as f32 / upscaled_w as f32).min(max_dim as f32 / upscaled_h as f32);
        (
            (upscaled_w as f32 * scale).round().max(1.0) as u32,
            (upscaled_h as f32 * scale).round().max(1.0) as u32,
        )
    } else {
        (upscaled_w, upscaled_h)
    };

    if target_w != w || target_h != h {
        let filter = if target_w < w || target_h < h {
            image::imageops::FilterType::Triangle
        } else {
            image::imageops::FilterType::Lanczos3
        };
        dyn_img.resize_exact(target_w, target_h, filter)
    } else {
        dyn_img
    }
}

pub fn find_model(file_name: &str) -> Option<PathBuf> {
    // 1. Explicit environment variable
    if let Ok(dir) = std::env::var("PAPERPILOT_OCR_MODELS_DIR") {
        let p = PathBuf::from(dir).join(file_name);
        if p.exists() {
            return Some(p);
        }
    }
    // 2. Local workspace models directory and subdirectories
    for candidate in [
        PathBuf::from("models").join("ocr").join(file_name),
        PathBuf::from("models")
            .join("ocr")
            .join("ppocrv4")
            .join(file_name),
        PathBuf::from("models")
            .join("ocr")
            .join("ppocrv6")
            .join(file_name),
        PathBuf::from("../models").join("ocr").join(file_name),
        PathBuf::from("../models")
            .join("ocr")
            .join("ppocrv4")
            .join(file_name),
        PathBuf::from("../../models").join("ocr").join(file_name),
        PathBuf::from("../../models")
            .join("ocr")
            .join("ppocrv4")
            .join(file_name),
        PathBuf::from("../../../models").join("ocr").join(file_name),
        PathBuf::from("../../../models")
            .join("ocr")
            .join("ppocrv4")
            .join(file_name),
    ] {
        if candidate.exists() {
            return Some(candidate);
        }
    }
    // 3. User home / cache directory
    if let Ok(home) = std::env::var("HOME") {
        let user_path = PathBuf::from(&home)
            .join(".local")
            .join("share")
            .join("paperpilot")
            .join("models")
            .join("ocr")
            .join(file_name);
        if user_path.exists() {
            return Some(user_path);
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn resolve_models_target_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("PAPERPILOT_OCR_MODELS_DIR") {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("paperpilot")
            .join("models")
            .join("ocr");
    }
    std::env::temp_dir()
        .join("paperpilot")
        .join("models")
        .join("ocr")
}

#[cfg(not(target_arch = "wasm32"))]
fn download_file_atomic(
    client: &reqwest::blocking::Client,
    url: &str,
    dest: &std::path::Path,
    lang: &str,
) -> OperationResult<()> {
    let tmp_path = PathBuf::from(format!("{}.tmp", dest.display()));
    let result = (|| -> Result<(), String> {
        let resp = client
            .get(url)
            .send()
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?;
        let bytes = resp.bytes().map_err(|e| e.to_string())?;
        std::fs::write(&tmp_path, &bytes).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp_path, dest).map_err(|e| e.to_string())?;
        Ok(())
    })();

    if let Err(err) = result {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(paperpilot_core::error::PdfError::Other(format!(
            "Failed to download OCR script model '{lang}' from {url}: {err}. Run 'paperpilot ocr-setup --language {lang}' or set PAPERPILOT_OCR_MODELS_DIR."
        )));
    }
    Ok(())
}

/// Ensure a supported script-specific OCR model pack is available locally,
/// downloading `rec_<lang>.onnx` and `dict_<lang>.txt` on demand unless `PAPERPILOT_OFFLINE=1`.
#[cfg(not(target_arch = "wasm32"))]
pub fn ensure_script_model_downloaded(lang: &str) -> OperationResult<()> {
    let Some(pack) = crate::operations::script_models::find_script_pack(lang) else {
        return Ok(());
    };

    let has_rec = find_model(pack.rec_filename).is_some()
        || find_model(&format!("rec_{lang}.rten")).is_some();
    let has_dict = find_model(pack.dict_filename).is_some()
        || find_model(&format!("ppocr_keys_{lang}.txt")).is_some();
    if has_rec && has_dict {
        return Ok(());
    }

    let is_offline = std::env::var("PAPERPILOT_OFFLINE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if is_offline {
        return Err(paperpilot_core::error::PdfError::Other(format!(
            "OCR script model '{lang}' is not installed and PAPERPILOT_OFFLINE is enabled. Run 'paperpilot ocr-setup --language {lang}' or set PAPERPILOT_OCR_MODELS_DIR to a directory containing {} and {}.",
            pack.rec_filename, pack.dict_filename
        )));
    }

    let target_dir = resolve_models_target_dir();
    std::fs::create_dir_all(&target_dir).map_err(|err| {
        paperpilot_core::error::PdfError::Other(format!(
            "Failed to create OCR models directory {}: {err}. Run 'paperpilot ocr-setup --language {lang}' or set PAPERPILOT_OCR_MODELS_DIR.",
            target_dir.display()
        ))
    })?;

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|err| {
            paperpilot_core::error::PdfError::Other(format!(
                "Failed to initialize HTTP client for OCR model download: {err}. Run 'paperpilot ocr-setup --language {lang}' or set PAPERPILOT_OCR_MODELS_DIR."
            ))
        })?;

    if !has_rec {
        download_file_atomic(&client, &pack.rec_url(), &target_dir.join(pack.rec_filename), lang)?;
    }
    if !has_dict {
        download_file_atomic(&client, &pack.dict_url(), &target_dir.join(pack.dict_filename), lang)?;
    }

    Ok(())
}

impl PdfOperation for OcrOperationImpl {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let start_instant = web_time::Instant::now();
        let mut executed_ocr = false;
        let mut detected_images_count = 0;
        // Collect words with their vertical coordinate for later sorting and line-breaking
        let mut words_collected: Vec<(f32, f32, f32, String)> = Vec::new(); // (pdf_y, pdf_x, font_size, text)

        if let Some(lopdf_doc) = document.as_any_mut().downcast_mut::<LopdfDocument>() {
            let backend: Arc<dyn OcrBackend> = match &self.backend {
                Some(b) => Arc::clone(b),
                #[cfg(not(target_arch = "wasm32"))]
                None => Arc::new(OcrsBackend::new()?),
                #[cfg(target_arch = "wasm32")]
                None => {
                    return Err(paperpilot_core::error::PdfError::Other(
                        "Default OcrsBackend is not available on wasm32; provide a custom OcrBackend"
                            .to_string(),
                    ));
                }
            };
            let ocr_options = OcrOptions {
                language: self.language.clone(),
            };

            {
                let inner = &mut lopdf_doc.inner;

                // Add Helvetica font with WinAnsiEncoding so that lopdf's extract_text()
                // can decode the injected byte strings correctly, making the text layer
                // searchable/selectable in standard desktop viewers and our extract-text tool.
                let font_id = inner.add_object(lopdf::dictionary!(
                    "Type" => "Font",
                    "Subtype" => "Type1",
                    "BaseFont" => "Helvetica",
                    "Encoding" => "WinAnsiEncoding",
                ));

                let pages = inner.get_pages();
                for (_page_num, page_id) in pages {
                    let page_dict = match inner.get_object(page_id).and_then(|obj| obj.as_dict()) {
                        Ok(dict) => dict,
                        Err(_) => continue,
                    };

                    let resources_dict = match page_dict.get(b"Resources").and_then(|res| match res
                    {
                        lopdf::Object::Reference(res_id) => {
                            inner.get_object(*res_id).and_then(|obj| obj.as_dict())
                        }
                        lopdf::Object::Dictionary(dict) => Ok(dict),
                        _ => Err(lopdf::Error::DictKey("Invalid resources".to_string())),
                    }) {
                        Ok(dict) => dict,
                        Err(_) => continue,
                    };

                    let xobject_dict =
                        match resources_dict.get(b"XObject").and_then(|xobj| match xobj {
                            lopdf::Object::Reference(xobj_id) => {
                                inner.get_object(*xobj_id).and_then(|obj| obj.as_dict())
                            }
                            lopdf::Object::Dictionary(dict) => Ok(dict),
                            _ => Err(lopdf::Error::DictKey("Invalid XObject".to_string())),
                        }) {
                            Ok(dict) => dict,
                            Err(_) => continue,
                        };

                    let mut sorted_xobjects: Vec<(&Vec<u8>, &lopdf::Object)> =
                        xobject_dict.iter().collect();
                    sorted_xobjects.sort_by(|a, b| {
                        let name_a = String::from_utf8_lossy(a.0);
                        let name_b = String::from_utf8_lossy(b.0);
                        // Extract trailing numbers for natural sorting (Image1, Image2, ... Image10)
                        let num_a = name_a
                            .chars()
                            .filter(|c| c.is_ascii_digit())
                            .collect::<String>()
                            .parse::<u32>()
                            .unwrap_or(0);
                        let num_b = name_b
                            .chars()
                            .filter(|c| c.is_ascii_digit())
                            .collect::<String>()
                            .parse::<u32>()
                            .unwrap_or(0);
                        num_a.cmp(&num_b)
                    });
                    // Extract page dimensions to map coordinates
                    let mut page_w = 595.0; // A4 default
                    let mut page_h = 842.0;

                    if let Ok(page_dict_ref) = inner.get_object(page_id) {
                        if let Ok(dict) = page_dict_ref.as_dict() {
                            if let Ok(media_box) =
                                dict.get(b"MediaBox").or_else(|_| dict.get(b"CropBox"))
                            {
                                if let Ok(arr) = media_box.as_array() {
                                    if arr.len() == 4 {
                                        let as_num = |o: &lopdf::Object| -> Option<f32> {
                                            o.as_f32()
                                                .ok()
                                                .or_else(|| o.as_i64().ok().map(|v| v as f32))
                                        };
                                        if let (Some(x0), Some(y0), Some(x1), Some(y1)) = (
                                            as_num(&arr[0]),
                                            as_num(&arr[1]),
                                            as_num(&arr[2]),
                                            as_num(&arr[3]),
                                        ) {
                                            page_w = x1 - x0;
                                            page_h = y1 - y0;
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Extract all image stream data into owned buffers so we can release borrows on inner
                    let mut loaded_strips: Vec<image::DynamicImage> = Vec::new();
                    for (_, obj) in &sorted_xobjects {
                        if let Ok(stream_id) = obj.as_reference() {
                            if let Ok(stream) =
                                inner.get_object(stream_id).and_then(|o| o.as_stream())
                            {
                                if let Ok(name) =
                                    stream.dict.get(b"Subtype").and_then(|n| n.as_name())
                                {
                                    if name == b"Image" {
                                        if let Ok(img) = image::load_from_memory(&stream.content) {
                                            if img.width() > 0 && img.height() > 0 {
                                                loaded_strips.push(img);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    detected_images_count += loaded_strips.len();
                    // Check if we have image(s) to process
                    if !loaded_strips.is_empty() {
                        // Stitch all vertical strips into one full-page canvas.
                        // Each strip is placed at x=0 and the running y-offset so that the
                        // canvas pixel coordinate system is consistent with the bounding-box
                        // coordinates that rusto-rs returns later.
                        let max_w = loaded_strips
                            .iter()
                            .map(|img| img.width())
                            .max()
                            .unwrap_or(1);
                        let total_h: u32 = loaded_strips.iter().map(|img| img.height()).sum();

                        let mut stitched_canvas = image::RgbImage::new(max_w, total_h);
                        let mut curr_y: u32 = 0;
                        for strip in loaded_strips {
                            let (sw, sh) = (strip.width(), strip.height());
                            let rgb_strip = strip.to_rgb8();
                            // Centre narrower strips horizontally so OCR pixel coords are
                            // consistent with the full-canvas width used for normalisation.
                            let x_offset = ((max_w.saturating_sub(sw)) / 2) as i64;
                            image::imageops::overlay(
                                &mut stitched_canvas,
                                &rgb_strip,
                                x_offset,
                                curr_y as i64,
                            );
                            curr_y += sh;
                        }

                        let stitched_dyn = image::DynamicImage::ImageRgb8(stitched_canvas);
                        let resized_img = preprocess_for_ocr(stitched_dyn);

                        let (proc_w, proc_h) = (resized_img.width(), resized_img.height());
                        let rgb_img = resized_img.to_rgb8();
                        let mut img_bytes: Vec<u8> = Vec::new();
                        // JPEG quality 85 is 10x faster to encode than PNG and preserves character stroke fidelity for DBNet/CTC
                        let _ = image::DynamicImage::ImageRgb8(rgb_img).write_to(
                            &mut std::io::Cursor::new(&mut img_bytes),
                            image::ImageFormat::Jpeg,
                        );

                        let ocr_results = match backend.recognize_image(&img_bytes, &ocr_options) {
                            Ok(res) => res.words,
                            Err(err) => {
                                eprintln!(
                                    "Warning: {} recognize_image error on page: {:?}",
                                    backend.name(),
                                    err
                                );
                                Vec::new()
                            }
                        };

                        // If OCR recognized text on this page, inject transparent text layer across page
                        if !ocr_results.is_empty() {
                            executed_ocr = true;
                            // ExtGState with opacity 0.001 so text is selectable by cursor across page without covering image
                            let gs_id = inner.add_object(lopdf::dictionary!(
                                "Type" => "ExtGState",
                                "ca" => 0.001,
                                "CA" => 0.001,
                            ));

                            // Render text with Fill mode (0 Tr) under GS_OCR ExtGState (alpha 0.001).
                            // This keeps the text transparent over the scan during normal viewing,
                            // while allowing PDF viewers (like Evince / Poppler) to render the selected
                            // characters in white / inverted text inside the selection highlight box!
                            let mut text_ops = String::from("q\n/GS_OCR gs\n0 Tr\n0 0 0 rg\nBT\n");

                            let proc_wf = proc_w as f32;
                            let proc_hf = proc_h as f32;

                            // Derive independent scale factors for each axis so the OCR pixel
                            // bounding boxes map correctly to PDF points regardless of whether
                            // the stitched image aspect ratio matches the PDF page aspect ratio.
                            // Previously both axes used page_w/page_h uniformly which caused
                            // horizontal mis-placement when scanned images are stored at a
                            // different aspect ratio than the page (e.g. multi-column strips).
                            let scale_x = page_w / proc_wf;
                            let scale_y = page_h / proc_hf;

                            for word in ocr_results {
                                let line = word.text.trim();
                                if line.is_empty() {
                                    continue;
                                }

                                let box_x = word.frame.left;
                                let box_y = word.frame.top;
                                let box_w = word.frame.width;
                                let box_h = word.frame.height;

                                let pdf_box_w = box_w * scale_x;
                                let pdf_box_h = box_h * scale_y;

                                // The DBNet detection unclip_ratio (1.6) expands the raw bounding box
                                // to ensure characters aren't clipped, making box_h ~1.33x taller than
                                // the font's actual cap-height. Scaling by 0.75 restores the font size
                                // to match the visual text in the scan.
                                let font_size = (pdf_box_h * 0.75).clamp(4.0, 72.0);

                                // In PDF, 'Tm' places text at the font baseline (not the box bottom).
                                // Center the text vertically inside the detected bounding box:
                                // box bottom is `page_h - (box_y * scale_y) - pdf_box_h`, plus ~22% of box height for descenders.
                                let pdf_x = box_x * scale_x;
                                let pdf_y = page_h - (box_y * scale_y) - (pdf_box_h * 0.78);

                                // Compute horizontal scaling (Tz) so the rendered Helvetica string
                                // spans the exact width of the detected word bounding box in the scan.
                                // Average character width in Helvetica is ~0.52 * font_size.
                                let char_count = line.chars().count().max(1) as f32;
                                let est_text_w = char_count * font_size * 0.52;
                                let horiz_scale = if est_text_w > 0.1 && pdf_box_w > 0.1 {
                                    ((pdf_box_w / est_text_w) * 100.0).clamp(50.0, 200.0)
                                } else {
                                    100.0
                                };

                                words_collected.push((pdf_y, pdf_x, font_size, line.to_string()));

                                let escaped = line
                                    .replace('\\', "\\\\")
                                    .replace('(', "\\(")
                                    .replace(')', "\\)");

                                text_ops.push_str(&format!(
                                    "/F1 {:.2} Tf\n{:.1} Tz\n",
                                    font_size, horiz_scale
                                ));
                                text_ops.push_str(&format!(
                                    "1 0 0 1 {:.2} {:.2} Tm\n({}) Tj\n",
                                    pdf_x, pdf_y, escaped
                                ));
                            }
                            text_ops.push_str("ET\nQ\n");

                            let content_stream =
                                lopdf::Stream::new(lopdf::Dictionary::new(), text_ops.into_bytes());
                            let stream_obj_id = inner.add_object(content_stream);

                            // Ensure font & ExtGState reference in Resources
                            let res_obj_id = inner
                                .get_object(page_id)
                                .ok()
                                .and_then(|obj| obj.as_dict().ok())
                                .and_then(|page_d| match page_d.get(b"Resources") {
                                    Ok(lopdf::Object::Reference(ref_id)) => Some(*ref_id),
                                    _ => None,
                                });

                            if let Some(res_id) = res_obj_id {
                                if let Ok(res_dict) = inner
                                    .get_object_mut(res_id)
                                    .and_then(|obj| obj.as_dict_mut())
                                {
                                    let mut fonts = res_dict
                                        .get(b"Font")
                                        .and_then(|f| f.as_dict())
                                        .cloned()
                                        .unwrap_or_else(|_| lopdf::Dictionary::new());
                                    fonts.set("F1", lopdf::Object::Reference(font_id));
                                    res_dict.set("Font", lopdf::Object::Dictionary(fonts));

                                    let mut ext_gstates = res_dict
                                        .get(b"ExtGState")
                                        .and_then(|e| e.as_dict())
                                        .cloned()
                                        .unwrap_or_else(|_| lopdf::Dictionary::new());
                                    ext_gstates.set("GS_OCR", lopdf::Object::Reference(gs_id));
                                    res_dict
                                        .set("ExtGState", lopdf::Object::Dictionary(ext_gstates));
                                }
                            }

                            // Collect existing contents reference(s) to wrap with q ... Q so previous CTM doesn't leak
                            let old_contents_refs: Option<Vec<lopdf::ObjectId>> = inner
                                .get_object(page_id)
                                .ok()
                                .and_then(|obj| obj.as_dict().ok())
                                .and_then(|dict| dict.get(b"Contents").ok())
                                .and_then(|c| match c {
                                    lopdf::Object::Reference(r) => Some(vec![*r]),
                                    lopdf::Object::Array(arr) => Some(
                                        arr.iter().filter_map(|o| o.as_reference().ok()).collect(),
                                    ),
                                    _ => None,
                                });

                            if let Some(ref refs) = old_contents_refs {
                                for &stream_ref in refs {
                                    if let Ok(stream) = inner
                                        .get_object_mut(stream_ref)
                                        .and_then(|o| o.as_stream_mut())
                                    {
                                        let _ = stream.decompress();
                                        let mut wrapped = b"q\n".to_vec();
                                        wrapped.extend_from_slice(&stream.content);
                                        wrapped.extend_from_slice(b"\nQ\n");
                                        stream.set_content(wrapped);
                                    }
                                }
                            }

                            if let Ok(lopdf::Object::Dictionary(page_d)) =
                                inner.get_object_mut(page_id)
                            {
                                if res_obj_id.is_none() {
                                    if let Ok(res_dict) = page_d
                                        .get_mut(b"Resources")
                                        .and_then(|res_obj| res_obj.as_dict_mut())
                                    {
                                        let mut fonts = res_dict
                                            .get(b"Font")
                                            .and_then(|f| f.as_dict())
                                            .cloned()
                                            .unwrap_or_else(|_| lopdf::Dictionary::new());
                                        fonts.set("F1", lopdf::Object::Reference(font_id));
                                        res_dict.set("Font", lopdf::Object::Dictionary(fonts));

                                        let mut ext_gstates = res_dict
                                            .get(b"ExtGState")
                                            .and_then(|e| e.as_dict())
                                            .cloned()
                                            .unwrap_or_else(|_| lopdf::Dictionary::new());
                                        ext_gstates.set("GS_OCR", lopdf::Object::Reference(gs_id));
                                        res_dict.set(
                                            "ExtGState",
                                            lopdf::Object::Dictionary(ext_gstates),
                                        );
                                    }
                                }

                                if let Ok(contents) = page_d.get_mut(b"Contents") {
                                    match contents {
                                        lopdf::Object::Reference(ref_id) => {
                                            *contents = lopdf::Object::Array(vec![
                                                lopdf::Object::Reference(*ref_id),
                                                lopdf::Object::Reference(stream_obj_id),
                                            ]);
                                        }
                                        lopdf::Object::Array(arr) => {
                                            arr.push(lopdf::Object::Reference(stream_obj_id));
                                        }
                                        _ => {
                                            *contents = lopdf::Object::Reference(stream_obj_id);
                                        }
                                    }
                                } else {
                                    page_d.set("Contents", lopdf::Object::Reference(stream_obj_id));
                                }
                            }
                        }
                    }
                }
            }
        }

        if !executed_ocr {
            let text_op = crate::operations::extract_text::ExtractTextOperation::new(None);
            text_op.execute(document)?;
        }

        // Sort words from top to bottom (descending y) and left to right (ascending x)
        words_collected.sort_by(|a, b| {
            let y_cmp = b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal);
            if y_cmp == std::cmp::Ordering::Equal {
                a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)
            } else {
                y_cmp
            }
        });

        let mut lines = Vec::new();
        let mut current_line = Vec::new();
        let mut current_y = None;

        for (y, _x, font_size, text) in words_collected {
            if let Some(cy) = current_y {
                // Delta y < 0.5 * font_size
                if (cy as f32 - y as f32).abs() < 0.5 * font_size {
                    current_line.push(text);
                } else {
                    lines.push(current_line.join(" "));
                    current_line = vec![text];
                    current_y = Some(y);
                }
            } else {
                current_line.push(text);
                current_y = Some(y);
            }
        }
        if !current_line.is_empty() {
            lines.push(current_line.join(" "));
        }

        let latency_ms = start_instant.elapsed().as_millis();
        tracing::debug!(
            target: "paperpilot_pdf::ocr",
            detected_images_count = detected_images_count,
            language_target = ?self.language.as_deref().unwrap_or("auto"),
            inference_latency_ms = latency_ms,
            "pdf_ocr execution finished"
        );

        let full_text = lines.join("\n\n");
        if let Ok(mut lock) = self.extracted_text.lock() {
            *lock = Some(full_text.clone());
        }

        if let Some(path) = &self.output_path {
            if path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|s| s.to_lowercase())
                == Some("txt".to_string())
            {
                std::fs::write(path, full_text)
                    .map_err(|e| paperpilot_core::error::PdfError::IoError(e))?;
            } else {
                document.save(path)?;
            }
        }

        Ok(())
    }
}

pub type OcrOperation = OcrOperationImpl;

pub fn default_ocr_op() -> OcrOperationImpl {
    OcrOperationImpl::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::LopdfDocument;
    use lopdf::Document as LopdfInnerDocument;
    use lopdf::dictionary;
    use tempfile::tempdir;

    fn create_test_pdf(path: &PathBuf, text_content: &str) {
        let mut inner = LopdfInnerDocument::with_version("1.5");
        let pages_id = inner.new_object_id();
        let font_id = inner.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
        });

        let resources_id = inner.add_object(dictionary! {
            "Font" => dictionary! {
                "F1" => font_id,
            },
        });

        let content = lopdf::content::Content {
            operations: vec![
                lopdf::content::Operation::new("BT", vec![]),
                lopdf::content::Operation::new("Tf", vec!["F1".into(), 12.into()]),
                lopdf::content::Operation::new("Td", vec![10.into(), 10.into()]),
                lopdf::content::Operation::new(
                    "Tj",
                    vec![lopdf::Object::string_literal(text_content)],
                ),
                lopdf::content::Operation::new("ET", vec![]),
            ],
        };
        let content_id = inner.add_object(lopdf::Stream::new(
            lopdf::Dictionary::new(),
            content.encode().unwrap(),
        ));

        let page_id = inner.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Contents" => content_id,
            "Resources" => resources_id,
        });

        inner.set_object(
            pages_id,
            dictionary! {
                "Type" => "Pages",
                "Kids" => vec![page_id.into()],
                "Count" => 1,
            },
        );

        let catalog_id = inner.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });

        inner.trailer.set("Root", catalog_id);

        inner.save(path).unwrap();
    }

    #[test]
    fn test_ocr_operation() {
        let temp_dir = tempdir().unwrap();
        let doc_path = temp_dir.path().join("doc.pdf");
        create_test_pdf(&doc_path, "Hello World");

        let mut doc = LopdfDocument::load(&doc_path).unwrap();
        let mut op = OcrOperationImpl::new();

        let output_path = temp_dir.path().join("out.pdf");
        op.output_path = Some(output_path.clone());

        let result = op.execute(&mut doc);

        let has_real_models = find_model("det.rten")
            .or_else(|| find_model("det.onnx"))
            .is_some()
            && find_model("rec.rten")
                .or_else(|| find_model("rec.onnx"))
                .is_some();
        if has_real_models {
            assert!(result.is_ok());
            assert!(output_path.exists());
        } else {
            assert!(result.is_err());
            if let Err(paperpilot_core::error::PdfError::Other(e)) = result {
                assert!(e.contains("OCR models not found"));
            } else {
                panic!("Expected OCR models not found error");
            }
        }
    }

    #[test]
    fn test_ocr_with_images() {
        let temp_dir = tempdir().unwrap();
        let doc_path = temp_dir.path().join("image_doc.pdf");
        let mut inner = LopdfInnerDocument::with_version("1.5");
        let pages_id = inner.new_object_id();

        let image_content = vec![255; 100];
        let mut image_dict = lopdf::Dictionary::new();
        image_dict.set("Type", lopdf::Object::Name(b"XObject".to_vec()));
        image_dict.set("Subtype", lopdf::Object::Name(b"Image".to_vec()));
        image_dict.set("Width", lopdf::Object::Integer(10));
        image_dict.set("Height", lopdf::Object::Integer(10));
        let image_stream = lopdf::Stream::new(image_dict, image_content);
        let image_id = inner.add_object(image_stream);

        let resources_id = inner.add_object(dictionary! {
            "XObject" => dictionary! {
                "Im1" => image_id,
            },
        });

        let page_id = inner.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Resources" => resources_id,
        });

        inner.set_object(
            pages_id,
            dictionary! {
                "Type" => "Pages",
                "Kids" => vec![page_id.into()],
                "Count" => 1,
            },
        );

        let catalog_id = inner.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });

        inner.trailer.set("Root", catalog_id);
        inner.save(&doc_path).unwrap();

        let mut doc = LopdfDocument::load(&doc_path).unwrap();
        let mut op = OcrOperationImpl::new();
        let output_path = temp_dir.path().join("out2.pdf");
        op.output_path = Some(output_path.clone());

        let result = op.execute(&mut doc);
        let has_real_models = find_model("det.rten")
            .or_else(|| find_model("det.onnx"))
            .is_some()
            && find_model("rec.rten")
                .or_else(|| find_model("rec.onnx"))
                .is_some();
        if has_real_models {
            assert!(result.is_ok());
            assert!(output_path.exists());
        } else {
            assert!(result.is_err());
            if let Err(paperpilot_core::error::PdfError::Other(e)) = result {
                assert!(e.contains("OCR models not found"));
            } else {
                panic!("Expected OCR models not found error");
            }
        }
    }

    #[test]
    fn test_custom_ocr_backend_injection() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct MockBackend {
            calls: AtomicUsize,
        }

        impl OcrBackend for MockBackend {
            fn name(&self) -> &str {
                "mock-oar-ocr"
            }

            fn recognize_image(
                &self,
                image_bytes: &[u8],
                options: &OcrOptions,
            ) -> OperationResult<OcrResult> {
                assert!(!image_bytes.is_empty());
                assert_eq!(options.language.as_deref(), Some("en"));
                self.calls.fetch_add(1, Ordering::SeqCst);
                Ok(OcrResult {
                    words: vec![
                        OcrWord {
                            text: "Hello".to_string(),
                            frame: OcrBoundingBox {
                                left: 10.0,
                                top: 20.0,
                                width: 50.0,
                                height: 20.0,
                            },
                        },
                        OcrWord {
                            text: "World".to_string(),
                            frame: OcrBoundingBox {
                                left: 70.0,
                                top: 20.0,
                                width: 55.0,
                                height: 20.0,
                            },
                        },
                    ],
                })
            }
        }

        let temp_dir = tempdir().unwrap();
        let doc_path = temp_dir.path().join("mock_image_doc.pdf");

        let mut img_bytes = Vec::new();
        let img = image::RgbImage::from_pixel(32, 32, image::Rgb([255, 255, 255]));
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut std::io::Cursor::new(&mut img_bytes), image::ImageFormat::Png)
            .unwrap();

        let mut inner = LopdfInnerDocument::with_version("1.5");
        let pages_id = inner.new_object_id();
        let mut image_dict = lopdf::Dictionary::new();
        image_dict.set("Type", lopdf::Object::Name(b"XObject".to_vec()));
        image_dict.set("Subtype", lopdf::Object::Name(b"Image".to_vec()));
        image_dict.set("Width", lopdf::Object::Integer(32));
        image_dict.set("Height", lopdf::Object::Integer(32));
        let image_id = inner.add_object(lopdf::Stream::new(image_dict, img_bytes));

        let resources_id = inner.add_object(dictionary! {
            "XObject" => dictionary! {
                "Im1" => image_id,
            },
        });
        let page_id = inner.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "Resources" => resources_id,
        });
        inner.set_object(
            pages_id,
            dictionary! {
                "Type" => "Pages",
                "Kids" => vec![page_id.into()],
                "Count" => 1,
            },
        );
        let catalog_id = inner.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        inner.trailer.set("Root", catalog_id);
        inner.save(&doc_path).unwrap();

        let backend = Arc::new(MockBackend {
            calls: AtomicUsize::new(0),
        });
        let mut doc = LopdfDocument::load(&doc_path).unwrap();
        let mut op = OcrOperationImpl::new().with_backend(backend.clone());
        op.language = Some("en".to_string());
        let output_path = temp_dir.path().join("mock_out.pdf");
        op.output_path = Some(output_path.clone());

        op.execute(&mut doc).unwrap();
        assert_eq!(backend.calls.load(Ordering::SeqCst), 1);
        assert!(output_path.exists());

        let extracted = op.extracted_text.lock().unwrap().clone().unwrap_or_default();
        assert_eq!(extracted, "Hello World");
    }

    #[test]
    fn test_e2e_full_ocr_generation() {
        let input_path =
            std::path::PathBuf::from("/home/krushna/Downloads/I-140 approval notice.pdf");
        if !input_path.exists() {
            println!("Input file does not exist: {:?}", input_path);
            return;
        }
        let out_path =
            std::path::PathBuf::from("/home/krushna/Downloads/I-140_approval_notice_ocr.pdf");
        let mut doc = LopdfDocument::load(&input_path).unwrap();
        let mut op = OcrOperationImpl::new();
        op.output_path = Some(out_path.clone());
        let res = op.execute(&mut doc);
        assert!(res.is_ok(), "OCR operation failed: {:?}", res);
        assert!(out_path.exists(), "Output PDF was not created!");
        println!(">>> Successfully generated: {:?}", out_path);
    }

    #[test]
    fn test_parse_language_list() {
        assert_eq!(parse_language_list(None), Vec::<String>::new());
        assert_eq!(parse_language_list(Some("")), Vec::<String>::new());
        assert_eq!(parse_language_list(Some("   ")), Vec::<String>::new());
        assert_eq!(parse_language_list(Some("auto")), Vec::<String>::new());
        assert_eq!(parse_language_list(Some(" AUTO ")), Vec::<String>::new());
        assert_eq!(parse_language_list(Some("en")), vec!["en".to_string()]);
        assert_eq!(
            parse_language_list(Some("en+zh")),
            vec!["en".to_string(), "zh".to_string()]
        );
        assert_eq!(
            parse_language_list(Some("en, ja")),
            vec!["en".to_string(), "ja".to_string()]
        );
        assert_eq!(
            parse_language_list(Some(" EN + Zh , en ,  JA + zh ")),
            vec!["en".to_string(), "zh".to_string(), "ja".to_string()]
        );
    }

    #[test]
    fn test_resolve_script_models_fallback_order() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(root.join("rec.rten"), b"default_rec").unwrap();
        std::fs::write(root.join("ppocr_keys_v1.txt"), b"default_dict").unwrap();
        std::fs::write(root.join("rec_zh.onnx"), b"zh_rec").unwrap();
        std::fs::write(root.join("dict_zh.txt"), b"zh_dict").unwrap();

        let lookup = |name: &str| {
            let p = root.join(name);
            p.exists().then_some(p)
        };

        // Default (None) -> default rec + dict
        let (rec, dict) = resolve_script_models_with(None, lookup).unwrap();
        assert_eq!(rec.file_name().unwrap(), "rec.rten");
        assert_eq!(dict.file_name().unwrap(), "ppocr_keys_v1.txt");

        // Specific script present -> script-specific rec + dict
        let (rec_zh, dict_zh) = resolve_script_models_with(Some("zh"), lookup).unwrap();
        assert_eq!(rec_zh.file_name().unwrap(), "rec_zh.onnx");
        assert_eq!(dict_zh.file_name().unwrap(), "dict_zh.txt");

        // Specific script missing -> falls back to default rec + dict
        let (rec_ja, dict_ja) = resolve_script_models_with(Some("ja"), lookup).unwrap();
        assert_eq!(rec_ja.file_name().unwrap(), "rec.rten");
        assert_eq!(dict_ja.file_name().unwrap(), "ppocr_keys_v1.txt");
    }

    #[test]
    fn test_discover_installed_scripts_in_dir() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        // Default model should not be listed as a script-specific code
        std::fs::write(root.join("rec.rten"), b"default_rec").unwrap();
        std::fs::write(root.join("ppocr_keys_v1.txt"), b"default_dict").unwrap();
        // Script-specific models with matching dictionaries
        std::fs::write(root.join("rec_zh.onnx"), b"zh_rec").unwrap();
        std::fs::write(root.join("ppocr_keys_zh.txt"), b"zh_dict").unwrap();
        std::fs::write(root.join("rec_ja.rten"), b"ja_rec").unwrap();
        std::fs::write(root.join("dict_ja.txt"), b"ja_dict").unwrap();
        // Script-specific model without matching dictionary should be ignored
        std::fs::write(root.join("rec_ko.onnx"), b"ko_rec").unwrap();

        let scripts = discover_installed_scripts_in_dir(root);
        assert_eq!(scripts, vec!["ja".to_string(), "zh".to_string()]);
    }

    #[test]
    fn test_discover_installed_scripts_scans_user_data_dir() {
        let dir = tempfile::tempdir().unwrap();
        let ocr_dir = dir.path().join("paperpilot/models/ocr");
        std::fs::create_dir_all(&ocr_dir).unwrap();
        std::fs::write(ocr_dir.join("rec_hi.onnx"), b"hi_rec").unwrap();
        std::fs::write(ocr_dir.join("dict_hi.txt"), b"hi_dict").unwrap();

        let prev_xdg = std::env::var_os("XDG_DATA_HOME");
        unsafe {
            std::env::set_var("XDG_DATA_HOME", dir.path());
        }
        let scripts = discover_installed_scripts();
        unsafe {
            match prev_xdg {
                Some(v) => std::env::set_var("XDG_DATA_HOME", v),
                None => std::env::remove_var("XDG_DATA_HOME"),
            }
        }

        assert!(
            scripts.contains(&"hi".to_string()),
            "expected 'hi' in discovered scripts: {scripts:?}"
        );
    }

    #[test]
    fn test_merge_ocr_words_deduplicates_overlaps() {
        let w1 = OcrWord {
            text: "Hello".to_string(),
            frame: OcrBoundingBox {
                left: 10.0,
                top: 10.0,
                width: 50.0,
                height: 20.0,
            },
        };
        // Overlapping duplicate from second script pass
        let w1_dup = OcrWord {
            text: "Hel1o".to_string(),
            frame: OcrBoundingBox {
                left: 12.0,
                top: 10.0,
                width: 48.0,
                height: 20.0,
            },
        };
        // Non-overlapping word from second script pass
        let w2 = OcrWord {
            text: "世界".to_string(),
            frame: OcrBoundingBox {
                left: 80.0,
                top: 10.0,
                width: 40.0,
                height: 20.0,
            },
        };

        let merged = merge_ocr_words(vec![w1.clone(), w1_dup, w2.clone()]);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].text, "Hello");
        assert_eq!(merged[1].text, "世界");
    }

    #[cfg(not(target_arch = "wasm32"))]
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_ensure_script_model_downloaded_respects_offline_env() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        unsafe {
            std::env::set_var("PAPERPILOT_OCR_MODELS_DIR", dir.path());
            std::env::set_var("PAPERPILOT_OFFLINE", "1");
        }
        let res = ensure_script_model_downloaded("el");
        unsafe {
            std::env::remove_var("PAPERPILOT_OFFLINE");
            std::env::remove_var("PAPERPILOT_OCR_MODELS_DIR");
        }
        let err = res.expect_err("expected offline error when script model is missing");
        let msg = err.to_string();
        assert!(
            msg.contains("paperpilot ocr-setup --language el"),
            "unexpected error message: {msg}"
        );
        assert!(
            msg.contains("PAPERPILOT_OCR_MODELS_DIR"),
            "unexpected error message: {msg}"
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn test_ensure_script_model_downloaded_returns_ok_when_already_present() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("rec_hi.onnx"), b"dummy rec").unwrap();
        std::fs::write(dir.path().join("dict_hi.txt"), b"dummy dict").unwrap();
        unsafe {
            std::env::set_var("PAPERPILOT_OCR_MODELS_DIR", dir.path());
            std::env::set_var("PAPERPILOT_OFFLINE", "1");
        }
        let res = ensure_script_model_downloaded("hi");
        unsafe {
            std::env::remove_var("PAPERPILOT_OFFLINE");
            std::env::remove_var("PAPERPILOT_OCR_MODELS_DIR");
        }
        assert!(res.is_ok(), "expected Ok when model files exist locally: {res:?}");
    }
}
