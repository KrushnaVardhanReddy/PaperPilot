use assert_cmd::Command;
use std::path::Path;
use tempfile::tempdir;

#[test]
fn test_pdf_to_markdown_include_bbox_outputs_json() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/simple.pdf");
    assert!(fixture.exists(), "fixture missing: {}", fixture.display());

    let dir = tempdir().unwrap();
    let out = dir.path().join("out.json");

    let mut cmd = Command::cargo_bin("paperpilot").unwrap();
    cmd.args(["pdf-to-markdown", "--input"])
        .arg(&fixture)
        .args(["--include-bbox", "--output"])
        .arg(&out);

    cmd.assert().success();

    let content = std::fs::read_to_string(&out).unwrap();
    let json: serde_json::Value =
        serde_json::from_str(&content).expect("output with --include-bbox must be valid JSON");

    assert!(json.get("markdown").and_then(|v| v.as_str()).is_some());
    let bboxes = json
        .get("bboxes")
        .and_then(|v| v.as_array())
        .expect("expected bboxes array");
    assert!(!bboxes.is_empty(), "expected at least one bbox entry");

    let first = &bboxes[0];
    for key in ["page", "x", "y", "w", "h"] {
        assert!(
            first.get(key).is_some(),
            "missing bbox key '{key}' in {first}"
        );
    }
}
