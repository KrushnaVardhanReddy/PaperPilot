use std::path::PathBuf;

use paperpilot_pdf::operations::multiformat::to_markdown_bytes_with_pages;

fn read_fixture(rel_path: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel_path);
    std::fs::read(&path).unwrap_or_else(|e| panic!("failed to read fixture {}: {e}", path.display()))
}

#[test]
fn postext_senales_strips_repeating_header() {
    let bytes = read_fixture("../tests/fixtures/postext/senales.pdf");
    let md = to_markdown_bytes_with_pages(&bytes, Some("pdf"), None)
        .expect("to_markdown_bytes_with_pages should succeed for senales.pdf");

    let count = md
        .matches("SEÑALES 2020 · HACIA UNA CONTAMINACIÓN CERO EN EUROPA")
        .count();
    assert_eq!(
        count, 0,
        "Expected repeating header 'SEÑALES 2020 · HACIA UNA CONTAMINACIÓN CERO EN EUROPA' to be stripped, found {count} occurrences"
    );

    // Spec 219: standalone numeric page-number lines must be stripped
    for line in md.lines() {
        let trimmed = line.trim();
        let inner = trimmed
            .strip_prefix("**")
            .and_then(|s| s.strip_suffix("**"))
            .unwrap_or(trimmed);
        assert!(
            inner.is_empty() || !inner.chars().all(|c| c.is_ascii_digit()),
            "expected standalone numeric page-number line to be stripped in senales.pdf, found {trimmed:?}"
        );
    }
}

#[test]
fn postext_deep_sky_strips_repeating_header() {
    let bytes = read_fixture("../tests/fixtures/postext/deep-sky.pdf");
    let md = to_markdown_bytes_with_pages(&bytes, Some("pdf"), None)
        .expect("to_markdown_bytes_with_pages should succeed for deep-sky.pdf");

    let count = md.matches("CIELO PROFUNDO").count();
    assert_eq!(
        count, 0,
        "Expected repeating header 'CIELO PROFUNDO' to be stripped, found {count} occurrences"
    );

    // Spec 219: standalone numeric page-number lines must be stripped
    for line in md.lines() {
        let trimmed = line.trim();
        let inner = trimmed
            .strip_prefix("**")
            .and_then(|s| s.strip_suffix("**"))
            .unwrap_or(trimmed);
        assert!(
            inner.is_empty() || !inner.chars().all(|c| c.is_ascii_digit()),
            "expected standalone numeric page-number line to be stripped in deep-sky.pdf, found {trimmed:?}"
        );
    }
}
