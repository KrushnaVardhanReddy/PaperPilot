pub mod annotate;
pub mod batch_fill;
pub mod bates;
pub mod bookmarks;
pub mod burst;
pub mod classify;
pub mod cleanup;
pub mod compare;
pub mod compress;
pub mod conversion;
pub mod crop;
pub mod decrypt;
pub mod delete;
pub mod docast;
pub mod multiformat;
pub mod document_inspection;
pub mod encrypt;
pub mod extract;
pub mod extract_images;
pub mod extract_text;
pub mod figure_captions;
pub mod flatten;
pub mod form;
pub mod form_fill;
pub mod hash;
pub mod header_footer;
pub mod images_to_pdf;
pub mod info;
pub mod linearize;
pub mod merge;
pub mod math_latex;
pub mod metadata;
#[cfg(feature = "ocr")]
pub mod ocr;
pub mod script_models;
#[cfg(feature = "office")]
pub mod office;
pub mod output_naming;
pub mod page_numbers;
pub mod pdf_a;
pub mod pdf_attachments;
pub mod pdf_auto_rotate;
pub mod pdf_booklet;
pub mod pdf_change_permissions;
pub mod pdf_comic_archive;
pub mod pdf_nup;
pub mod pdf_overlay_underlay;
pub mod pdf_remove_signatures;
pub mod pdf_scale_pages;
pub mod pdf_split_scanned_book;
pub mod pdf_stamp;
pub mod pdf_stitch_canvas;
pub mod pdf_timestamp;
pub mod pdf_validate_signatures;
pub mod pii;
pub mod rag_chunks;
pub mod receipts;
pub mod redact;
pub mod render;
pub mod reorder;
pub mod repair;
pub mod rotate;
pub mod sanitize;
pub mod schema_extract;
pub mod search;
pub mod signature;
pub mod split;
pub mod table;
pub mod table_coords;
pub mod validate;
pub mod watermark;
pub(crate) mod xycut;
pub mod workflow;

pub use docast::{DocAst, DocElement, LayoutExtractor};
pub use pdf_extract_patterns::{
    extract_patterns, extract_patterns_path, extract_patterns_source, pdf_extract_patterns_path,
    pdf_extract_patterns_source,
};
pub use pii::{scan_pii, scan_pii_path, scan_pii_source};
pub use sanitize::sanitize_pdf;
pub use search::{search_pdf_bytes, search_pdf_path, search_pdf_source};
pub use table::extract_tables_bytes;
pub use workflow::run_workflow_bytes;
pub mod pdf_dedup_streams;
pub mod pdf_diff;
pub mod pdf_invert_colors;
pub mod pdf_merge_alternate;
pub mod pdf_posterize;
pub mod pdf_split_by_outline;
pub mod pdf_to_epub;
pub mod pdf_ua_lint;
pub use pdf_invert_colors::{InvertColorsOptions, InvertMode, invert_pdf_colors};
pub use pdf_ua_lint::{
    PdfUaIssue, PdfUaLintResult, PdfUaSeverity, pdf_ua_lint_bytes, pdf_ua_lint_path,
};

pub mod images_to_gif;
pub mod img_convert;
pub mod img_crop_to_content;
pub mod img_deskew;
pub mod img_optimize_for_llm;
pub mod img_redact;
pub mod pdf_chunk;
pub mod pdf_edit_text;
pub mod pdf_fingerprint;
pub mod pdf_extract_patterns;
pub mod pdf_to_gif;
pub mod showcase_gif;
#[cfg(not(target_arch = "wasm32"))]
pub mod watch;
#[cfg(feature = "ocr")]
pub mod ocr_image;
pub mod to_tree;
pub use pdf_chunk::{
    ChunkOptions, ChunkResult, DocumentChunk, PdfChunkOperation, chunk_pdf_bytes, chunk_pdf_path,
    chunk_pdf_source, pdf_chunk_bytes,
};
