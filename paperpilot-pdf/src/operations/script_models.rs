//! Shared registry of script-specific OCR recognition model packs.
//!
//! Each pack provides the recognition ONNX model (`rec_<lang>.onnx`) and
//! character dictionary (`dict_<lang>.txt`) used by `OcrsBackend`.

use std::path::Path;

/// Metadata for a downloadable script-specific OCR model pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptModelPack {
    /// Short language/script code (e.g. `"hi"`, `"ar"`, `"ko"`, `"ja"`, `"cyrillic"`, `"latin"`).
    pub code: &'static str,
    /// Human-readable name (e.g. `"Hindi (Devanagari)"`).
    pub name: &'static str,
    /// Script family name.
    pub script: &'static str,
    /// Recognition model filename expected in the OCR models directory.
    pub rec_filename: &'static str,
    /// Dictionary filename expected in the OCR models directory.
    pub dict_filename: &'static str,
    /// Download URL for the recognition model.
    pub rec_url: &'static str,
    /// Download URL for the dictionary file.
    pub dict_url: &'static str,
    /// Approximate combined download size in megabytes.
    pub size_mb: u32,
}

impl ScriptModelPack {
    /// Returns `true` if both `rec_filename` and `dict_filename` exist in `models_dir`.
    pub fn is_installed(&self, models_dir: &Path) -> bool {
        models_dir.join(self.rec_filename).is_file()
            && models_dir.join(self.dict_filename).is_file()
    }
}

/// Static registry of supported script-specific OCR model packs.
pub static SCRIPT_MODEL_PACKS: &[ScriptModelPack] = &[
    ScriptModelPack {
        code: "hi",
        name: "Hindi (Devanagari)",
        script: "Devanagari",
        rec_filename: "rec_hi.onnx",
        dict_filename: "dict_hi.txt",
        rec_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/devanagari/rec.onnx",
        dict_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/devanagari/dict.txt",
        size_mb: 12,
    },
    ScriptModelPack {
        code: "ar",
        name: "Arabic",
        script: "Arabic",
        rec_filename: "rec_ar.onnx",
        dict_filename: "dict_ar.txt",
        rec_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/arabic/rec.onnx",
        dict_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/arabic/dict.txt",
        size_mb: 12,
    },
    ScriptModelPack {
        code: "ko",
        name: "Korean (Hangul)",
        script: "Hangul",
        rec_filename: "rec_ko.onnx",
        dict_filename: "dict_ko.txt",
        rec_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/korean/rec.onnx",
        dict_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/korean/dict.txt",
        size_mb: 14,
    },
    ScriptModelPack {
        code: "ja",
        name: "Japanese",
        script: "Japanese",
        rec_filename: "rec_ja.onnx",
        dict_filename: "dict_ja.txt",
        rec_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/japan/rec.onnx",
        dict_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/japan/dict.txt",
        size_mb: 15,
    },
    ScriptModelPack {
        code: "cyrillic",
        name: "Cyrillic (Russian / Ukrainian / etc.)",
        script: "Cyrillic",
        rec_filename: "rec_cyrillic.onnx",
        dict_filename: "dict_cyrillic.txt",
        rec_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/cyrillic/rec.onnx",
        dict_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/cyrillic/dict.txt",
        size_mb: 11,
    },
    ScriptModelPack {
        code: "latin",
        name: "Latin (English / European)",
        script: "Latin",
        rec_filename: "rec_latin.onnx",
        dict_filename: "dict_latin.txt",
        rec_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/latin/rec.onnx",
        dict_url: "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/latin/dict.txt",
        size_mb: 10,
    },
];

/// Look up a script model pack by its code (case-insensitive).
pub fn find_script_pack(code: &str) -> Option<&'static ScriptModelPack> {
    let normalized = code.trim().to_ascii_lowercase();
    SCRIPT_MODEL_PACKS
        .iter()
        .find(|pack| pack.code == normalized)
}

/// Parse a comma- or `+`-separated `--language` string into validated `ScriptModelPack`s.
///
/// Deduplicates codes while preserving order. Returns an `Err` listing any unknown codes.
pub fn parse_language_packs(input: &str) -> Result<Vec<&'static ScriptModelPack>, String> {
    let mut packs = Vec::new();
    let mut unknown = Vec::new();

    for raw in input.split([',', '+']) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        match find_script_pack(trimmed) {
            Some(pack) => {
                if !packs.iter().any(|p: &&ScriptModelPack| p.code == pack.code) {
                    packs.push(pack);
                }
            }
            None => unknown.push(trimmed.to_string()),
        }
    }

    if !unknown.is_empty() {
        let supported: Vec<&str> = SCRIPT_MODEL_PACKS.iter().map(|p| p.code).collect();
        return Err(format!(
            "Unknown script language code(s): {}. Supported codes: {}",
            unknown.join(", "),
            supported.join(", ")
        ));
    }

    if packs.is_empty() {
        return Err("No script language codes provided.".to_string());
    }

    Ok(packs)
}

/// Format the script model packs table for `--list` output.
pub fn format_script_packs_list(models_dir: Option<&Path>) -> String {
    let mut lines = Vec::with_capacity(SCRIPT_MODEL_PACKS.len() + 2);
    lines.push("Available OCR script model packs:".to_string());
    for pack in SCRIPT_MODEL_PACKS {
        let status = match models_dir {
            Some(dir) if pack.is_installed(dir) => "installed",
            Some(_) => "not installed",
            None => "available",
        };
        lines.push(format!(
            "  {:<10} {:<38} ~{:>2} MB  [{}] ({}, {})",
            pack.code, pack.name, pack.size_mb, status, pack.rec_filename, pack.dict_filename
        ));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_find_script_pack_case_insensitive() {
        assert_eq!(find_script_pack("hi").map(|p| p.code), Some("hi"));
        assert_eq!(find_script_pack("HI").map(|p| p.code), Some("hi"));
        assert_eq!(find_script_pack(" cyrillic ").map(|p| p.code), Some("cyrillic"));
        assert!(find_script_pack("unknown_xyz").is_none());
    }

    #[test]
    fn test_parse_language_packs_valid_and_dedup() {
        let packs = parse_language_packs("hi, ar+HI").expect("valid packs");
        let codes: Vec<&str> = packs.iter().map(|p| p.code).collect();
        assert_eq!(codes, vec!["hi", "ar"]);
    }

    #[test]
    fn test_parse_language_packs_invalid_and_empty() {
        let err = parse_language_packs("hi,zz").unwrap_err();
        assert!(err.contains("zz"));
        assert!(err.contains("Supported codes"));

        let empty_err = parse_language_packs(" , + ").unwrap_err();
        assert!(empty_err.contains("No script language codes"));
    }

    #[test]
    fn test_format_script_packs_list_and_installed_status() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(dir.path().join("rec_hi.onnx"), b"fake").unwrap();
        fs::write(dir.path().join("dict_hi.txt"), b"fake").unwrap();

        let output = format_script_packs_list(Some(dir.path()));
        assert!(output.contains("hi"));
        assert!(output.contains("[installed]"));
        assert!(output.contains("[not installed]"));
    }
}
