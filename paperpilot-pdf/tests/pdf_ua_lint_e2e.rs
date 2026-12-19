use std::path::Path;

use lopdf::{Dictionary, Document, Object, StringFormat, dictionary};
use paperpilot_pdf::{PdfUaSeverity, pdf_ua_lint_bytes, pdf_ua_lint_path};

fn build_compliant_pdf() -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let pages_id = doc.new_object_id();
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
    });
    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => vec![page_id.into()],
        "Count" => 1,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let struct_tree_id = doc.add_object(dictionary! {
        "Type" => "StructTreeRoot",
    });

    let mut catalog = dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    };
    catalog.set("MarkInfo", Object::Dictionary(dictionary! { "Marked" => true }));
    catalog.set("StructTreeRoot", Object::Reference(struct_tree_id));
    catalog.set(
        "Lang",
        Object::String(b"en-US".to_vec(), StringFormat::Literal),
    );
    catalog.set(
        "ViewerPreferences",
        Object::Dictionary(dictionary! { "DisplayDocTitle" => true }),
    );

    let info_id = doc.add_object(Dictionary::from_iter(vec![(
        "Title",
        Object::String(b"E2E Accessible PDF".to_vec(), StringFormat::Literal),
    )]));
    doc.trailer.set("Info", Object::Reference(info_id));

    let catalog_id = doc.add_object(catalog);
    doc.trailer.set("Root", catalog_id);

    let mut out = Vec::new();
    doc.save_to(&mut out).expect("save compliant PDF");
    out
}

#[test]
fn e2e_synthetic_compliant_pdf() {
    let bytes = build_compliant_pdf();
    let result = pdf_ua_lint_bytes(&bytes).expect("lint synthetic compliant PDF");
    assert!(result.compliant);
    assert_eq!(result.score, 100);
    assert!(
        result
            .issues
            .iter()
            .all(|i| i.severity != PdfUaSeverity::Error)
    );
}

#[test]
fn e2e_fixture_multicolumn_footnotes_pdf() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/multicolumn_footnotes.pdf");
    let result = pdf_ua_lint_path(&fixture).expect("lint fixture PDF");
    assert!(result.score <= 100);
    assert!(
        !result.passed_checks.is_empty() || !result.issues.is_empty(),
        "expected linter to produce checks or issues"
    );
}
