use std::path::PathBuf;

use paperpilot_pdf::{
    PdfFingerprintOptions, pdf_fingerprint_embed_path, pdf_fingerprint_extract_path,
};

#[test]
fn e2e_fingerprint_multicolumn_footnotes() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("multicolumn_footnotes.pdf");

    let temp_dir = tempfile::tempdir().expect("create temp dir");
    let out_pdf = temp_dir.path().join("fingerprinted.pdf");

    let options = PdfFingerprintOptions {
        recipient_id: "recipient-42".to_string(),
        secret: Some("e2e-hmac-secret".to_string()),
        issued_at: Some("2026-12-19T20:16:12Z".to_string()),
        metadata: Some("leak-trace-e2e".to_string()),
    };

    pdf_fingerprint_embed_path(&fixture, &out_pdf, &options).expect("embed fingerprint");

    let payload = pdf_fingerprint_extract_path(&out_pdf, Some("e2e-hmac-secret"))
        .expect("extract fingerprint")
        .expect("fingerprint should be present");

    assert_eq!(payload.recipient_id, "recipient-42");
    assert!(payload.valid);
}
