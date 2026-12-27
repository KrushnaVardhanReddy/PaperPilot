use paperpilot_core::error::PdfError;
type Result<T> = std::result::Result<T, PdfError>;
use paperpilot_pdf::operations::script_models::{
    ensure_manifest_for_unknown_language, format_script_packs_list, parse_language_packs,
    refresh_script_manifest, ScriptManifest, ScriptModelPack,
};
use std::fs;
use std::path::{Path, PathBuf};

/// Resolve the target directory for OCR models.
///
/// Precedence: `--models-dir` > `PAPERPILOT_OCR_MODELS_DIR` > `$XDG_DATA_HOME/paperpilot/ocr_models` > `$HOME/.local/share/paperpilot/ocr_models`.
pub fn resolve_models_dir(override_dir: Option<&Path>) -> PathBuf {
    if let Some(dir) = override_dir {
        return dir.to_path_buf();
    }
    if let Ok(env_dir) = std::env::var("PAPERPILOT_OCR_MODELS_DIR") {
        let trimmed = env_dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("paperpilot").join("ocr_models");
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("paperpilot")
                .join("ocr_models");
        }
    }
    PathBuf::from(".paperpilot").join("ocr_models")
}

fn download_file(url: &str, dest: &Path) -> Result<()> {
    let response = reqwest::blocking::get(url)
        .map_err(|e| PdfError::Other(format!("Failed to request {}: {}", url, e)))?
        .error_for_status()
        .map_err(|e| PdfError::Other(format!("HTTP error downloading {}: {}", url, e)))?;
    let bytes = response.bytes().map_err(|e| {
        PdfError::Other(format!("Failed to read response body from {}: {}", url, e))
    })?;
    let tmp_path = dest.with_extension("tmp");
    fs::write(&tmp_path, &bytes).map_err(|e| {
        PdfError::Other(format!("Failed to write {}: {}", tmp_path.display(), e))
    })?;
    fs::rename(&tmp_path, dest).map_err(|e| {
        PdfError::Other(format!(
            "Failed to move {} to {}: {}",
            tmp_path.display(),
            dest.display(),
            e
        ))
    })?;
    Ok(())
}

fn install_pack(pack: &ScriptModelPack, models_dir: &Path) -> Result<()> {
    if pack.is_installed(models_dir) {
        println!(
            "  [skip] {} ({}) already installed in {}",
            pack.code,
            pack.name,
            models_dir.display()
        );
        return Ok(());
    }

    println!(
        "  [download] {} ({}, ~{} MB)...",
        pack.code, pack.name, pack.size_mb
    );
    let rec_dest = models_dir.join(pack.rec_filename);
    let dict_dest = models_dir.join(pack.dict_filename);

    download_file(&pack.rec_url(), &rec_dest)?;
    download_file(&pack.dict_url(), &dict_dest)?;

    println!(
        "  [ok] Installed {} -> {}, {}",
        pack.code, pack.rec_filename, pack.dict_filename
    );
    Ok(())
}

pub fn handle_ocr_setup(
    list: bool,
    language: Option<&str>,
    models_dir: Option<&Path>,
    refresh: bool,
    clear_cache: bool,
) -> Result<()> {
    let target_dir = resolve_models_dir(models_dir);

    if clear_cache {
        let removed = ScriptManifest::clear(&target_dir).map_err(PdfError::Other)?;
        if removed {
            println!("Cleared OCR script manifest cache in {}", target_dir.display());
        } else {
            println!("No OCR script manifest cache found in {}", target_dir.display());
        }
        if !list && !refresh && language.is_none() {
            return Ok(());
        }
    }

    if refresh {
        let manifest = refresh_script_manifest(&target_dir).map_err(PdfError::Other)?;
        println!(
            "Refreshed OCR script manifest ({} remote directories) in {}",
            manifest.directories.len(),
            target_dir.display()
        );
        if !list && language.is_none() {
            return Ok(());
        }
    }

    if list || language.is_none() {
        println!("OCR models directory: {}", target_dir.display());
        println!("{}", format_script_packs_list(Some(&target_dir)));
        return Ok(());
    }

    let langs = language.expect("checked above");
    let packs = match parse_language_packs(langs) {
        Ok(packs) => packs,
        Err(err) => {
            if let Some(manifest) = ensure_manifest_for_unknown_language(&target_dir) {
                return Err(PdfError::Other(format!(
                    "{err}. Available remote directories in manifest: {}",
                    manifest.directories.join(", ")
                )));
            }
            return Err(PdfError::Other(err));
        }
    };

    fs::create_dir_all(&target_dir).map_err(|e| {
        PdfError::Other(format!(
            "Failed to create OCR models directory {}: {}",
            target_dir.display(),
            e
        ))
    })?;

    println!("Installing OCR script packs into {}", target_dir.display());
    for pack in packs {
        install_pack(pack, &target_dir)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_models_dir_override() {
        let custom = PathBuf::from("/tmp/custom-ocr-models");
        assert_eq!(resolve_models_dir(Some(&custom)), custom);
    }

    #[test]
    fn test_handle_ocr_setup_list_succeeds() {
        let dir = tempfile::tempdir().expect("tempdir");
        handle_ocr_setup(true, None, Some(dir.path()), false, false).expect("list should succeed");
    }

    #[test]
    fn test_handle_ocr_setup_invalid_language_errors() {
        let dir = tempfile::tempdir().expect("tempdir");
        let err = handle_ocr_setup(false, Some("invalid_lang"), Some(dir.path()), false, false).unwrap_err();
        assert!(err.to_string().contains("Unknown script language code"));
    }
}
