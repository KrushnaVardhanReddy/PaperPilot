use crate::operations::ocr::{find_model, preprocess_for_ocr};
use paperpilot_core::error::PdfError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OcrImageOptions {
    pub language: Option<String>,
}

/// Extract text directly from PNG/JPEG (or any supported image) bytes using local OCR.
pub fn ocr_image_bytes(
    input_bytes: &[u8],
    _options: &OcrImageOptions,
) -> Result<String, PdfError> {
    if input_bytes.is_empty() {
        return Err(PdfError::InvalidInput("Input image bytes are empty".to_string()));
    }

    let img = image::load_from_memory(input_bytes)
        .map_err(|e| PdfError::InvalidInput(format!("Failed to decode image: {e}")))?;

    let processed = preprocess_for_ocr(img);
    let rgb_img = processed.to_rgb8();
    let mut img_bytes: Vec<u8> = Vec::new();
    image::DynamicImage::ImageRgb8(rgb_img)
        .write_to(&mut std::io::Cursor::new(&mut img_bytes), image::ImageFormat::Jpeg)
        .map_err(|e| PdfError::Other(format!("Failed to encode image for OCR: {e}")))?;

    let det_path = find_model("det.rten").or_else(|| find_model("det.onnx"));
    let rec_path = find_model("rec.rten").or_else(|| find_model("rec.onnx"));
    let dict_path = find_model("ppocr_keys_v1.txt").or_else(|| find_model("dict.txt"));

    let (Some(det), Some(rec), Some(dict)) = (det_path, rec_path, dict_path) else {
        return Err(PdfError::Other(
            "OCR models not found (det.rten, rec.rten, ppocr_keys_v1.txt)".to_string(),
        ));
    };

    let config = rusto::config::InitializeConfig::ppv4(det, rec, dict);
    let mut engine = rusto::RustO::initialize(config)
        .map_err(|e| PdfError::Other(format!("Failed to initialize OCR engine: {e:?}")))?;

    let run_options = rusto::OcrRunOptions {
        output: rusto::rusto_ocr::OutputGranularity::Lines,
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

    let results = match engine.detect_text(
        &rusto::rusto_ocr::ImageSource::Bytes(img_bytes),
        &run_options,
    ) {
        Ok(rusto::rusto_ocr::DetectTextResult::Structured(results)) => results,
        Ok(_) => return Ok(String::new()),
        Err(e) => {
            return Err(PdfError::Other(format!("OCR failed: {e:?}")));
        }
    };

    let lines: Vec<String> = results
        .into_iter()
        .map(|r| r.text.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();

    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ocr_image_empty_document() {
        let options = OcrImageOptions::default();
        let bytes = vec![];
        let result = ocr_image_bytes(&bytes, &options);
        assert!(result.is_err());
    }
}
