use lopdf::{dictionary, Document, Object, Stream};
use paperpilot_core::traits::PdfOperation;
use paperpilot_pdf::document::LopdfDocument;
use paperpilot_pdf::operations::conversion::PdfToMarkdownOperation;
use std::path::PathBuf;

fn build_multicolumn_footnotes_pdf() -> Vec<u8> {
    let mut doc = Document::with_version("1.4");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
    });

    // Deliberately interleave left and right column items in stream order
    // at the same Y coordinates to verify column-by-column reading order,
    // plus smaller-font footnotes at the bottom of the page.
    let content_str = "\
BT /F1 14 Tf 72 720 Td (Left Column Heading) Tj ET
BT /F1 14 Tf 340 720 Td (Right Column Heading) Tj ET
BT /F1 12 Tf 72 700 Td (Left column first paragraph.) Tj ET
BT /F1 12 Tf 340 700 Td (Right column first paragraph.) Tj ET
BT /F1 12 Tf 72 680 Td (Left column second paragraph.) Tj ET
BT /F1 12 Tf 340 680 Td (Right column second paragraph.) Tj ET
BT /F1 8 Tf 72 60 Td (1 First footnote at the bottom of the page.) Tj ET
BT /F1 8 Tf 72 45 Td (2 Second footnote at the bottom of the page.) Tj ET
";

    let content = Stream::new(dictionary! {}, content_str.as_bytes().to_vec());
    let content_id = doc.add_object(content);
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => resources_id,
        "Contents" => content_id,
    });
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut buf = Vec::new();
    doc.save_to(&mut buf).expect("save PDF to memory");
    buf
}

#[test]
fn test_multicolumn_footnotes_e2e() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let fixtures_dir = manifest_dir.join("tests").join("fixtures");
    std::fs::create_dir_all(&fixtures_dir).expect("create fixtures dir");

    let pdf_path = fixtures_dir.join("multicolumn_footnotes.pdf");
    let pdf_bytes = build_multicolumn_footnotes_pdf();
    std::fs::write(&pdf_path, &pdf_bytes).expect("write multicolumn_footnotes.pdf");

    let loaded_bytes = std::fs::read(&pdf_path).expect("read multicolumn_footnotes.pdf");
    let mut doc = LopdfDocument::from_bytes(&loaded_bytes).expect("load LopdfDocument from bytes");

    let op = PdfToMarkdownOperation::new();
    op.execute(&mut doc)
        .expect("PdfToMarkdownOperation should succeed");

    let extracted = op
        .extracted_markdown
        .lock()
        .unwrap()
        .clone()
        .expect("extracted_markdown should be Some");

    let md_path = fixtures_dir.join("multicolumn_footnotes.md");
    std::fs::write(&md_path, &extracted).expect("write multicolumn_footnotes.md");

    let left_pos = extracted
        .find("Left column second paragraph.")
        .expect("left column text missing");
    let right_pos = extracted
        .find("Right Column Heading")
        .expect("right column heading missing");
    assert!(
        left_pos < right_pos,
        "Expected left column to appear before right column in:\n{extracted}"
    );

    let footnotes_pos = extracted
        .find("**Footnotes:**")
        .expect("separated **Footnotes:** section missing");
    assert!(
        right_pos < footnotes_pos,
        "Expected **Footnotes:** at the bottom after body columns in:\n{extracted}"
    );
    assert!(
        extracted[footnotes_pos..].contains("First footnote at the bottom of the page."),
        "Expected first footnote in **Footnotes:** section:\n{extracted}"
    );
    assert!(
        extracted[footnotes_pos..].contains("Second footnote at the bottom of the page."),
        "Expected second footnote in **Footnotes:** section:\n{extracted}"
    );
}

#[test]
fn test_e2e_verso_recto_headers_and_column_break_ordering() {
    let mut doc = Document::with_version("1.4");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
    });

    let content_str = "\
BT /F1 9 Tf 72 765 Td (12  Postext Magazine) Tj ET
BT /F1 11 Tf 72 700 Td (Left column first paragraph.) Tj ET
BT /F1 11 Tf 72 650 Td (Left column second paragraph.) Tj ET
BT /F1 11 Tf 320 692 Td (Right column first line.) Tj ET
BT /F1 11 Tf 320 650 Td (Right column second line.) Tj ET
BT /F1 9 Tf 400 30 Td (Chapter 3  13) Tj ET
";

    let content = Stream::new(dictionary! {}, content_str.as_bytes().to_vec());
    let content_id = doc.add_object(content);
    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => resources_id,
        "Contents" => content_id,
    });
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.compress();

    let mut pdf_bytes = Vec::new();
    doc.save_to(&mut pdf_bytes).expect("save synthetic PDF");
    let mut lopdf_doc = LopdfDocument::from_bytes(&pdf_bytes).expect("load LopdfDocument from bytes");

    let op = PdfToMarkdownOperation::new();
    op.execute(&mut lopdf_doc)
        .expect("PdfToMarkdownOperation should succeed");

    let extracted = op
        .extracted_markdown
        .lock()
        .unwrap()
        .clone()
        .expect("extracted_markdown should be Some");

    assert!(
        !extracted.contains("Postext Magazine"),
        "Verso running header should be stripped:\n{extracted}"
    );
    assert!(
        !extracted.contains("Chapter 3"),
        "Recto running footer should be stripped:\n{extracted}"
    );

    let l1 = extracted
        .find("Left column first paragraph.")
        .expect("left para 1 missing");
    let l2 = extracted
        .find("Left column second paragraph.")
        .expect("left para 2 missing");
    let r1 = extracted
        .find("Right column first line.")
        .expect("right line 1 missing");
    let r2 = extracted
        .find("Right column second line.")
        .expect("right line 2 missing");

    assert!(
        l1 < l2 && l2 < r1 && r1 < r2,
        "Expected exact column reading order (left then right), got:\n{extracted}"
    );
}

fn build_four_page_alternating_headers_pdf() -> Vec<u8> {
    let mut doc = Document::with_version("1.4");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
    });

    let mut page_ids = Vec::new();
    for page_num in 1..=6 {
        let header = if page_num % 2 == 0 {
            "12 Postext Magazine"
        } else {
            "Chapter 3 13"
        };
        let content_str = format!(
            "BT /F1 10 Tf 72 755 Td ({header}) Tj ET\n\
             BT /F1 10 Tf 72 680 Td (Page {page_num} body paragraph.) Tj ET\n"
        );
        let content = Stream::new(dictionary! {}, content_str.into_bytes());
        let content_id = doc.add_object(content);
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => resources_id,
            "Contents" => content_id,
        });
        page_ids.push(page_id.into());
    }

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => page_ids,
            "Count" => 6,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut buf = Vec::new();
    doc.save_to(&mut buf).expect("save PDF to memory");
    buf
}

#[test]
fn test_four_page_alternating_headers_e2e() {
    let pdf_bytes = build_four_page_alternating_headers_pdf();
    let mut doc = LopdfDocument::from_bytes(&pdf_bytes).expect("load LopdfDocument from bytes");

    let op = PdfToMarkdownOperation::new();
    op.execute(&mut doc)
        .expect("PdfToMarkdownOperation should succeed");

    let extracted = op
        .extracted_markdown
        .lock()
        .unwrap()
        .clone()
        .expect("extracted_markdown should be Some");

    assert!(
        !extracted.contains("Postext Magazine"),
        "Even-page verso header should be stripped:\n{extracted}"
    );
    assert!(
        !extracted.contains("Chapter 3"),
        "Odd-page recto header should be stripped:\n{extracted}"
    );
    for page_num in 1..=6 {
        let body = format!("Page {page_num} body paragraph.");
        assert!(
            extracted.contains(&body),
            "Body text '{body}' should be preserved:\n{extracted}"
        );
    }
}
