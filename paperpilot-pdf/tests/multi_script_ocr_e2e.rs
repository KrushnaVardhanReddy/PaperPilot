use std::collections::HashSet;

use paperpilot_core::error::PdfError;
use paperpilot_pdf::operations::ocr::{
    parse_language_list, OcrBackend, OcrBoundingBox, OcrOptions, OcrResult, OcrWord,
};
use paperpilot_pdf::operations::script_models::{parse_language_packs, SCRIPT_MODEL_PACKS};

struct RecordingOcrBackend {
    expected_language: String,
}

impl OcrBackend for RecordingOcrBackend {
    fn name(&self) -> &str {
        "recording-mock"
    }

    fn recognize_image(
        &self,
        image_bytes: &[u8],
        options: &OcrOptions,
    ) -> Result<OcrResult, PdfError> {
        assert_eq!(options.language.as_deref(), Some(self.expected_language.as_str()));
        assert!(!image_bytes.is_empty());
        Ok(OcrResult {
            words: vec![OcrWord {
                text: format!("ok:{}", self.expected_language),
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
fn test_script_model_packs_registry_integrity() {
    assert!(!SCRIPT_MODEL_PACKS.is_empty());

    let mut codes = HashSet::new();
    let mut rec_filenames = HashSet::new();
    let mut dict_filenames = HashSet::new();

    for pack in SCRIPT_MODEL_PACKS {
        assert!(!pack.code.trim().is_empty(), "empty code in SCRIPT_MODEL_PACKS");
        assert!(!pack.name.trim().is_empty(), "empty name for {}", pack.code);
        assert!(!pack.script.trim().is_empty(), "empty script for {}", pack.code);
        let rec_url = pack.rec_url();
        assert!(
            rec_url.starts_with("https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/")
                && rec_url.ends_with("/rec.onnx"),
            "unexpected rec_url for {}: {}",
            pack.code,
            rec_url
        );
        let dict_url = pack.dict_url();
        assert!(
            dict_url.starts_with("https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/")
                && dict_url.ends_with("/dict.txt"),
            "unexpected dict_url for {}: {}",
            pack.code,
            dict_url
        );
        assert!(pack.size_mb > 0, "size_mb must be > 0 for {}", pack.code);

        assert!(codes.insert(pack.code), "duplicate code: {}", pack.code);
        assert!(
            rec_filenames.insert(pack.rec_filename),
            "duplicate rec_filename: {}",
            pack.rec_filename
        );
        assert!(
            dict_filenames.insert(pack.dict_filename),
            "duplicate dict_filename: {}",
            pack.dict_filename
        );
    }
}

#[test]
fn test_parse_language_packs_multi_script() {
    let packs = parse_language_packs("hi+te+ta+th+el+ar+ko+ja+cyrillic+latin")
        .expect("all script codes should parse");
    let codes: Vec<&str> = packs.iter().map(|p| p.code).collect();
    assert_eq!(
        codes,
        vec!["hi", "te", "ta", "th", "el", "ar", "ko", "ja", "cyrillic", "latin"]
    );
}

#[test]
fn test_ocr_backend_multi_script_language_forwarding() {
    let multi_lang = "en+hi+te+ta+ar+ko+ja+cyrillic+latin";
    let parsed = parse_language_list(Some(multi_lang));
    assert_eq!(
        parsed,
        vec!["en", "hi", "te", "ta", "ar", "ko", "ja", "cyrillic", "latin"]
    );

    let backend = RecordingOcrBackend {
        expected_language: multi_lang.to_string(),
    };
    let options = OcrOptions {
        language: Some(multi_lang.to_string()),
    };
    let dummy_png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
    let result = backend
        .recognize_image(dummy_png, &options)
        .expect("OcrBackend should forward multi-script language");
    assert_eq!(result.words.len(), 1);
    assert_eq!(result.words[0].text, format!("ok:{multi_lang}"));
}
