//! Steganographic PDF fingerprinting (`pdf_fingerprint`).
//!
//! Embeds an invisible recipient/leak-tracing fingerprint (with optional
//! HMAC-SHA256 authentication tag) into a PDF's structure without altering
//! visible rendering.

use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64_STANDARD};
use lopdf::{Dictionary, Document, Object, Stream};
use paperpilot_core::error::PdfError;

type Result<T> = std::result::Result<T, PdfError>;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const CATALOG_KEY: &[u8] = b"PPFingerprint";

/// Options for embedding a steganographic fingerprint into a PDF.
#[derive(Debug, Clone, Default)]
pub struct PdfFingerprintOptions {
    /// Recipient identifier (e.g., user ID, email, or leak-tracing token).
    pub recipient_id: String,
    /// Optional secret key for computing an HMAC-SHA256 integrity tag.
    pub secret: Option<String>,
    /// Optional ISO-8601 issuance timestamp.
    pub issued_at: Option<String>,
    /// Optional custom metadata string.
    pub metadata: Option<String>,
}

/// Extracted fingerprint payload and verification status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfFingerprintPayload {
    /// Recipient identifier.
    pub recipient_id: String,
    /// Optional issuance timestamp.
    pub issued_at: Option<String>,
    /// Optional custom metadata string.
    pub metadata: Option<String>,
    /// Optional hex-encoded HMAC-SHA256 tag.
    pub tag: Option<String>,
    /// Whether the fingerprint passed verification.
    #[serde(default)]
    pub valid: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredFingerprint {
    recipient_id: String,
    issued_at: Option<String>,
    metadata: Option<String>,
    tag: Option<String>,
}

fn hmac_sha256_hex(secret: &[u8], message: &[u8]) -> String {
    const BLOCK_SIZE: usize = 64;
    let mut key_block = [0u8; BLOCK_SIZE];
    if secret.len() > BLOCK_SIZE {
        let digest = Sha256::digest(secret);
        key_block[..32].copy_from_slice(&digest);
    } else {
        key_block[..secret.len()].copy_from_slice(secret);
    }

    let mut ipad = [0x36u8; BLOCK_SIZE];
    let mut opad = [0x5cu8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        ipad[i] ^= key_block[i];
        opad[i] ^= key_block[i];
    }

    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(message);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    let outer_hash = outer.finalize();

    let mut hex = String::with_capacity(64);
    for byte in outer_hash {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}

fn canonical_signing_message(
    recipient_id: &str,
    issued_at: Option<&str>,
    metadata: Option<&str>,
) -> Vec<u8> {
    format!(
        "{}\n{}\n{}",
        recipient_id,
        issued_at.unwrap_or(""),
        metadata.unwrap_or("")
    )
    .into_bytes()
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Embeds a steganographic fingerprint into PDF bytes without altering visible rendering.
pub fn pdf_fingerprint_embed_bytes(
    pdf_bytes: &[u8],
    options: &PdfFingerprintOptions,
) -> Result<Vec<u8>> {
    if options.recipient_id.is_empty() {
        return Err(PdfError::InvalidInput(
            "recipient_id cannot be empty".to_string(),
        ));
    }

    let mut doc = crate::operations::repair::RepairOperation::load_document_resilient(pdf_bytes)
        .map_err(|e| PdfError::InvalidInput(format!("failed to load PDF: {e}")))?;

    let tag = options.secret.as_deref().map(|secret| {
        let msg = canonical_signing_message(
            &options.recipient_id,
            options.issued_at.as_deref(),
            options.metadata.as_deref(),
        );
        hmac_sha256_hex(secret.as_bytes(), &msg)
    });

    let stored = StoredFingerprint {
        recipient_id: options.recipient_id.clone(),
        issued_at: options.issued_at.clone(),
        metadata: options.metadata.clone(),
        tag,
    };

    let json = serde_json::to_vec(&stored)
        .map_err(|e| PdfError::InvalidInput(format!("failed to serialize fingerprint: {e}")))?;
    let encoded = BASE64_STANDARD.encode(json).into_bytes();

    let mut stream_dict = Dictionary::new();
    stream_dict.set("Type", Object::Name(b"PaperPilotFingerprint".to_vec()));
    stream_dict.set("Subtype", Object::Name(b"ApplicationData".to_vec()));
    let stream = Stream::new(stream_dict, encoded);
    let stream_id = doc.add_object(Object::Stream(stream));

    let catalog_id = doc
        .trailer
        .get(b"Root")
        .and_then(|o| o.as_reference())
        .map_err(|e| PdfError::InvalidInput(format!("missing PDF Root catalog: {e}")))?;

    let old_stream_id = doc
        .get_object(catalog_id)
        .and_then(|o| o.as_dict())
        .ok()
        .and_then(|d| d.get(CATALOG_KEY).ok())
        .and_then(|o| o.as_reference().ok());

    let catalog = doc
        .get_object_mut(catalog_id)
        .and_then(|o| o.as_dict_mut())
        .map_err(|e| PdfError::InvalidInput(format!("invalid PDF Root catalog: {e}")))?;
    catalog.set(CATALOG_KEY, Object::Reference(stream_id));

    if let Some(old_id) = old_stream_id {
        doc.objects.remove(&old_id);
    }

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| PdfError::InvalidInput(format!("failed to save fingerprinted PDF: {e}")))?;
    Ok(out)
}

/// Extracts and verifies a steganographic fingerprint from PDF bytes.
///
/// Returns `Ok(None)` if the PDF does not contain a fingerprint.
pub fn pdf_fingerprint_extract_bytes(
    pdf_bytes: &[u8],
    secret: Option<&str>,
) -> Result<Option<PdfFingerprintPayload>> {
    let doc = Document::load_mem(pdf_bytes)
        .map_err(|e| PdfError::InvalidInput(format!("failed to load PDF: {e}")))?;

    let catalog_id = doc
        .trailer
        .get(b"Root")
        .and_then(|o| o.as_reference())
        .map_err(|e| PdfError::InvalidInput(format!("missing PDF Root catalog: {e}")))?;

    let catalog = doc
        .get_object(catalog_id)
        .and_then(|o| o.as_dict())
        .map_err(|e| PdfError::InvalidInput(format!("invalid PDF Root catalog: {e}")))?;

    let Ok(fp_ref) = catalog.get(CATALOG_KEY) else {
        return Ok(None);
    };

    let stream = match fp_ref {
        Object::Reference(id) => doc
            .get_object(*id)
            .and_then(|o| o.as_stream())
            .map_err(|e| {
                PdfError::InvalidInput(format!("invalid fingerprint stream: {e}"))
            })?,
        Object::Stream(s) => s,
        _ => {
            return Err(PdfError::InvalidInput(
                "unexpected fingerprint object type".to_string(),
            ));
        }
    };

    let raw_bytes = stream
        .decompressed_content()
        .unwrap_or_else(|_| stream.content.clone());
    let decoded = BASE64_STANDARD.decode(&raw_bytes).map_err(|e| {
        PdfError::InvalidInput(format!("invalid base64 fingerprint payload: {e}"))
    })?;
    let stored: StoredFingerprint = serde_json::from_slice(&decoded).map_err(|e| {
        PdfError::InvalidInput(format!("invalid JSON fingerprint payload: {e}"))
    })?;

    let valid = match (secret, stored.tag.as_deref()) {
        (Some(sec), Some(tag)) => {
            let msg = canonical_signing_message(
                &stored.recipient_id,
                stored.issued_at.as_deref(),
                stored.metadata.as_deref(),
            );
            let expected = hmac_sha256_hex(sec.as_bytes(), &msg);
            constant_time_eq(expected.as_bytes(), tag.as_bytes())
        }
        (Some(_), None) => false,
        (None, _) => true,
    };

    Ok(Some(PdfFingerprintPayload {
        recipient_id: stored.recipient_id,
        issued_at: stored.issued_at,
        metadata: stored.metadata,
        tag: stored.tag,
        valid,
    }))
}

/// Embeds a steganographic fingerprint into a PDF file on disk.
pub fn pdf_fingerprint_embed_path(
    input_path: &Path,
    output_path: &Path,
    options: &PdfFingerprintOptions,
) -> Result<()> {
    let bytes = std::fs::read(input_path).map_err(|e| {
        PdfError::InvalidInput(format!(
            "failed to read {}: {e}",
            input_path.display()
        ))
    })?;
    let out = pdf_fingerprint_embed_bytes(&bytes, options)?;
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output_path)
        .map_err(|e| {
            PdfError::InvalidInput(format!(
                "failed to create {}: {e}",
                output_path.display()
            ))
        })?;
    if let Err(e) = file.write_all(&out) {
        drop(file);
        let _ = std::fs::remove_file(output_path);
        return Err(PdfError::InvalidInput(format!(
            "failed to write {}: {e}",
            output_path.display()
        )));
    }
    Ok(())
}

/// Extracts and verifies a steganographic fingerprint from a PDF file on disk.
pub fn pdf_fingerprint_extract_path(
    input_path: &Path,
    secret: Option<&str>,
) -> Result<Option<PdfFingerprintPayload>> {
    let bytes = std::fs::read(input_path).map_err(|e| {
        PdfError::InvalidInput(format!(
            "failed to read {}: {e}",
            input_path.display()
        ))
    })?;
    pdf_fingerprint_extract_bytes(&bytes, secret)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{Dictionary, Document, Object, content::Content};

    fn minimal_pdf_bytes() -> Vec<u8> {
        let mut doc = Document::with_version("1.4");
        let pages_id = doc.new_object_id();
        let content_id = doc.add_object(Object::Stream(Stream::new(
            Dictionary::new(),
            Content { operations: vec![] }.encode().unwrap(),
        )));
        let mut page = Dictionary::new();
        page.set("Type", Object::Name(b"Page".to_vec()));
        page.set("Parent", Object::Reference(pages_id));
        page.set(
            "MediaBox",
            Object::Array(vec![0.into(), 0.into(), 612.into(), 792.into()]),
        );
        page.set("Contents", Object::Reference(content_id));
        let page_id = doc.add_object(Object::Dictionary(page));

        let mut pages = Dictionary::new();
        pages.set("Type", Object::Name(b"Pages".to_vec()));
        pages.set("Kids", Object::Array(vec![Object::Reference(page_id)]));
        pages.set("Count", Object::Integer(1));
        doc.objects.insert(pages_id, Object::Dictionary(pages));

        let mut catalog = Dictionary::new();
        catalog.set("Type", Object::Name(b"Catalog".to_vec()));
        catalog.set("Pages", Object::Reference(pages_id));
        let catalog_id = doc.add_object(Object::Dictionary(catalog));
        doc.trailer.set("Root", Object::Reference(catalog_id));

        let mut buf = Vec::new();
        doc.save_to(&mut buf).unwrap();
        buf
    }

    #[test]
    fn round_trip_embed_and_extract() {
        let pdf = minimal_pdf_bytes();
        let opts = PdfFingerprintOptions {
            recipient_id: "alice@example.com".to_string(),
            secret: Some("super-secret-key".to_string()),
            issued_at: Some("2026-12-19T00:00:00Z".to_string()),
            metadata: Some("internal-review".to_string()),
        };
        let fingerprinted = pdf_fingerprint_embed_bytes(&pdf, &opts).unwrap();
        let extracted = pdf_fingerprint_extract_bytes(&fingerprinted, Some("super-secret-key"))
            .unwrap()
            .expect("expected fingerprint payload");

        assert_eq!(extracted.recipient_id, "alice@example.com");
        assert_eq!(
            extracted.issued_at.as_deref(),
            Some("2026-12-19T00:00:00Z")
        );
        assert_eq!(extracted.metadata.as_deref(), Some("internal-review"));
        assert!(extracted.tag.is_some());
        assert!(extracted.valid);
    }

    #[test]
    fn unfingerprinted_pdf_returns_none() {
        let pdf = minimal_pdf_bytes();
        let extracted = pdf_fingerprint_extract_bytes(&pdf, None).unwrap();
        assert!(extracted.is_none());
    }

    #[test]
    fn wrong_secret_returns_invalid() {
        let pdf = minimal_pdf_bytes();
        let opts = PdfFingerprintOptions {
            recipient_id: "bob@example.com".to_string(),
            secret: Some("correct-secret".to_string()),
            ..Default::default()
        };
        let fingerprinted = pdf_fingerprint_embed_bytes(&pdf, &opts).unwrap();
        let extracted = pdf_fingerprint_extract_bytes(&fingerprinted, Some("wrong-secret"))
            .unwrap()
            .expect("expected fingerprint payload");

        assert_eq!(extracted.recipient_id, "bob@example.com");
        assert!(!extracted.valid);
    }
}
