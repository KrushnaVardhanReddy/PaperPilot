use crate::operations::ocr::{
    preprocess_for_ocr, OcrBackend, OcrOptions, OcrsBackend,
};
use paperpilot_core::error::PdfError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OcrImageOptions {
    pub language: Option<String>,
}

/// Extract text directly from PNG/JPEG (or any supported image) bytes using local OCR.
pub fn ocr_image_bytes(
    input_bytes: &[u8],
    options: &OcrImageOptions,
) -> Result<String, PdfError> {
    if input_bytes.is_empty() {
        return Err(PdfError::InvalidInput("Input image bytes are empty".to_string()));
    }

    let backend = OcrsBackend::new()?;
    ocr_image_bytes_with_backend(input_bytes, options, &backend)
}

/// Extract text from image bytes using the provided [`OcrBackend`], forwarding `options.language`.
pub fn ocr_image_bytes_with_backend(
    input_bytes: &[u8],
    options: &OcrImageOptions,
    backend: &dyn OcrBackend,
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

    let ocr_options = OcrOptions {
        language: options.language.clone(),
    };
    let result = backend.recognize_image(&img_bytes, &ocr_options)?;

    let words: Vec<String> = result
        .words
        .into_iter()
        .map(|w| w.text.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();

    Ok(words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operations::ocr::{OcrBackend, OcrBoundingBox, OcrOptions, OcrResult, OcrWord};
    use paperpilot_core::error::OperationResult;
    use std::sync::Mutex;

    struct RecordingBackend {
        seen_languages: Mutex<Vec<Option<String>>>,
    }

    impl OcrBackend for RecordingBackend {
        fn name(&self) -> &str {
            "recording"
        }

        fn recognize_image(
            &self,
            _image_bytes: &[u8],
            options: &OcrOptions,
        ) -> OperationResult<OcrResult> {
            self.seen_languages
                .lock()
                .unwrap()
                .push(options.language.clone());
            Ok(OcrResult {
                words: vec![OcrWord {
                    text: "hello".to_string(),
                    frame: OcrBoundingBox {
                        left: 0.0,
                        top: 0.0,
                        width: 10.0,
                        height: 10.0,
                    },
                }],
            })
        }
    }

    #[test]
    fn test_ocr_image_empty_document() {
        let options = OcrImageOptions::default();
        let bytes = vec![];
        let result = ocr_image_bytes(&bytes, &options);
        assert!(result.is_err());
    }

    #[test]
    fn test_ocr_image_forwards_language_to_backend() {
        let img = image::DynamicImage::new_rgb8(16, 16);
        let mut png_bytes = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut png_bytes), image::ImageFormat::Png)
            .unwrap();

        let backend = RecordingBackend {
            seen_languages: Mutex::new(Vec::new()),
        };
        let options = OcrImageOptions {
            language: Some("en+hi".to_string()),
        };

        let text = ocr_image_bytes_with_backend(&png_bytes, &options, &backend).unwrap();
        assert_eq!(text, "hello");
        assert_eq!(
            backend.seen_languages.lock().unwrap().as_slice(),
            &[Some("en+hi".to_string())]
        );
    }
}
