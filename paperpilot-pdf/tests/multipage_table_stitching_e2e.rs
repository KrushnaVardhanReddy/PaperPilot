use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Object, Stream, dictionary};
use paperpilot_pdf::document::LopdfDocument;
use paperpilot_core::traits::PdfOperation;
use paperpilot_pdf::operations::conversion::PdfToMarkdownOperation;

fn add_table_page(
    doc: &mut lopdf::Document,
    pages_id: lopdf::ObjectId,
    font_id: lopdf::ObjectId,
    rows: &[(&str, &str, &str)],
) {
    let mut ops = Vec::new();
    let mut y = 700.0_f32;
    for (c1, c2, c3) in rows {
        for (x, text) in [(72.0_f32, *c1), (220.0_f32, *c2), (370.0_f32, *c3)] {
            ops.push(Operation::new("BT", vec![]));
            ops.push(Operation::new(
                "Tf",
                vec![Object::Name(b"F1".to_vec()), Object::Real(11.0)],
            ));
            ops.push(Operation::new(
                "Td",
                vec![Object::Real(x), Object::Real(y)],
            ));
            ops.push(Operation::new(
                "Tj",
                vec![Object::string_literal(text)],
            ));
            ops.push(Operation::new("ET", vec![]));
        }
        y -= 24.0;
    }

    let content = Content { operations: ops };
    let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));

    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_id,
        },
    });

    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Contents" => content_id,
        "Resources" => resources_id,
    });

    let pages_dict = doc.get_object_mut(pages_id).unwrap().as_dict_mut().unwrap();
    if let Ok(kids) = pages_dict.get_mut(b"Kids").and_then(|k| k.as_array_mut()) {
        kids.push(page_id.into());
    }
    let count = pages_dict
        .get(b"Count")
        .and_then(|c| c.as_i64())
        .unwrap_or(0)
        + 1;
    pages_dict.set("Count", count);
}

#[test]
fn e2e_multipage_table_stitching_with_repeated_header() {
    let mut doc = lopdf::Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });

    doc.objects.insert(
        pages_id,
        Object::Dictionary(Dictionary::from_iter(vec![
            ("Type", Object::Name(b"Pages".to_vec())),
            ("Kids", Object::Array(vec![])),
            ("Count", Object::Integer(0)),
        ])),
    );

    add_table_page(
        &mut doc,
        pages_id,
        font_id,
        &[
            ("Name", "Role", "Score"),
            ("Alice", "Eng", "95"),
            ("Carol", "QA", "92"),
        ],
    );

    add_table_page(
        &mut doc,
        pages_id,
        font_id,
        &[
            ("Name", "Role", "Score"),
            ("Bob", "PM", "88"),
            ("Dave", "Ops", "90"),
        ],
    );

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut pdf_bytes = Vec::new();
    doc.save_to(&mut pdf_bytes).unwrap();

    let mut lopdf_doc = LopdfDocument::from_bytes(&pdf_bytes).unwrap();
    let op = PdfToMarkdownOperation::new();
    op.execute(&mut lopdf_doc).unwrap();

    let md = op
        .extracted_markdown
        .lock()
        .unwrap()
        .clone()
        .expect("markdown output should be present");

    assert!(md.contains("Alice"), "missing Alice in:\n{md}");
    assert!(md.contains("Bob"), "missing Bob in:\n{md}");
    assert!(md.contains("Carol"), "missing Carol in:\n{md}");
    assert!(md.contains("Dave"), "missing Dave in:\n{md}");

    let header_count = md.matches("| Name | Role | Score |").count();
    assert_eq!(
        header_count, 1,
        "expected repeated header to be deduplicated into 1 header, got {header_count} in:\n{md}"
    );
}
