//! Shared registry of script-specific OCR recognition model packs.
//!
//! Each pack provides the recognition ONNX model (`rec_<lang>.onnx`) and
//! character dictionary (`dict_<lang>.txt`) used by `OcrsBackend`.

use std::path::Path;

/// Default base URL for downloading script-specific OCR recognition models.
pub const DEFAULT_OCR_MODEL_BASE_URL: &str =
    "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages";

/// Hugging Face tree API URL for discovering available script model directories.
pub const DEFAULT_OCR_MANIFEST_API_URL: &str =
    "https://huggingface.co/api/models/monkt/paddleocr-onnx/tree/main/languages";

/// Filename of the local script manifest cache inside the OCR models directory.
pub const MANIFEST_FILENAME: &str = "script_manifest.json";

/// Time-to-live for the local script manifest cache (7 days in seconds).
pub const MANIFEST_TTL_SECS: u64 = 7 * 24 * 60 * 60;

/// Resolve the base URL for OCR model downloads.
///
/// Uses `PAPERPILOT_OCR_MODEL_BASE_URL` if set and non-empty, otherwise
/// falls back to `DEFAULT_OCR_MODEL_BASE_URL`. Trailing slashes are stripped.
pub fn resolve_model_base_url() -> String {
    if let Ok(val) = std::env::var("PAPERPILOT_OCR_MODEL_BASE_URL") {
        let trimmed = val.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    DEFAULT_OCR_MODEL_BASE_URL.to_string()
}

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
    /// Directory name under the model base URL (e.g. `"hindi"`, `"telugu"`).
    pub repo_dir: &'static str,
    /// Approximate combined download size in megabytes.
    pub size_mb: u32,
    /// Optional per-pack base URL override (e.g. for community/custom HuggingFace repos
    /// when a language is not hosted in `monkt/paddleocr-onnx`).
    /// Overridden by `PAPERPILOT_OCR_MODEL_BASE_URL` if that env var is set.
    pub base_url_override: Option<&'static str>,
}

impl ScriptModelPack {
    /// Returns `true` if both `rec_filename` and `dict_filename` exist in `models_dir`.
    pub fn is_installed(&self, models_dir: &Path) -> bool {
        models_dir.join(self.rec_filename).is_file()
            && models_dir.join(self.dict_filename).is_file()
    }

    /// Resolve the effective base URL for this pack.
    ///
    /// Precedence: `PAPERPILOT_OCR_MODEL_BASE_URL` env var > `base_url_override` > `DEFAULT_OCR_MODEL_BASE_URL`.
    fn effective_base_url(&self) -> String {
        if let Ok(val) = std::env::var("PAPERPILOT_OCR_MODEL_BASE_URL") {
            let trimmed = val.trim().trim_end_matches('/');
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        if let Some(override_url) = self.base_url_override {
            return override_url.trim().trim_end_matches('/').to_string();
        }
        DEFAULT_OCR_MODEL_BASE_URL.to_string()
    }

    /// Construct the download URL for the recognition model.
    pub fn rec_url(&self) -> String {
        self.rec_url_with_base(&self.effective_base_url())
    }

    /// Construct the download URL for the dictionary file.
    pub fn dict_url(&self) -> String {
        self.dict_url_with_base(&self.effective_base_url())
    }

    /// Construct the download URL for the recognition model using an explicit base URL.
    pub fn rec_url_with_base(&self, base_url: &str) -> String {
        format!("{}/{}/rec.onnx", base_url.trim_end_matches('/'), self.repo_dir)
    }

    /// Construct the download URL for the dictionary file using an explicit base URL.
    pub fn dict_url_with_base(&self, base_url: &str) -> String {
        format!("{}/{}/dict.txt", base_url.trim_end_matches('/'), self.repo_dir)
    }
}

/// Cached list of remote script directories from the model repository.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ScriptManifest {
    pub fetched_at_epoch_secs: u64,
    pub directories: Vec<String>,
}

impl ScriptManifest {
    /// Returns `true` if this manifest is older than `MANIFEST_TTL_SECS`.
    pub fn is_expired(&self, now_epoch_secs: u64) -> bool {
        now_epoch_secs.saturating_sub(self.fetched_at_epoch_secs) > MANIFEST_TTL_SECS
    }

    /// Load the cached manifest from `<models_dir>/script_manifest.json`, if present and valid.
    pub fn load(models_dir: &Path) -> Option<Self> {
        let path = models_dir.join(MANIFEST_FILENAME);
        let raw = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&raw).ok()
    }

    /// Atomically write this manifest to `<models_dir>/script_manifest.json`.
    pub fn save(&self, models_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(models_dir)
            .map_err(|e| format!("Failed to create {}: {e}", models_dir.display()))?;
        let path = models_dir.join(MANIFEST_FILENAME);
        let tmp_path = models_dir.join(format!("{MANIFEST_FILENAME}.tmp"));
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize script manifest: {e}"))?;
        std::fs::write(&tmp_path, json)
            .map_err(|e| format!("Failed to write {}: {e}", tmp_path.display()))?;
        std::fs::rename(&tmp_path, &path)
            .map_err(|e| format!("Failed to rename {}: {e}", path.display()))?;
        Ok(())
    }

    /// Remove `<models_dir>/script_manifest.json` if it exists. Returns `true` if removed.
    pub fn clear(models_dir: &Path) -> Result<bool, String> {
        let path = models_dir.join(MANIFEST_FILENAME);
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|e| format!("Failed to remove {}: {e}", path.display()))?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

fn is_offline_env() -> bool {
    std::env::var("PAPERPILOT_OFFLINE")
        .map(|v| {
            let t = v.trim();
            t == "1" || t.eq_ignore_ascii_case("true")
        })
        .unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn refresh_script_manifest(models_dir: &Path) -> Result<ScriptManifest, String> {
    if is_offline_env() {
        return Err(
            "Cannot refresh OCR script manifest while PAPERPILOT_OFFLINE is enabled.".to_string(),
        );
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {e}"))?;

    let resp = client
        .get(DEFAULT_OCR_MANIFEST_API_URL)
        .send()
        .map_err(|e| format!("Failed to fetch OCR script manifest: {e}"))?
        .error_for_status()
        .map_err(|e| format!("HTTP error fetching OCR script manifest: {e}"))?;

    #[derive(serde::Deserialize)]
    struct TreeEntry {
        #[serde(rename = "type")]
        entry_type: String,
        path: String,
    }

    let entries: Vec<TreeEntry> = resp
        .json()
        .map_err(|e| format!("Failed to parse OCR script manifest JSON: {e}"))?;

    let mut directories: Vec<String> = entries
        .into_iter()
        .filter(|e| e.entry_type == "directory")
        .filter_map(|e| e.path.rsplit('/').next().map(|s| s.to_string()))
        .collect();
    directories.sort();
    directories.dedup();

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let manifest = ScriptManifest {
        fetched_at_epoch_secs: now,
        directories,
    };
    manifest.save(models_dir)?;
    Ok(manifest)
}

/// Return a valid (non-expired) cached manifest, or refresh it if missing/expired and online.
#[cfg(not(target_arch = "wasm32"))]
pub fn ensure_manifest_for_unknown_language(models_dir: &Path) -> Option<ScriptManifest> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    if let Some(cached) = ScriptManifest::load(models_dir) {
        if !cached.is_expired(now) {
            return Some(cached);
        }
    }

    if is_offline_env() {
        return None;
    }

    refresh_script_manifest(models_dir).ok()
}

/// Static registry of supported script-specific OCR model packs.
pub static SCRIPT_MODEL_PACKS: &[ScriptModelPack] = &[
    ScriptModelPack {
        code: "hi",
        name: "Hindi (Devanagari)",
        script: "Devanagari",
        rec_filename: "rec_hi.onnx",
        dict_filename: "dict_hi.txt",
        repo_dir: "hindi",
        size_mb: 12,
        base_url_override: None,
    },
    ScriptModelPack {
        code: "ar",
        name: "Arabic",
        script: "Arabic",
        rec_filename: "rec_ar.onnx",
        dict_filename: "dict_ar.txt",
        repo_dir: "arabic",
        size_mb: 12,
        base_url_override: None,
    },
    ScriptModelPack {
        code: "ko",
        name: "Korean (Hangul)",
        script: "Hangul",
        rec_filename: "rec_ko.onnx",
        dict_filename: "dict_ko.txt",
        repo_dir: "korean",
        size_mb: 14,
        base_url_override: None,
    },
    ScriptModelPack {
        code: "ja",
        name: "Japanese",
        script: "Japanese",
        rec_filename: "rec_ja.onnx",
        dict_filename: "dict_ja.txt",
        repo_dir: "chinese",
        size_mb: 15,
        base_url_override: None,
    },
    ScriptModelPack {
        code: "cyrillic",
        name: "Cyrillic (Russian / Ukrainian / etc.)",
        script: "Cyrillic",
        rec_filename: "rec_cyrillic.onnx",
        dict_filename: "dict_cyrillic.txt",
        repo_dir: "eslav",
        size_mb: 11,
        base_url_override: None,
    },
    ScriptModelPack {
        code: "latin",
        name: "Latin (English / European)",
        script: "Latin",
        rec_filename: "rec_latin.onnx",
        dict_filename: "dict_latin.txt",
        repo_dir: "latin",
        size_mb: 10,
        base_url_override: None,
    },
    ScriptModelPack {
        code: "te",
        name: "Telugu",
        script: "Telugu",
        rec_filename: "rec_te.onnx",
        dict_filename: "dict_te.txt",
        repo_dir: "telugu",
        size_mb: 12,
        base_url_override: None,
    },
    ScriptModelPack {
        code: "ta",
        name: "Tamil",
        script: "Tamil",
        rec_filename: "rec_ta.onnx",
        dict_filename: "dict_ta.txt",
        repo_dir: "tamil",
        size_mb: 12,
        base_url_override: None,
    },
    ScriptModelPack {
        code: "th",
        name: "Thai",
        script: "Thai",
        rec_filename: "rec_th.onnx",
        dict_filename: "dict_th.txt",
        repo_dir: "thai",
        size_mb: 12,
        base_url_override: None,
    },
    ScriptModelPack {
        code: "el",
        name: "Greek",
        script: "Greek",
        rec_filename: "rec_el.onnx",
        dict_filename: "dict_el.txt",
        repo_dir: "greek",
        size_mb: 11,
        base_url_override: None,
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

    #[test]
    fn test_dynamic_url_construction_and_override() {
        let hi = find_script_pack("hi").expect("hi pack");
        assert_eq!(
            hi.rec_url_with_base("https://mirror.example.com/ocr/"),
            "https://mirror.example.com/ocr/hindi/rec.onnx"
        );
        assert_eq!(
            hi.dict_url_with_base("https://mirror.example.com/ocr"),
            "https://mirror.example.com/ocr/hindi/dict.txt"
        );

        let prev = std::env::var("PAPERPILOT_OCR_MODEL_BASE_URL").ok();
        unsafe {
            std::env::set_var(
                "PAPERPILOT_OCR_MODEL_BASE_URL",
                "https://custom.cdn.local/models/",
            );
        }
        assert_eq!(
            resolve_model_base_url(),
            "https://custom.cdn.local/models"
        );
        assert_eq!(
            hi.rec_url(),
            "https://custom.cdn.local/models/hindi/rec.onnx"
        );
        unsafe {
            match prev {
                Some(v) => std::env::set_var("PAPERPILOT_OCR_MODEL_BASE_URL", v),
                None => std::env::remove_var("PAPERPILOT_OCR_MODEL_BASE_URL"),
            }
        }
    }

    #[test]
    fn test_script_manifest_ttl_save_load_and_clear() {
        let dir = tempfile::tempdir().expect("tempdir");
        let manifest = ScriptManifest {
            fetched_at_epoch_secs: 1_000_000,
            directories: vec!["arabic".to_string(), "hindi".to_string()],
        };
        assert!(!manifest.is_expired(1_000_000 + MANIFEST_TTL_SECS));
        assert!(manifest.is_expired(1_000_000 + MANIFEST_TTL_SECS + 1));

        manifest.save(dir.path()).expect("save manifest");
        let loaded = ScriptManifest::load(dir.path()).expect("load manifest");
        assert_eq!(loaded, manifest);

        assert!(ScriptManifest::clear(dir.path()).expect("clear manifest"));
        assert!(!ScriptManifest::clear(dir.path()).expect("clear again"));
        assert!(ScriptManifest::load(dir.path()).is_none());
    }

    #[test]
    fn test_base_url_override() {
        let prev = std::env::var("PAPERPILOT_OCR_MODEL_BASE_URL").ok();
        unsafe {
            std::env::remove_var("PAPERPILOT_OCR_MODEL_BASE_URL");
        }
        let custom_pack = ScriptModelPack {
            code: "bn",
            name: "Bengali",
            script: "Bengali",
            rec_filename: "rec_bn.onnx",
            dict_filename: "dict_bn.txt",
            repo_dir: "bengali",
            size_mb: 12,
            base_url_override: Some("https://huggingface.co/paperpilot/paddleocr-extra/resolve/main/languages/"),
        };
        assert_eq!(
            custom_pack.rec_url(),
            "https://huggingface.co/paperpilot/paddleocr-extra/resolve/main/languages/bengali/rec.onnx"
        );
        assert_eq!(
            custom_pack.dict_url(),
            "https://huggingface.co/paperpilot/paddleocr-extra/resolve/main/languages/bengali/dict.txt"
        );

        unsafe {
            std::env::set_var("PAPERPILOT_OCR_MODEL_BASE_URL", "https://mirror.local/ocr");
        }
        assert_eq!(
            custom_pack.rec_url(),
            "https://mirror.local/ocr/bengali/rec.onnx"
        );

        unsafe {
            match prev {
                Some(v) => std::env::set_var("PAPERPILOT_OCR_MODEL_BASE_URL", v),
                None => std::env::remove_var("PAPERPILOT_OCR_MODEL_BASE_URL"),
            }
        }
    }
}
