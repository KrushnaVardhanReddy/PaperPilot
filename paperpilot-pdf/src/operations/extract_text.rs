use crate::document::LopdfDocument;
use paperpilot_core::document_source::PageBatchIterator;
use paperpilot_core::error::{OperationResult, PdfError};
use paperpilot_core::traits::{PdfDocument, PdfOperation};
use std::sync::{Arc, Mutex};

/// Maximum backing byte length for eager `Vec::to_vec()` heap cloning into `pdf_oxide`.
/// Larger memory-mapped files use zero-copy parallel `lopdf` extraction to avoid multi-hundred-MB spikes.
pub const MAX_PDF_OXIDE_HEAP_BYTES: usize = 32 * 1024 * 1024;

/// Default minimum non-whitespace characters per page before triggering OCR fallback.
pub const DEFAULT_OCR_FALLBACK_MIN_CHARS: usize = 20;

/// Configuration for automatic OCR fallback on scanned or low-text-density PDFs.
#[derive(Debug, Clone)]
pub struct OcrFallbackOptions {
    /// Enable automatic OCR fallback when native text extraction yields too little text.
    pub enabled: bool,
    /// Minimum non-whitespace characters per page before a page is treated as scanned.
    pub min_chars_per_page: usize,
    /// Rendering DPI used when rasterizing pages for OCR.
    pub dpi: u32,
    /// Optional OCR language code (defaults to `"eng"`).
    pub language: Option<String>,
}

impl Default for OcrFallbackOptions {
    fn default() -> Self {
        Self {
            enabled: true,
            min_chars_per_page: DEFAULT_OCR_FALLBACK_MIN_CHARS,
            dpi: 150,
            language: None,
        }
    }
}

/// Result of text extraction with optional OCR fallback.
#[derive(Debug, Clone)]
pub struct OcrFallbackResult {
    /// Extracted text per target page.
    pub pages: Vec<String>,
    /// Whether OCR fallback was triggered for at least one page.
    pub used_ocr: bool,
    /// 1-indexed page numbers that were processed via OCR.
    pub ocr_pages: Vec<u32>,
}

/// Returns `true` if a single page's extracted text is below `min_chars_per_page`
/// non-whitespace characters.
pub fn page_needs_ocr_fallback(page_text: &str, min_chars_per_page: usize) -> bool {
    let non_ws = page_text.chars().filter(|c| !c.is_whitespace()).count();
    non_ws < min_chars_per_page
}

/// Returns `true` if `pages_text` is empty or every page has fewer than
/// `min_chars_per_page` non-whitespace characters.
pub fn needs_ocr_fallback(pages_text: &[String], min_chars_per_page: usize) -> bool {
    pages_text.is_empty()
        || pages_text
            .iter()
            .all(|page| page_needs_ocr_fallback(page, min_chars_per_page))
}

/// Extract text from PDF bytes, automatically routing low-text-density / scanned pages
/// through `OcrsBackend` (or a custom `OcrBackend`).
#[cfg(feature = "ocr")]
pub fn extract_text_with_ocr_fallback_bytes(
    input_bytes: &[u8],
    pages: Option<&[u32]>,
    options: &OcrFallbackOptions,
    backend: Option<&dyn crate::operations::ocr::OcrBackend>,
) -> OperationResult<OcrFallbackResult> {
    let mut extracted = run_extract_text_bytes(input_bytes, pages)?;
    if !options.enabled {
        return Ok(OcrFallbackResult {
            pages: extracted,
            used_ocr: false,
            ocr_pages: Vec::new(),
        });
    }

    let target_pages: Vec<u32> = match pages {
        Some(p) => p.to_vec(),
        None => (1..=extracted.len() as u32).collect(),
    };

    let low_density_indices: Vec<usize> = extracted
        .iter()
        .enumerate()
        .filter_map(|(idx, text)| {
            page_needs_ocr_fallback(text, options.min_chars_per_page).then_some(idx)
        })
        .collect();

    if low_density_indices.is_empty() {
        return Ok(OcrFallbackResult {
            pages: extracted,
            used_ocr: false,
            ocr_pages: Vec::new(),
        });
    }

    let owned_backend: Option<crate::operations::ocr::OcrsBackend> = match backend {
        Some(_) => None,
        None => {
            #[cfg(not(target_arch = "wasm32"))]
            {
                Some(crate::operations::ocr::OcrsBackend::new()?)
            }
            #[cfg(target_arch = "wasm32")]
            {
                return Err(PdfError::Other(
                    "Default OcrsBackend is not available on wasm32; provide a custom OcrBackend"
                        .to_owned(),
                ));
            }
        }
    };

    let active_backend: &dyn crate::operations::ocr::OcrBackend = match backend {
        Some(b) => b,
        None => owned_backend
            .as_ref()
            .expect("owned_backend initialized when backend is None"),
    };

    let mut doc = LopdfDocument::from_bytes(input_bytes)?;
    let ocr_options = crate::operations::ocr::OcrOptions {
        language: options.language.clone(),
        ..Default::default()
    };

    let mut ocr_pages = Vec::with_capacity(low_density_indices.len());
    for idx in low_density_indices {
        if let Some(&page_num) = target_pages.get(idx) {
            let mut render_op = crate::operations::render::RenderOperation::new();
            render_op.page = Some(page_num);
            render_op.dpi = options.dpi as f32;
            render_op.execute(&mut doc)?;
            let rendered_images = render_op.rendered_images.lock().unwrap();
            let png_bytes = rendered_images.first().ok_or_else(|| {
                PdfError::Other(format!("Failed to render page {page_num} for OCR"))
            })?;
            let ocr_res = active_backend.recognize_image(png_bytes, &ocr_options)?;
            let page_text = ocr_res
                .words
                .iter()
                .map(|w| w.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            extracted[idx] = page_text;
            ocr_pages.push(page_num);
        }
    }

    Ok(OcrFallbackResult {
        pages: extracted,
        used_ocr: !ocr_pages.is_empty(),
        ocr_pages,
    })
}

/// Extract plain text per page from a parsed [`lopdf::Document`] in parallel using `rayon`
/// on native targets (preserving ascending/requested page order), with sequential WASM fallback.
pub fn extract_lopdf_pages_parallel(
    inner: &lopdf::Document,
    pages: Option<&[u32]>,
) -> OperationResult<Vec<String>> {
    let target_pages: Vec<u32> = match pages {
        Some(requested) => requested.to_vec(),
        None => inner.get_pages().keys().copied().collect(),
    };

    #[cfg(not(target_arch = "wasm32"))]
    {
        use rayon::prelude::*;
        target_pages
            .par_iter()
            .map(|&page_id| {
                inner.extract_text(&[page_id]).map_err(|e| {
                    PdfError::Other(format!(
                        "Failed to extract text from page {}: {}",
                        page_id, e
                    ))
                })
            })
            .collect()
    }
    #[cfg(target_arch = "wasm32")]
    {
        target_pages
            .iter()
            .map(|&page_id| {
                inner.extract_text(&[page_id]).map_err(|e| {
                    PdfError::Other(format!(
                        "Failed to extract text from page {}: {}",
                        page_id, e
                    ))
                })
            })
            .collect()
    }
}

/// Streams page-bounded text extraction in batches using [`PageBatchIterator`] and parallel
/// worker execution per batch to keep memory usage bounded on 1,000+ page documents.
pub fn stream_extract_text_batches(
    doc: &LopdfDocument,
    batch_size: usize,
) -> OperationResult<Vec<String>> {
    let all_pages: Vec<u32> = doc.inner.get_pages().keys().copied().collect();
    if all_pages.is_empty() {
        return Ok(Vec::new());
    }

    let mut out = Vec::with_capacity(all_pages.len());
    for batch in PageBatchIterator::new(all_pages.len(), batch_size) {
        let start_idx = *batch.start() - 1;
        let end_idx = *batch.end();
        let slice = &all_pages[start_idx..end_idx];
        out.extend(extract_lopdf_pages_parallel(&doc.inner, Some(slice))?);
    }
    Ok(out)
}

/// Extract page-ordered Markdown (including detected tables) without disk I/O.
/// Shared by document operations and binary-upload ingestion adapters.
pub fn run_extract_text_bytes(
    input_bytes: &[u8],
    pages: Option<&[u32]>,
) -> OperationResult<Vec<String>> {
    let mut pdf = pdf_oxide::api::Pdf::from_bytes(input_bytes.to_vec())
        .map_err(|error| PdfError::ParseError(error.to_string()))?;
    if pdf
        .editor()
        .is_some_and(|editor| editor.source().is_encrypted() && !editor.source().is_authenticated())
    {
        return Err(PdfError::InvalidInput(
            "Unlock the encrypted PDF before extracting text".to_owned(),
        ));
    }
    let page_count = pdf
        .page_count()
        .map_err(|error| PdfError::ParseError(error.to_string()))?;
    let target_pages: Vec<u32> = match pages {
        Some(pages) => pages.to_vec(),
        None => (1..=page_count as u32).collect(),
    };

    target_pages
        .into_iter()
        .filter(|&page| page >= 1 && page as usize <= page_count)
        .map(|page| {
            pdf.to_markdown((page - 1) as usize).map_err(|error| {
                PdfError::Other(format!("Failed to extract text from page {page}: {error}"))
            })
        })
        .collect()
}

/// Extracts per-page Markdown and detects document-wide repeating margin
/// header/footer patterns (digit-normalized) across 3+ pages.
pub(crate) fn run_extract_text_bytes_with_repeating(
    input_bytes: &[u8],
    pages: Option<&[u32]>,
) -> OperationResult<(Vec<String>, std::collections::HashSet<String>)> {
    let mut pdf = pdf_oxide::api::Pdf::from_bytes(input_bytes.to_vec())
        .map_err(|error| PdfError::ParseError(error.to_string()))?;
    if pdf
        .editor()
        .is_some_and(|editor| editor.source().is_encrypted() && !editor.source().is_authenticated())
    {
        return Err(PdfError::InvalidInput(
            "Unlock the encrypted PDF before extracting text".to_owned(),
        ));
    }
    let page_count = pdf
        .page_count()
        .map_err(|error| PdfError::ParseError(error.to_string()))?;
    let target_pages: Vec<u32> = match pages {
        Some(pages) => pages
            .iter()
            .copied()
            .filter(|&page| page >= 1 && page as usize <= page_count)
            .collect(),
        None => (1..=page_count as u32).collect(),
    };

    let mut md_pages: Vec<String> = target_pages
        .iter()
        .map(|&page| {
            pdf.to_markdown((page - 1) as usize).map_err(|error| {
                PdfError::Other(format!("Failed to extract text from page {page}: {error}"))
            })
        })
        .collect::<OperationResult<Vec<String>>>()?;

    let repeating = std::collections::HashSet::new();
    if target_pages.len() >= 3 {
        let mut pages_for_repeating = Vec::with_capacity(target_pages.len());
        let mut span_ok = Vec::with_capacity(target_pages.len());
        for &page in &target_pages {
            match pdf.extract_spans((page - 1) as usize) {
                Ok(spans) => {
                    let layout_spans: Vec<crate::operations::xycut::LayoutSpan> = spans
                        .iter()
                        .map(|s| crate::operations::xycut::LayoutSpan {
                            x: s.bbox.x,
                            y: s.bbox.y,
                            width: s.bbox.width,
                            height: s.bbox.height,
                            font_size: s.font_size,
                            text: s.text.clone(),
                        })
                        .collect();
                    let page_height = layout_spans
                        .iter()
                        .map(|s| s.y + s.height)
                        .fold(792.0_f32, f32::max);
                    pages_for_repeating.push((layout_spans, page_height));
                    span_ok.push(true);
                }
                Err(_) => {
                    pages_for_repeating.push((Vec::new(), 792.0_f32));
                    span_ok.push(false);
                }
            }
        }
        let repeating_with_y =
            crate::operations::xycut::detect_repeating_margin_headers_footers(&pages_for_repeating);
        if !repeating_with_y.is_empty() {
            let repeating_keys: std::collections::HashSet<&str> =
                repeating_with_y.iter().map(|(k, _)| k.as_str()).collect();
            for (idx, page_md) in md_pages.iter_mut().enumerate() {
                if !span_ok[idx] {
                    continue;
                }
                let filtered: Vec<&str> = page_md
                    .lines()
                    .filter(|line| {
                        let norm: String = line
                            .trim()
                            .chars()
                            .map(|c| if c.is_ascii_digit() { '#' } else { c })
                            .collect();
                        !repeating_keys.contains(norm.as_str())
                    })
                    .collect();
                *page_md = filtered.join("\n");
            }
        }
    }

    Ok((md_pages, repeating))
}

pub struct ExtractTextOperation {
    pub pages: Option<Vec<u32>>,
    pub extracted_text: Arc<Mutex<Option<Vec<String>>>>,
}

impl ExtractTextOperation {
    pub fn new(pages: Option<Vec<u32>>) -> Self {
        Self {
            pages,
            extracted_text: Arc::new(Mutex::new(None)),
        }
    }
}

impl PdfOperation for ExtractTextOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document must be an LopdfDocument".to_string())
            })?;

        let mut pages_text = Vec::new();

        if let Some(bytes) = lopdf_doc.source_bytes()
            && !bytes.is_empty()
            && (!lopdf_doc.is_mmap() || bytes.len() <= MAX_PDF_OXIDE_HEAP_BYTES)
            && let Ok(text) = run_extract_text_bytes(bytes, self.pages.as_deref())
        {
            pages_text = text;
        }

        if pages_text.is_empty() {
            pages_text = extract_lopdf_pages_parallel(&lopdf_doc.inner, self.pages.as_deref())?;
        }

        if let Ok(mut lock) = self.extracted_text.lock() {
            *lock = Some(pages_text);
        } else {
            return Err(PdfError::Other("Failed to acquire mutex lock".to_string()));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{Dictionary, Document, Object};

    fn create_dummy_doc(pages: u32) -> LopdfDocument {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let mut page_ids = vec![];

        for page_number in 1..=pages {
            let mut page_dict = Dictionary::new();
            page_dict.set("Type", Object::Name(b"Page".to_vec()));
            page_dict.set("Parent", Object::Reference(pages_id));
            page_dict.set("MediaBox", vec![0.into(), 0.into(), 612.into(), 792.into()]);

            // Basic content stream with text to extract
            let content = format!("BT /F1 12 Tf 72 720 Td (Test page {page_number}) Tj ET");
            let content_stream = lopdf::Stream::new(Dictionary::new(), content.as_bytes().to_vec());
            let content_id = doc.add_object(Object::Stream(content_stream));
            page_dict.set("Contents", Object::Reference(content_id));

            let mut resources_dict = Dictionary::new();
            let mut font_dict = Dictionary::new();
            let mut f1_dict = Dictionary::new();
            f1_dict.set("Type", Object::Name(b"Font".to_vec()));
            f1_dict.set("Subtype", Object::Name(b"Type1".to_vec()));
            f1_dict.set("BaseFont", Object::Name(b"Helvetica".to_vec()));
            let f1_id = doc.add_object(Object::Dictionary(f1_dict));
            font_dict.set("F1", Object::Reference(f1_id));
            resources_dict.set("Font", Object::Dictionary(font_dict));

            page_dict.set("Resources", Object::Dictionary(resources_dict));

            let page_id = doc.add_object(page_dict);
            page_ids.push(Object::Reference(page_id));
        }

        let mut pages_dict = Dictionary::new();
        pages_dict.set("Type", Object::Name(b"Pages".to_vec()));
        pages_dict.set("Count", Object::Integer(pages as i64));
        pages_dict.set("Kids", Object::Array(page_ids));

        doc.objects.insert(pages_id, Object::Dictionary(pages_dict));
        doc.trailer
            .set("Root", Object::Dictionary(Dictionary::new()));

        let mut catalog = Dictionary::new();
        catalog.set("Type", Object::Name(b"Catalog".to_vec()));
        catalog.set("Pages", Object::Reference(pages_id));
        let catalog_id = doc.add_object(catalog);
        doc.trailer.set("Root", Object::Reference(catalog_id));

        LopdfDocument {
            inner: doc,
            original_bytes: None,
            source: None,
        }
    }

    #[test]
    fn test_extract_text_all_pages() {
        let mut doc = create_dummy_doc(2);
        let op = ExtractTextOperation::new(None);
        assert!(op.execute(&mut doc).is_ok());

        let text = op.extracted_text.lock().unwrap();
        assert!(text.is_some());
        let extracted = text.as_ref().unwrap();
        // The extraction might not be perfect with this dummy font, but it shouldn't fail
        assert_eq!(extracted.len(), 2);
    }

    #[test]
    fn test_extract_text_specific_pages() {
        let mut doc = create_dummy_doc(3);
        let op = ExtractTextOperation::new(Some(vec![2, 3]));
        assert!(op.execute(&mut doc).is_ok());

        let text = op.extracted_text.lock().unwrap();
        assert!(text.is_some());
        let extracted = text.as_ref().unwrap();
        assert_eq!(extracted.len(), 2);
    }

    #[test]
    fn test_extract_text_bytes_page_selection_and_legacy_parity() {
        let mut document = create_dummy_doc(3);
        let mut bytes = Vec::new();
        document.inner.save_to(&mut bytes).unwrap();
        let pages = run_extract_text_bytes(&bytes, Some(&[3, 1])).unwrap();
        assert_eq!(pages.len(), 2);
        assert!(pages[0].contains("Test page 3"));
        assert!(pages[1].contains("Test page 1"));

        document.original_bytes = Some(bytes);
        let operation = ExtractTextOperation::new(Some(vec![3, 1]));
        operation.execute(&mut document).unwrap();
        assert_eq!(
            operation.extracted_text.lock().unwrap().as_ref().unwrap(),
            &pages
        );
    }

    #[test]
    fn test_extract_text_bytes_rejects_corrupt_pdf() {
        assert!(run_extract_text_bytes(b"%PDF-1.7\ncorrupt", None).is_err());
    }

    #[test]
    fn test_extract_text_bytes_requires_unlocked_pdf() {
        let mut document = create_dummy_doc(1);
        let encrypt = crate::operations::encrypt::EncryptOperation {
            user_password: Some("user-password".to_owned()),
            owner_password: Some("owner-password".to_owned()),
        };
        encrypt.execute(&mut document).unwrap();
        let mut bytes = Vec::new();
        document.inner.save_to(&mut bytes).unwrap();
        assert!(run_extract_text_bytes(&bytes, None).is_err());
    }

    #[test]
    fn test_needs_ocr_fallback_detects_empty_and_low_density_pages() {
        assert!(needs_ocr_fallback(&[], 20));
        assert!(needs_ocr_fallback(&["".to_owned(), "   \n ".to_owned()], 20));
        assert!(!needs_ocr_fallback(
            &["This page has plenty of native text content.".to_owned()],
            20
        ));
    }

    #[cfg(feature = "ocr")]
    #[test]
    fn test_extract_text_with_ocr_fallback_routes_blank_pdf_to_backend() {
        struct MockOcrBackend;
        impl crate::operations::ocr::OcrBackend for MockOcrBackend {
            fn name(&self) -> &str {
                "mock"
            }
            fn recognize_image(
                &self,
                _image_bytes: &[u8],
                _options: &crate::operations::ocr::OcrOptions,
            ) -> OperationResult<crate::operations::ocr::OcrResult> {
                Ok(crate::operations::ocr::OcrResult {
                    words: vec![crate::operations::ocr::OcrWord {
                        text: "OCR extracted text from scanned page".to_owned(),
                        frame: crate::operations::ocr::OcrBoundingBox {
                            left: 0.0,
                            top: 0.0,
                            width: 100.0,
                            height: 20.0,
                        },
                    }],
                })
            }
        }

        // Create a 1-page PDF with no text (simulating a scanned/image-only page)
        let mut doc = LopdfDocument::new();
        let pages_id = doc.inner.new_object_id();
        let mut page_dict = lopdf::Dictionary::new();
        page_dict.set("Type", "Page");
        page_dict.set("Parent", pages_id);
        page_dict.set(
            "MediaBox",
            vec![0.into(), 0.into(), 200.into(), 200.into()],
        );
        let page_id = doc.inner.add_object(page_dict);

        let mut pages_dict = lopdf::Dictionary::new();
        pages_dict.set("Type", "Pages");
        pages_dict.set("Kids", vec![page_id.into()]);
        pages_dict.set("Count", 1);
        doc.inner
            .objects
            .insert(pages_id, lopdf::Object::Dictionary(pages_dict));

        let mut catalog_dict = lopdf::Dictionary::new();
        catalog_dict.set("Type", "Catalog");
        catalog_dict.set("Pages", pages_id);
        let catalog_id = doc.inner.add_object(catalog_dict);
        doc.inner.trailer.set("Root", catalog_id);
        let mut bytes = Vec::new();
        doc.inner.save_to(&mut bytes).unwrap();

        let res = extract_text_with_ocr_fallback_bytes(
            &bytes,
            None,
            &OcrFallbackOptions::default(),
            Some(&MockOcrBackend),
        )
        .unwrap();
        assert!(res.used_ocr);
        assert_eq!(res.ocr_pages, vec![1]);
        assert_eq!(res.pages, vec!["OCR extracted text from scanned page"]);
    }
}
