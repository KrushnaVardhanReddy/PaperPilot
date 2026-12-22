use lopdf::content::{Content, Operation};
use lopdf::{Document, Object, Stream, dictionary};
use paperpilot_pdf::{DiffKind, PdfDiffOptions, pdf_diff_bytes};

fn make_contract_pdf(lines: &[&str]) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_id,
        },
    });

    let mut ops = vec![
        Operation::new("BT", vec![]),
        Operation::new("Tf", vec!["F1".into(), 12.into()]),
        Operation::new("TL", vec![20.into()]),
        Operation::new("Td", vec![50.into(), 740.into()]),
    ];
    for line in lines {
        ops.push(Operation::new("Tj", vec![Object::string_literal(*line)]));
        ops.push(Operation::new("T*", vec![]));
    }
    ops.push(Operation::new("ET", vec![]));

    let content = Content { operations: ops };
    let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Contents" => content_id,
        "Resources" => resources_id,
    });

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![Object::Reference(page_id)],
            "Count" => 1i64,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut buf = Vec::new();
    doc.save_to(&mut buf).unwrap();
    buf
}

#[test]
fn pdf_diff_e2e_detects_modified_clause_and_added_paragraph() {
    let v1 = make_contract_pdf(&[
        "Master Services Agreement",
        "1. Payment is due within 30 days.",
        "2. Governing law is Delaware.",
    ]);
    let v2 = make_contract_pdf(&[
        "Master Services Agreement",
        "1. Payment is due within 45 days.",
        "2. Governing law is Delaware.",
        "3. Force majeure excuses delays beyond reasonable control.",
    ]);

    let result = pdf_diff_bytes(&v1, &v2, &PdfDiffOptions::default()).unwrap();

    assert!(!result.identical);
    assert_eq!(result.left_page_count, 1);
    assert_eq!(result.right_page_count, 1);
    assert_eq!(result.pages.len(), 1);

    let page = &result.pages[0];
    assert_eq!(page.removed_lines, 1);
    assert_eq!(page.added_lines, 2);
    assert_eq!(page.unchanged_lines, 2);

    let removed: Vec<&str> = page
        .hunks
        .iter()
        .filter(|h| h.kind == DiffKind::Removed)
        .map(|h| h.line.as_str())
        .collect();
    let added: Vec<&str> = page
        .hunks
        .iter()
        .filter(|h| h.kind == DiffKind::Added)
        .map(|h| h.line.as_str())
        .collect();

    assert_eq!(removed, vec!["1. Payment is due within 30 days."]);
    assert_eq!(
        added,
        vec![
            "1. Payment is due within 45 days.",
            "3. Force majeure excuses delays beyond reasonable control.",
        ]
    );
    assert!(result.unified_diff.contains("-1. Payment is due within 30 days."));
    assert!(result.unified_diff.contains("+1. Payment is due within 45 days."));
    assert!(
        result
            .unified_diff
            .contains("+3. Force majeure excuses delays beyond reasonable control.")
    );
}

#[test]
fn pdf_diff_e2e_real_fixture_pdfs() {
    let mc_path = std::path::Path::new("tests/fixtures/multicolumn_footnotes.pdf");
    let postext_path = std::path::Path::new("../fixtures/80b7df11-9712-4782-b93e-eaf3a4e4e974.pdf");

    let same = paperpilot_pdf::pdf_diff_paths(mc_path, mc_path, &PdfDiffOptions::default())
        .expect("self-diff on multicolumn_footnotes.pdf should succeed");
    assert!(same.identical);
    assert!(same.unified_diff.is_empty());

    let different = paperpilot_pdf::pdf_diff_paths(mc_path, postext_path, &PdfDiffOptions::default())
        .expect("diff between multicolumn_footnotes.pdf and Postext PDF should succeed");
    assert!(!different.identical);
    assert!(!different.unified_diff.is_empty());
}
