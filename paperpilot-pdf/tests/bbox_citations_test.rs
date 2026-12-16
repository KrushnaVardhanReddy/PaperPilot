use paperpilot_pdf::operations::multiformat::{chunk_rag_bytes, to_markdown_with_options, ChunkOptions};
use paperpilot_pdf::operations::table::{extract_tables_bytes, TableExtractOptions};
use paperpilot_pdf::operations::to_tree::{to_tree_bytes, ToTreeOptions};

fn minimal_pdf_bytes() -> Vec<u8> {
    use lopdf::{dictionary, Document, Object, Stream};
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
    let content = Stream::new(dictionary! {}, b"BT /F1 12 Tf 72 720 Td (Hello World) Tj ET".to_vec());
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
    doc.save_to(&mut buf).unwrap();
    buf
}

#[test]
fn test_to_tree_include_bbox_default_false_and_opt_in_true() {
    let pdf = minimal_pdf_bytes();
    let opts_default = ToTreeOptions::default();
    assert!(!opts_default.include_bbox);
    let out_default = to_tree_bytes(&pdf, &opts_default).unwrap();
    let v_default: serde_json::Value = serde_json::from_slice(&out_default).unwrap();
    if let Some(nodes) = v_default["nodes"].as_array() {
        for node in nodes {
            assert!(node.get("bbox").is_none());
        }
    }

    let opts_bbox = ToTreeOptions {
        include_bbox: true,
        ..Default::default()
    };
    let out_bbox = to_tree_bytes(&pdf, &opts_bbox).unwrap();
    let v_bbox: serde_json::Value = serde_json::from_slice(&out_bbox).unwrap();
    let nodes = v_bbox["nodes"].as_array().unwrap();
    assert!(!nodes.is_empty());
    let bbox = &nodes[0]["bbox"];
    assert_eq!(bbox["page"], 1);
    assert!(bbox["w"].as_f64().unwrap() > 0.0);
    assert!(bbox["h"].as_f64().unwrap() > 0.0);
}

#[test]
fn test_chunk_rag_include_bbox() {
    let pdf = minimal_pdf_bytes();
    let opts = ChunkOptions {
        include_bbox: true,
        ..Default::default()
    };
    let res = chunk_rag_bytes(&pdf, Some("pdf"), opts).unwrap();
    assert!(!res.chunks.is_empty());
    let bbox = res.chunks[0].bbox.expect("expected bbox on chunk");
    assert_eq!(bbox.page, 1);
    assert!(bbox.w > 0.0 && bbox.h > 0.0);
}

#[test]
fn test_extract_tables_include_bbox() {
    let pdf = minimal_pdf_bytes();
    let opts = TableExtractOptions {
        include_bbox: true,
        ..Default::default()
    };
    let res = extract_tables_bytes(&pdf, &opts).unwrap();
    assert_eq!(res.total_tables, res.tables.len());
}

#[test]
fn test_to_markdown_with_options_include_bbox() {
    let pdf = minimal_pdf_bytes();
    let out = to_markdown_with_options(&pdf, Some("pdf"), true).unwrap();
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v["markdown"].as_str().unwrap().contains("Hello World"));
    let bboxes = v["bboxes"].as_array().unwrap();
    assert!(!bboxes.is_empty());
    assert_eq!(bboxes[0]["page"], 1);
}
