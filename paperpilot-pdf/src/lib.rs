pub mod document;
pub mod operations;
pub mod validation;

pub use operations::docast::{DocAst, DocElement, LayoutExtractor};
#[cfg(feature = "ocr")]
pub use operations::ocr::{OcrBackend, OcrBoundingBox, OcrOptions, OcrResult, OcrWord};
#[cfg(all(feature = "ocr", not(target_arch = "wasm32")))]
pub use operations::ocr::OcrsBackend;
pub use operations::pdf_chunk::{
    ChunkOptions, ChunkResult, DocumentChunk, PdfChunkOperation, chunk_pdf_bytes, chunk_pdf_path,
    chunk_pdf_source, pdf_chunk_bytes,
};
pub use operations::pdf_diff::{
    DiffHunk, DiffKind, PageDiff, PdfDiffOptions, PdfDiffResult, pdf_diff_bytes, pdf_diff_paths,
};
pub use operations::pdf_fingerprint::{
    PdfFingerprintOptions, PdfFingerprintPayload, pdf_fingerprint_embed_bytes,
    pdf_fingerprint_embed_path, pdf_fingerprint_extract_bytes, pdf_fingerprint_extract_path,
};
pub use operations::pdf_ua_lint::{
    PdfUaIssue, PdfUaLintResult, PdfUaSeverity, pdf_ua_lint_bytes, pdf_ua_lint_path,
};
pub use operations::repair::RepairOperation;
pub use operations::schema_extract::{
    SchemaExtractOptions, SchemaExtractResult, schema_extract, schema_extract_pdf_bytes,
};
pub use paperpilot_core::document_source::{
    DEFAULT_MMAP_THRESHOLD_BYTES, DocumentSource, PageBatchIterator,
};

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
