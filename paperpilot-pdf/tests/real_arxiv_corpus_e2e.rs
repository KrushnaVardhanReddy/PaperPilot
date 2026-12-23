use std::collections::HashSet;
use std::path::PathBuf;

use paperpilot_pdf::operations::figure_captions::extract_figure_captions_bytes;
use paperpilot_pdf::operations::math_latex::extract_equations_bytes;
use paperpilot_pdf::operations::multiformat::{
    to_markdown_bytes_with_pages, to_markdown_with_full_options,
};
use paperpilot_pdf::operations::table::{extract_tables_bytes, TableExtractOptions};
use paperpilot_pdf::operations::to_tree::{to_tree_bytes, ToTreeOptions};
use serde_json::Value;

fn read_fixture(rel_path: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel_path);
    std::fs::read(&path).unwrap_or_else(|e| panic!("failed to read fixture {}: {e}", path.display()))
}

fn count_standalone_arxiv_stamps(markdown: &str) -> usize {
    markdown
        .lines()
        .filter(|line| line.trim_start().starts_with("arXiv:"))
        .count()
}

fn is_placeholder_page_bbox(bbox: &[f32; 4]) -> bool {
    (bbox[0] - 0.0).abs() < 0.01
        && (bbox[1] - 0.0).abs() < 0.01
        && (bbox[2] - 612.0).abs() < 0.01
        && (bbox[3] - 792.0).abs() < 0.01
}

#[test]
fn attention_is_all_you_need_full_markdown_equations_figures() {
    let bytes = read_fixture("../tests/fixtures/math/1706.03762.pdf");
    let raw_json = to_markdown_with_full_options(&bytes, Some("pdf"), true, true, true)
        .expect("to_markdown_with_full_options should succeed for 1706.03762.pdf");
    let parsed: Value =
        serde_json::from_str(&raw_json).expect("output should be valid JSON with metadata");

    let markdown = parsed
        .get("markdown")
        .and_then(Value::as_str)
        .expect("JSON should contain string key 'markdown'");
    let bboxes = parsed
        .get("bboxes")
        .and_then(Value::as_array)
        .expect("JSON should contain array key 'bboxes'");
    let equations = parsed
        .get("equations")
        .and_then(Value::as_array)
        .expect("JSON should contain array key 'equations'");
    let figures = parsed
        .get("figures")
        .and_then(Value::as_array)
        .expect("JSON should contain array key 'figures'");

    assert_eq!(
        bboxes.len(),
        15,
        "expected 15 page bboxes for 1706.03762.pdf, got {}",
        bboxes.len()
    );
    assert!(
        equations.len() >= 50,
        "expected >= 50 equations for 1706.03762.pdf, got {}",
        equations.len()
    );
    assert!(
        figures.len() >= 5,
        "expected >= 5 figures for 1706.03762.pdf, got {}",
        figures.len()
    );

    let figures_text = figures.iter().map(|v| v.to_string()).collect::<Vec<_>>().join("\n");
    assert!(
        figures_text.contains("Figure 1"),
        "expected figures to contain 'Figure 1'"
    );
    assert!(
        figures_text.contains("Figure 2"),
        "expected figures to contain 'Figure 2'"
    );

    let stamp_count = count_standalone_arxiv_stamps(markdown);
    assert_eq!(
        stamp_count, 0,
        "expected 0 standalone ^arXiv: stamps in 1706.03762.pdf, got {stamp_count}"
    );

    // Spec 219: no noisy single-glyph/punctuation-only inline math tokens
    for eq in equations {
        if let Some(latex) = eq.get("latex").and_then(Value::as_str) {
            assert!(
                latex != "$∗$" && latex != "${$" && latex != "$*$",
                "unexpected noisy inline math token: {latex:?}"
            );
        }
    }

    // Spec 219: vector-drawn figures must have a non-null figure_bbox
    for fig in figures {
        let has_bbox = fig
            .get("figure_bbox")
            .map(|v| !v.is_null())
            .unwrap_or(false);
        assert!(
            has_bbox,
            "expected non-null figure_bbox for figure: {fig}"
        );
    }
}

#[test]
fn good_classification_measures_tables_p9_p10() {
    let bytes = read_fixture("../tests/fixtures/issue428/2201.09044.pdf");
    let opts = TableExtractOptions {
        pages: "9-10".to_string(),
        include_bbox: true,
        ..Default::default()
    };
    let result = extract_tables_bytes(&bytes, &opts)
        .expect("extract_tables_bytes should succeed for 2201.09044.pdf pages 9-10");

    assert_eq!(
        result.tables.len(),
        3,
        "expected 3 tables on pages 9-10 of 2201.09044.pdf, got {}",
        result.tables.len()
    );

    let expected = [(9u32, 9usize, 9usize), (10u32, 2usize, 10usize), (10u32, 7usize, 11usize)];
    let mut distinct_bboxes = HashSet::new();

    for (idx, ((exp_page, exp_rows, exp_cols), tbl)) in
        expected.iter().zip(result.tables.iter()).enumerate()
    {
        assert_eq!(
            (tbl.page, tbl.rows, tbl.cols),
            (*exp_page, *exp_rows, *exp_cols),
            "table[{idx}] mismatch: got p{} {}x{}, expected p{} {}x{}",
            tbl.page,
            tbl.rows,
            tbl.cols,
            exp_page,
            exp_rows,
            exp_cols
        );
        assert!(
            !is_placeholder_page_bbox(&tbl.bbox),
            "table[{idx}] has placeholder full-page bbox {:?}",
            tbl.bbox
        );
        let key = format!(
            "{:.2},{:.2},{:.2},{:.2}",
            tbl.bbox[0], tbl.bbox[1], tbl.bbox[2], tbl.bbox[3]
        );
        assert!(
            distinct_bboxes.insert(key),
            "table[{idx}] bbox {:?} is not distinct",
            tbl.bbox
        );
    }
}

#[test]
fn rrl_table_page_7() {
    let bytes = read_fixture("../tests/fixtures/issue428/2109.15103.pdf");
    let opts = TableExtractOptions {
        pages: "7".to_string(),
        include_bbox: true,
        ..Default::default()
    };
    let result = extract_tables_bytes(&bytes, &opts)
        .expect("extract_tables_bytes should succeed for 2109.15103.pdf page 7");

    assert_eq!(
        result.tables.len(),
        1,
        "expected 1 table on page 7 of 2109.15103.pdf, got {}",
        result.tables.len()
    );

    let tbl = &result.tables[0];
    assert_eq!(
        (tbl.rows, tbl.cols),
        (14, 13),
        "expected 14x13 table on page 7 of 2109.15103.pdf, got {}x{}",
        tbl.rows,
        tbl.cols
    );

    let header_joined = tbl.headers.join(" | ");
    for expected_col in ["Dataset", "RRL", "XGBoost"] {
        assert!(
            header_joined.contains(expected_col),
            "expected header to contain '{expected_col}', got headers: {:?}",
            tbl.headers
        );
    }

    let has_avg_rank = tbl
        .data
        .iter()
        .any(|row| row.iter().any(|cell| cell.contains("AvgRank")));
    assert!(
        has_avg_rank,
        "expected table data to contain an 'AvgRank' row"
    );
}

#[test]
fn bert_markdown_dehyphenation_and_tree_title() {
    let bytes = read_fixture("../tests/fixtures/bert/1810.04805.pdf");
    let md = to_markdown_bytes_with_pages(&bytes, Some("pdf"), None)
        .expect("to_markdown_bytes_with_pages should succeed for 1810.04805.pdf");

    assert_eq!(
        count_standalone_arxiv_stamps(&md),
        0,
        "expected 0 standalone ^arXiv: stamps in 1810.04805.pdf"
    );

    for hyphenated in ["representa-tion", "Rad-ford", "re-sult", "apply-ing"] {
        assert!(
            !md.contains(hyphenated),
            "expected '{hyphenated}' to be dehyphenated in 1810.04805.pdf markdown"
        );
    }

    let tree_bytes = to_tree_bytes(&bytes, &ToTreeOptions::default())
        .expect("to_tree_bytes should succeed for 1810.04805.pdf");
    let tree: Value =
        serde_json::from_slice(&tree_bytes).expect("to_tree_bytes output should be valid JSON");
    let title = tree
        .get("title")
        .and_then(Value::as_str)
        .expect("tree JSON should contain string key 'title'");
    assert!(
        !title.trim().is_empty() && title.contains("BERT"),
        "expected non-empty tree title containing 'BERT', got {title:?}"
    );

    // Spec 219: preserve "Bidirectional Transformers for" in 1810.04805.pdf title
    assert!(
        md.contains("Bidirectional Transformers for"),
        "expected 'Bidirectional Transformers for' in 1810.04805.pdf markdown"
    );
}

#[test]
fn tables_2201_09044_preserves_author_space() {
    let bytes = read_fixture("../tests/fixtures/issue428/2201.09044.pdf");
    let md = to_markdown_bytes_with_pages(&bytes, Some("pdf"), Some("1"))
        .expect("to_markdown_bytes_with_pages should succeed for 2201.09044.pdf");
    assert!(
        md.contains("Alexey Tikhonov") || md.contains("**Alexey** **Tikhonov**"),
        "expected 'Alexey Tikhonov' with space in 2201.09044.pdf markdown"
    );
    assert!(
        !md.contains("AlexeyTikhonov"),
        "expected no 'AlexeyTikhonov' without space in 2201.09044.pdf markdown"
    );
}

#[test]
fn resnet_markdown_figures_and_tree_title() {
    let bytes = read_fixture("../tests/fixtures/corpus/1512.03385.pdf");
    let md = to_markdown_bytes_with_pages(&bytes, Some("pdf"), None)
        .expect("to_markdown_bytes_with_pages should succeed for 1512.03385.pdf");

    assert_eq!(
        count_standalone_arxiv_stamps(&md),
        0,
        "expected 0 standalone ^arXiv: stamps in 1512.03385.pdf"
    );

    let figures = extract_figure_captions_bytes(&bytes)
        .expect("extract_figure_captions_bytes should succeed for 1512.03385.pdf");
    assert!(
        !figures.is_empty(),
        "expected >= 1 figure caption in 1512.03385.pdf"
    );

    let tree_bytes = to_tree_bytes(&bytes, &ToTreeOptions::default())
        .expect("to_tree_bytes should succeed for 1512.03385.pdf");
    let tree: Value =
        serde_json::from_slice(&tree_bytes).expect("to_tree_bytes output should be valid JSON");
    let title = tree
        .get("title")
        .and_then(Value::as_str)
        .expect("tree JSON should contain string key 'title'");
    assert!(
        title.contains("Deep Residual Learning"),
        "expected tree title containing 'Deep Residual Learning', got {title:?}"
    );
}

#[test]
fn bahdanau_attention_markdown_equations_and_tree_nodes() {
    let bytes = read_fixture("../tests/fixtures/corpus/1409.0473.pdf");
    let md = to_markdown_bytes_with_pages(&bytes, Some("pdf"), None)
        .expect("to_markdown_bytes_with_pages should succeed for 1409.0473.pdf");

    assert_eq!(
        count_standalone_arxiv_stamps(&md),
        0,
        "expected 0 standalone ^arXiv: stamps in 1409.0473.pdf"
    );

    let equations = extract_equations_bytes(&bytes, None)
        .expect("extract_equations_bytes should succeed for 1409.0473.pdf");
    assert!(
        !equations.is_empty(),
        "expected >= 1 LaTeX equation in 1409.0473.pdf"
    );

    let tree_bytes = to_tree_bytes(&bytes, &ToTreeOptions::default())
        .expect("to_tree_bytes should succeed for 1409.0473.pdf");
    let tree: Value =
        serde_json::from_slice(&tree_bytes).expect("to_tree_bytes output should be valid JSON");
    let nodes = tree
        .get("nodes")
        .and_then(Value::as_array)
        .expect("tree JSON should contain array key 'nodes'");
    assert!(
        !nodes.is_empty(),
        "expected non-empty 'nodes' in 1409.0473.pdf tree"
    );
}
