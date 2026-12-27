use std::path::PathBuf;

use paperpilot_core::error::PdfError;
use paperpilot_core::traits::{PdfDocument, PdfOperation};
use paperpilot_pdf::document::LopdfDocument;
use paperpilot_pdf::operations::{
    bates::BatesNumberingOperation,
    bookmarks::BookmarksOperation,
    burst::BurstOperation,
    classify::PdfClassifyOperation,
    cleanup::RemoveBlankPagesOperation,
    compare::CompareOperation,
    compress::CompressOperation,
    conversion::{PdfToHtmlOperation, PdfToJsonOperation},
    crop::{CropBox, CropPagesOperation},
    decrypt::DecryptOperation,
    delete::DeletePagesOperation,
    encrypt::EncryptOperation,
    extract::ExtractPagesOperation,
    extract_images::ExtractImagesOperation,
    extract_text::run_extract_text_bytes,
    flatten::FlattenOperation,
    hash::IntegrityHashOperation,
    header_footer::HeaderFooterOperation,
    info::InfoOperation,
    linearize::LinearizeOperation,
    merge::MergeOperation,
    metadata::MetadataOperation,
    page_numbers::PageNumbersOperation,
    pdf_a::PdfAConversionOperation,
    pdf_auto_rotate::{PdfAutoRotateOptions, pdf_auto_rotate_bytes},
    pdf_booklet::{PdfBookletOptions, pdf_booklet_bytes},
    pdf_chunk::ChunkOptions,
    pdf_dedup_streams::{PdfDedupStreamsOptions, pdf_dedup_streams_bytes},
    pdf_extract_patterns::{PdfExtractPatternsOptions, pdf_extract_patterns_bytes},
    pdf_invert_colors::{InvertColorsOptions, invert_pdf_colors},
    pdf_merge_alternate::{PdfMergeAlternateOptions, pdf_merge_alternate_bytes},
    pdf_nup::{PdfNupOptions, pdf_nup_bytes},
    pdf_posterize::{PdfPosterizeOptions, pdf_posterize_bytes},
    pdf_remove_signatures::{PdfRemoveSignaturesOptions, pdf_remove_signatures_bytes},
    pdf_scale_pages::{PdfScalePagesOptions, pdf_scale_pages_bytes},
    pdf_split_by_outline::{PdfSplitByOutlineOptions, pdf_split_by_outline_bytes},
    pdf_stamp::{PdfStampOptions, pdf_stamp_bytes},
    pdf_to_epub::{PdfToEpubOptions, pdf_to_epub_bytes},
    pii::{PiiScanOptions, scan_pii as run_scan_pii},
    redact::{RedactOperation, RedactionSummary},
    reorder::ReorderPagesOperation,
    repair::RepairOperation,
    rotate::RotatePagesOperation,
    sanitize::{SanitizeOptions, sanitize_pdf},
    search::search_pdf_bytes,
    split::SplitOperation,
    table::{TableExtractOptions, extract_tables_bytes},
    validate::ValidateOperation,
    watermark::WatermarkOperation,
};
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyList};

fn map_pdf_err(err: PdfError) -> PyErr {
    match err {
        PdfError::InvalidInput(msg) | PdfError::ParseError(msg) => PyValueError::new_err(msg),
        other => PyRuntimeError::new_err(other.to_string()),
    }
}

fn parse_page_ranges(ranges: &str) -> PyResult<Vec<u32>> {
    let mut points = Vec::new();
    for part in ranges.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let val: u32 = part
            .parse()
            .map_err(|_| PyValueError::new_err(format!("Invalid split page number: {part}")))?;
        if val == 0 {
            return Err(PyValueError::new_err("Page numbers must be >= 1"));
        }
        points.push(val);
    }
    if points.is_empty() {
        return Err(PyValueError::new_err(
            "ranges must contain at least one 1-based page number",
        ));
    }
    Ok(points)
}

/// Merge multiple PDF byte buffers into a single PDF.
#[pyfunction]
fn merge<'py>(py: Python<'py>, pdfs: Vec<Vec<u8>>) -> PyResult<Bound<'py, PyBytes>> {
    if pdfs.is_empty() {
        return Err(PyValueError::new_err("pdfs list must not be empty"));
    }

    let out_bytes = py.detach(|| -> Result<Vec<u8>, PdfError> {
        let mut base_doc = LopdfDocument::from_bytes(&pdfs[0])?;
        for pdf_bytes in pdfs.iter().skip(1) {
            let other_doc = LopdfDocument::from_bytes(pdf_bytes)?;
            MergeOperation::merge_document(&mut base_doc.inner, other_doc.inner)?;
        }

        let mut out = Vec::new();
        base_doc
            .inner
            .save_to(&mut out)
            .map_err(|e| PdfError::Other(format!("Failed to serialize merged PDF: {e}")))?;
        Ok(out)
    });

    let bytes = out_bytes.map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}



/// Split a PDF at 1-based page numbers (e.g. "2,5") and return a list of PDF byte buffers.
#[pyfunction]
fn split<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    ranges: &str,
) -> PyResult<Vec<Bound<'py, PyBytes>>> {
    let split_points = parse_page_ranges(ranges)?;

    let parts = py.detach(|| -> Result<Vec<Vec<u8>>, PdfError> {
        let mut doc = LopdfDocument::from_bytes(&pdf)?;
        let temp_dir = tempfile::tempdir().map_err(PdfError::IoError)?;
        let op = SplitOperation::new(temp_dir.path().to_path_buf(), split_points);
        op.execute(&mut doc)?;

        let mut entries: Vec<PathBuf> = std::fs::read_dir(temp_dir.path())
            .map_err(PdfError::IoError)?
            .filter_map(|e| e.ok().map(|entry| entry.path()))
            .filter(|p| p.extension().is_some_and(|ext| ext == "pdf"))
            .collect();
        entries.sort();

        let mut result = Vec::with_capacity(entries.len());
        for path in entries {
            result.push(std::fs::read(path).map_err(PdfError::IoError)?);
        }
        Ok(result)
    });

    let part_list = parts.map_err(map_pdf_err)?;
    Ok(part_list
        .into_iter()
        .map(|b| PyBytes::new(py, b.as_slice()))
        .collect())
}

/// Compress a PDF using the specified quality preset ("low", "medium", "high", or "1"-"100").
#[pyfunction]
#[pyo3(signature = (pdf, level="medium"))]
fn compress<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    level: &str,
) -> PyResult<Bound<'py, PyBytes>> {
    let level_owned = level.to_string();
    let out_bytes = py.detach(|| -> Result<Vec<u8>, PdfError> {
        let mut doc = LopdfDocument::from_bytes(&pdf)?;
        let op = CompressOperation::new(Some(level_owned));
        op.execute(&mut doc)?;

        let mut out = Vec::new();
        doc.inner
            .save_to(&mut out)
            .map_err(|e| PdfError::Other(format!("Failed to serialize compressed PDF: {e}")))?;
        Ok(out)
    });

    let bytes = out_bytes.map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}



/// Convert a document (PDF, DOCX, PPTX, XLSX, HTML, EPUB) to layout-aware Markdown.
/// Auto-detects format from magic bytes unless `format` is explicitly provided.
/// When `page_chunks=True`, returns a list of per-page dicts (`page`, `text`, `char_count`).
/// When `split_pages=True`, returns a list of per-page Markdown strings.
#[pyfunction]
#[pyo3(signature = (data, format=None, page_chunks=false, split_pages=false, pages=None, include_bbox=false, extract_math=false, extract_figures=false))]
#[allow(clippy::too_many_arguments)]
fn to_markdown<'py>(
    py: Python<'py>,
    data: Vec<u8>,
    format: Option<String>,
    page_chunks: bool,
    split_pages: bool,
    pages: Option<String>,
    include_bbox: bool,
    extract_math: bool,
    extract_figures: bool,
) -> PyResult<Py<PyAny>> {
    if include_bbox && (page_chunks || split_pages) {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "include_bbox cannot be combined with page_chunks or split_pages",
        ));
    }
    if (extract_math || extract_figures) && page_chunks {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "extract_math and extract_figures cannot be combined with page_chunks",
        ));
    }
    if include_bbox && pages.is_some() {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "include_bbox cannot be combined with pages",
        ));
    }
    if page_chunks {
        if pages.is_some() {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "`pages` cannot be combined with `page_chunks=True`",
            ));
        }
        let iter = iter_pages(py, data, format)?;
        return Ok(Py::new(py, iter)?.into_any());
    }
    if split_pages {
        if extract_math || extract_figures {
            let doc = LopdfDocument::from_bytes(&data).map_err(map_pdf_err)?;
            let total_pages = doc.page_count().map_err(map_pdf_err)? as usize;
            let target_pages = if let Some(spec) = pages.as_deref() {
                paperpilot_pdf::operations::conversion::parse_page_range_1based(spec, total_pages)
                    .map_err(map_pdf_err)?
                    .into_iter()
                    .map(|p| p as u32)
                    .collect::<Vec<u32>>()
            } else {
                (1..=total_pages as u32).collect()
            };
            let pages_vec = py
                .detach(|| -> Result<Vec<String>, PdfError> {
                    let mut out = Vec::with_capacity(target_pages.len());
                    for page in target_pages {
                        let md = paperpilot_pdf::operations::multiformat::to_markdown_with_page_options(
                            &data,
                            format.as_deref(),
                            Some(&[page]),
                            false,
                            extract_math,
                            extract_figures,
                        )?;
                        out.push(md);
                    }
                    Ok(out)
                })
                .map_err(map_pdf_err)?;
            return Ok(pages_vec.into_pyobject(py)?.into_any().unbind());
        }
        let pages = py
            .detach(|| {
                paperpilot_pdf::operations::multiformat::to_markdown_pages_with_pages(
                    &data,
                    format.as_deref(),
                    pages.as_deref(),
                )
            })
            .map_err(map_pdf_err)?;
        return Ok(pages.into_pyobject(py)?.into_any().unbind());
    }
    let md = if include_bbox || extract_math || extract_figures {
        let parsed_pages = if let Some(spec) = pages.as_deref() {
            let doc = LopdfDocument::from_bytes(&data).map_err(map_pdf_err)?;
            let total_pages = doc.page_count().map_err(map_pdf_err)? as usize;
            Some(
                paperpilot_pdf::operations::conversion::parse_page_range_1based(spec, total_pages)
                    .map_err(map_pdf_err)?
                    .into_iter()
                    .map(|p| p as u32)
                    .collect::<Vec<u32>>(),
            )
        } else {
            None
        };
        py.detach(|| {
            paperpilot_pdf::operations::multiformat::to_markdown_with_page_options(
                &data,
                format.as_deref(),
                parsed_pages.as_deref(),
                include_bbox,
                extract_math,
                extract_figures,
            )
        })
        .map_err(map_pdf_err)?
    } else {
        py.detach(|| {
            paperpilot_pdf::operations::multiformat::to_markdown_bytes_with_pages(
                &data,
                format.as_deref(),
                pages.as_deref(),
            )
        })
        .map_err(map_pdf_err)?
    };
    Ok(md.into_pyobject(py)?.into_any().unbind())
}

/// Alias for `to_markdown`: convert a document (PDF, Office, Web, Data, Image) to Markdown.
#[pyfunction]
#[pyo3(signature = (data, format=None, page_chunks=false, split_pages=false, pages=None, include_bbox=false, extract_math=false, extract_figures=false))]
#[allow(clippy::too_many_arguments)]
fn document_to_markdown<'py>(
    py: Python<'py>,
    data: Vec<u8>,
    format: Option<String>,
    page_chunks: bool,
    split_pages: bool,
    pages: Option<String>,
    include_bbox: bool,
    extract_math: bool,
    extract_figures: bool,
) -> PyResult<Py<PyAny>> {
    to_markdown(
        py,
        data,
        format,
        page_chunks,
        split_pages,
        pages,
        include_bbox,
        extract_math,
        extract_figures,
    )
}

#[pyclass(unsendable)]
struct PageIterator {
    doc: Option<LopdfDocument>,
    current_page: u32,
    total_pages: u32,
    single_text: Option<String>,
}

#[pymethods]
impl PageIterator {
    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__<'py>(&mut self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyDict>>> {
        if let Some(text) = self.single_text.take() {
            let d = PyDict::new(py);
            d.set_item("page", 1usize)?;
            d.set_item("char_count", text.chars().count())?;
            d.set_item("text", text)?;
            return Ok(Some(d));
        }

        let Some(doc) = self.doc.as_ref() else {
            return Ok(None);
        };

        if self.current_page > self.total_pages {
            return Ok(None);
        }

        let page_num = self.current_page;
        self.current_page += 1;

        let text = doc
            .inner
            .extract_text(&[page_num])
            .map_err(|e| map_pdf_err(paperpilot_core::error::PdfError::ParseError(e.to_string())))?;
        let d = PyDict::new(py);
        d.set_item("page", page_num as usize)?;
        d.set_item("char_count", text.chars().count())?;
        d.set_item("text", text)?;
        Ok(Some(d))
    }
}

/// Lazily iterate over pages of a PDF or document, yielding `{page, char_count, text}` dicts.
#[pyfunction]
#[pyo3(signature = (data, format=None))]
fn iter_pages<'py>(
    py: Python<'py>,
    data: Vec<u8>,
    format: Option<String>,
) -> PyResult<PageIterator> {
    let iter = py
        .detach(|| -> paperpilot_core::error::OperationResult<PageIterator> {
            let detected = paperpilot_pdf::operations::multiformat::detect_format(
                &data,
                format.as_deref(),
            )?;
            if matches!(
                detected,
                paperpilot_pdf::operations::multiformat::DocumentFormat::Pdf
            ) {
                use paperpilot_core::traits::PdfDocument as _;
                let doc = LopdfDocument::from_bytes(&data)?;
                let total_pages = doc.page_count()?;
                Ok(PageIterator {
                    doc: Some(doc),
                    current_page: 1,
                    total_pages,
                    single_text: None,
                })
            } else {
                let md = paperpilot_pdf::operations::multiformat::to_markdown_bytes(
                    &data,
                    format.as_deref(),
                )?;
                Ok(PageIterator {
                    doc: None,
                    current_page: 1,
                    total_pages: 1,
                    single_text: Some(md),
                })
            }
        })
        .map_err(map_pdf_err)?;

    Ok(iter)
}

/// Read AcroForm fields from a PDF as a dict mapping field name to value.
#[pyfunction]
fn read_form<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyDict>> {
    let fields = py
        .detach(|| -> paperpilot_core::error::OperationResult<std::collections::HashMap<String, String>> {
            let doc = LopdfDocument::from_bytes(&pdf)?;
            paperpilot_pdf::operations::form_fill::read_fields(&doc.inner)
        })
        .map_err(map_pdf_err)?;
    let dict = PyDict::new(py);
    for (k, v) in fields {
        dict.set_item(k, v)?;
    }
    Ok(dict)
}

/// Fill AcroForm fields in a PDF and return the modified PDF bytes.
#[pyfunction]
#[pyo3(signature = (pdf, fields, flatten=false))]
fn fill_form<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    fields: std::collections::HashMap<String, String>,
    flatten: bool,
) -> PyResult<Bound<'py, PyBytes>> {
    let out = py
        .detach(|| {
            let cfg = paperpilot_pdf::operations::form_fill::FillFormConfig {
                values: fields,
                flatten,
            };
            paperpilot_pdf::operations::form_fill::run_operation_bytes(&pdf, &cfg)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &out))
}

/// Apply a PDF signature placeholder (AcroForm /SigFlags) and return the modified PDF bytes.
#[pyfunction]
fn sign_pdf<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let out = py
        .detach(|| -> paperpilot_core::error::OperationResult<Vec<u8>> {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            paperpilot_pdf::operations::signature::SignatureOperation::new().execute(&mut doc)?;
            let mut out = Vec::new();
            doc.inner.save_to(&mut out).map_err(PdfError::IoError)?;
            Ok(out)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &out))
}

/// Verify digital signatures in a PDF and return a validation summary dict.
#[pyfunction]
fn verify_signatures<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyDict>> {
    let report_json = py
        .detach(|| {
            let opts =
                paperpilot_pdf::operations::pdf_validate_signatures::PdfValidateSignaturesOptions::default();
            paperpilot_pdf::operations::pdf_validate_signatures::pdf_validate_signatures_bytes(
                &pdf, &opts,
            )
        })
        .map_err(map_pdf_err)?;

    let parsed: serde_json::Value = serde_json::from_slice(&report_json)
        .map_err(|e| PyValueError::new_err(format!("Invalid signature report JSON: {e}")))?;

    let dict = PyDict::new(py);
    dict.set_item("verification_scope", "structural_only")?;
    dict.set_item("cryptographically_verified", false)?;
    let total = parsed
        .get("total_signatures")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let valid = parsed
        .get("valid_signatures")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let all_valid = parsed
        .get("all_valid")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    dict.set_item("total_signatures", total)?;
    dict.set_item("valid_signatures", valid)?;
    dict.set_item("all_valid", all_valid)?;
    dict.set_item("has_signatures", total > 0)?;
    dict.set_item("report_json", String::from_utf8_lossy(&report_json).to_string())?;
    Ok(dict)
}

/// Extract text from a PDF, optionally restricted to specific 1-based page numbers.
#[pyfunction]
#[pyo3(signature = (pdf, pages=None))]
fn extract_text(py: Python<'_>, pdf: Vec<u8>, pages: Option<Vec<u32>>) -> PyResult<String> {
    let extracted = py
        .detach(|| run_extract_text_bytes(&pdf, pages.as_deref()))
        .map_err(map_pdf_err)?;
    Ok(extracted.join("\n\n"))
}

/// Chunk a document (PDF, DOCX, PPTX, XLSX, HTML, EPUB) into RAG-ready semantic chunks.
#[pyfunction]
#[pyo3(signature = (data, max_tokens=512, overlap=50, format=None))]
fn chunk_rag<'py>(
    py: Python<'py>,
    data: Vec<u8>,
    max_tokens: usize,
    overlap: usize,
    format: Option<String>,
) -> PyResult<Bound<'py, PyList>> {
    let chunk_result = py
        .detach(|| {
            let opts = ChunkOptions {
                target_tokens: max_tokens,
                overlap_tokens: overlap,
                ..Default::default()
            };
            paperpilot_pdf::operations::multiformat::chunk_rag_bytes(
                &data,
                format.as_deref(),
                opts,
            )
        })
        .map_err(map_pdf_err)?;

    let list = PyList::empty(py);
    for chunk in chunk_result.chunks {
        let dict = PyDict::new(py);
        dict.set_item("index", chunk.chunk_index)?;
        dict.set_item("text", chunk.text)?;
        dict.set_item("token_count", chunk.estimated_tokens)?;
        dict.set_item("page_start", chunk.page_start)?;
        dict.set_item("page_end", chunk.page_end)?;
        dict.set_item("headings", chunk.headings_context)?;
        list.append(dict)?;
    }
    Ok(list)
}

/// Redact matching text patterns from a PDF.
#[pyfunction]
#[pyo3(signature = (pdf, terms, overlay_text=None))]
fn redact<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    terms: Vec<String>,
    overlay_text: Option<String>,
) -> PyResult<Bound<'py, PyBytes>> {
    if terms.is_empty() {
        return Err(PyValueError::new_err("terms list must not be empty"));
    }

    let out_bytes = py.detach(|| -> Result<Vec<u8>, PdfError> {
        let mut doc = LopdfDocument::from_bytes(&pdf)?;
        let op = RedactOperation::from_patterns(terms, overlay_text);
        op.execute(&mut doc)?;

        let mut out = Vec::new();
        doc.inner
            .save_to(&mut out)
            .map_err(|e| PdfError::Other(format!("Failed to serialize redacted PDF: {e}")))?;
        Ok(out)
    });

    let bytes = out_bytes.map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}



/// Redact matching text terms from a PDF and return `(redacted_pdf_bytes, summary_text)`.
#[pyfunction]
#[pyo3(signature = (pdf, terms, overlay_text=None, detail=false))]
fn redact_with_summary<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    terms: Vec<String>,
    overlay_text: Option<String>,
    detail: bool,
) -> PyResult<(Bound<'py, PyBytes>, String)> {
    if terms.is_empty() {
        return Err(PyValueError::new_err("terms list must not be empty"));
    }

    let result = py.detach(|| -> Result<(Vec<u8>, String), PdfError> {
        let mut doc = LopdfDocument::from_bytes(&pdf)?;
        let op = RedactOperation::from_patterns(terms, overlay_text);
        let summary = op.execute_with_summary(&mut doc, detail)?;

        let mut out = Vec::new();
        doc.inner
            .save_to(&mut out)
            .map_err(|e| PdfError::Other(format!("Failed to serialize redacted PDF: {e}")))?;
        let summary_json = serde_json::to_string(&summary)
            .map_err(|e| PdfError::Other(format!("Failed to serialize redaction summary: {e}")))?;
        Ok((out, summary_json))
    });

    let (bytes, summary_text) = result.map_err(map_pdf_err)?;
    Ok((PyBytes::new(py, &bytes), summary_text))
}

/// Encrypt a PDF with user and optional owner passwords.
#[pyfunction]
#[pyo3(signature = (pdf, user_password, owner_password=None))]
fn encrypt<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    user_password: String,
    owner_password: Option<String>,
) -> PyResult<Bound<'py, PyBytes>> {
    let out_bytes = py.detach(|| -> Result<Vec<u8>, PdfError> {
        let mut doc = LopdfDocument::from_bytes(&pdf)?;
        let op = EncryptOperation {
            user_password: Some(user_password),
            owner_password,
        };
        op.execute(&mut doc)?;

        let mut out = Vec::new();
        doc.inner
            .save_to(&mut out)
            .map_err(|e| PdfError::Other(format!("Failed to serialize encrypted PDF: {e}")))?;
        Ok(out)
    });

    let bytes = out_bytes.map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}



/// Return basic metadata (page_count, version) for a PDF.
#[pyfunction]
fn info<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyDict>> {
    let res = py
        .detach(|| -> Result<paperpilot_pdf::operations::info::PdfInfoResult, PdfError> {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = InfoOperation::new();
            op.execute(&mut doc)?;
            let guard = op
                .result
                .lock()
                .map_err(|_| PdfError::Other("Info mutex poisoned".into()))?;
            guard
                .clone()
                .ok_or_else(|| PdfError::Other("InfoOperation produced no result".into()))
        })
        .map_err(map_pdf_err)?;

    let dict = PyDict::new(py);
    dict.set_item("page_count", res.page_count)?;
    dict.set_item("version", res.version)?;
    Ok(dict)
}

/// Attempt to repair a malformed or truncated PDF.
#[pyfunction]
fn repair<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| RepairOperation::repair_bytes(&pdf))
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Rotate pages in a PDF by a multiple of 90 degrees.
#[pyfunction]
#[pyo3(signature = (pdf, degrees, pages=None))]
fn rotate<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    degrees: u16,
    pages: Option<Vec<u32>>,
) -> PyResult<Bound<'py, PyBytes>> {
    let out_bytes = py.detach(|| -> Result<Vec<u8>, PdfError> {
        let mut doc = LopdfDocument::from_bytes(&pdf)?;
        let op = RotatePagesOperation::new(degrees, pages);
        op.execute(&mut doc)?;

        let mut out = Vec::new();
        doc.inner
            .save_to(&mut out)
            .map_err(|e| PdfError::Other(format!("Failed to serialize rotated PDF: {e}")))?;
        Ok(out)
    });

    let bytes = out_bytes.map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}



/// Add a diagonal text watermark to a PDF.
#[pyfunction]
#[allow(clippy::too_many_arguments)]
#[pyo3(signature = (pdf, text, angle=45.0, opacity=0.2, font_size=None, color=None, pages=None))]
fn watermark<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    text: String,
    angle: f32,
    opacity: f32,
    font_size: Option<f32>,
    color: Option<String>,
    pages: Option<Vec<u32>>,
) -> PyResult<Bound<'py, PyBytes>> {
    let out_bytes = py.detach(|| -> Result<Vec<u8>, PdfError> {
        let mut doc = LopdfDocument::from_bytes(&pdf)?;
        let op = WatermarkOperation {
            text,
            angle,
            opacity,
            font_size,
            color,
            pages,
        };
        op.execute(&mut doc)?;

        let mut out = Vec::new();
        doc.inner
            .save_to(&mut out)
            .map_err(|e| PdfError::Other(format!("Failed to serialize watermarked PDF: {e}")))?;
        Ok(out)
    });

    let bytes = out_bytes.map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}



/// In-memory bytes alias for `merge` (for RAG/FastAPI pipelines).
#[pyfunction]
fn merge_bytes<'py>(py: Python<'py>, pdfs: Vec<Vec<u8>>) -> PyResult<Bound<'py, PyBytes>> {
    merge(py, pdfs)
}

/// In-memory bytes alias for `compress` (for RAG/FastAPI pipelines).
#[pyfunction]
#[pyo3(signature = (pdf, level="medium"))]
fn compress_bytes<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    level: &str,
) -> PyResult<Bound<'py, PyBytes>> {
    compress(py, pdf, level)
}

/// In-memory bytes alias for `to_markdown` (for RAG/FastAPI pipelines).
#[pyfunction]
#[pyo3(signature = (data, format=None))]
fn to_markdown_bytes(py: Python<'_>, data: Vec<u8>, format: Option<String>) -> PyResult<String> {
    py.detach(|| {
        paperpilot_pdf::operations::multiformat::to_markdown_bytes(&data, format.as_deref())
    })
    .map_err(map_pdf_err)
}

/// In-memory bytes alias for `document_to_markdown` (for RAG/FastAPI pipelines).
#[pyfunction]
#[pyo3(signature = (data, format=None))]
fn document_to_markdown_bytes(
    py: Python<'_>,
    data: Vec<u8>,
    format: Option<String>,
) -> PyResult<String> {
    to_markdown_bytes(py, data, format)
}

/// In-memory bytes alias for `extract_text` (for RAG/FastAPI pipelines).
#[pyfunction]
#[pyo3(signature = (pdf, pages=None))]
fn extract_text_bytes(py: Python<'_>, pdf: Vec<u8>, pages: Option<Vec<u32>>) -> PyResult<String> {
    extract_text(py, pdf, pages)
}

/// In-memory bytes alias for `chunk_rag` (for RAG/FastAPI pipelines).
#[pyfunction]
#[pyo3(signature = (data, max_tokens=512, overlap=50, format=None))]
fn chunk_rag_bytes<'py>(
    py: Python<'py>,
    data: Vec<u8>,
    max_tokens: usize,
    overlap: usize,
    format: Option<String>,
) -> PyResult<Bound<'py, PyList>> {
    chunk_rag(py, data, max_tokens, overlap, format)
}

/// In-memory bytes alias for `info` (for RAG/FastAPI pipelines).
#[pyfunction]
fn info_bytes<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyDict>> {
    info(py, pdf)
}

/// In-memory bytes alias for `rotate` (for RAG/FastAPI pipelines).
#[pyfunction]
#[pyo3(signature = (pdf, degrees, pages=None))]
fn rotate_bytes<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    degrees: u16,
    pages: Option<Vec<u32>>,
) -> PyResult<Bound<'py, PyBytes>> {
    rotate(py, pdf, degrees, pages)
}

/// In-memory bytes alias for `watermark` (for RAG/FastAPI pipelines).
#[pyfunction]
#[allow(clippy::too_many_arguments)]
#[pyo3(signature = (pdf, text, angle=45.0, opacity=0.2, font_size=None, color=None, pages=None))]
fn watermark_bytes<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    text: String,
    angle: f32,
    opacity: f32,
    font_size: Option<f32>,
    color: Option<String>,
    pages: Option<Vec<u32>>,
) -> PyResult<Bound<'py, PyBytes>> {
    watermark(py, pdf, text, angle, opacity, font_size, color, pages)
}

/// In-memory bytes alias for `split` (for RAG/FastAPI pipelines).
#[pyfunction]
fn split_bytes<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    ranges: &str,
) -> PyResult<Vec<Bound<'py, PyBytes>>> {
    split(py, pdf, ranges)
}

/// In-memory bytes alias for `redact` (for RAG/FastAPI pipelines).
#[pyfunction]
#[pyo3(signature = (pdf, terms, overlay_text=None))]
fn redact_bytes<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    terms: Vec<String>,
    overlay_text: Option<String>,
) -> PyResult<Bound<'py, PyBytes>> {
    redact(py, pdf, terms, overlay_text)
}

/// In-memory bytes alias for `encrypt` (for RAG/FastAPI pipelines).
#[pyfunction]
#[pyo3(signature = (pdf, user_password, owner_password=None))]
fn encrypt_bytes<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    user_password: String,
    owner_password: Option<String>,
) -> PyResult<Bound<'py, PyBytes>> {
    encrypt(py, pdf, user_password, owner_password)
}

/// In-memory bytes alias for `repair` (for RAG/FastAPI pipelines).
#[pyfunction]
fn repair_bytes<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    repair(py, pdf)
}

fn save_doc(mut doc: LopdfDocument) -> Result<Vec<u8>, PdfError> {
    let mut out = Vec::new();
    doc.inner.save_to(&mut out).map_err(PdfError::IoError)?;
    Ok(out)
}

/// Decrypt a password-protected PDF document.
#[pyfunction]
#[pyo3(signature = (pdf, password=None))]
fn decrypt<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    password: Option<String>,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = DecryptOperation::new(password);
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Sanitize a PDF by stripping metadata, attachments, scripts, thumbnails, and private data.
#[pyfunction]
#[pyo3(signature = (
    pdf,
    remove_metadata=true,
    remove_attachments=true,
    remove_scripts=true,
    remove_thumbnails=true,
    remove_private_data=true
))]
fn sanitize<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    remove_metadata: bool,
    remove_attachments: bool,
    remove_scripts: bool,
    remove_thumbnails: bool,
    remove_private_data: bool,
) -> PyResult<Bound<'py, PyBytes>> {
    let opts = SanitizeOptions {
        remove_metadata,
        remove_attachments,
        remove_scripts,
        remove_thumbnails,
        remove_private_data,
    };
    let bytes = py
        .detach(|| sanitize_pdf(&pdf, &opts).map(|(out, _)| out))
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Flatten interactive form widgets and annotations into static page content.
#[pyfunction]
fn flatten<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = FlattenOperation::new();
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Delete specific 1-based pages from a PDF.
#[pyfunction]
fn delete_pages<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    pages: Vec<u32>,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = DeletePagesOperation::new(pages);
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Reorder pages in a PDF according to a 1-based page order.
#[pyfunction]
fn reorder_pages<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    order: Vec<u32>,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = ReorderPagesOperation::new(order);
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Extract specific 1-based pages into a new PDF.
#[pyfunction]
fn extract_pages<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    pages: Vec<u32>,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = ExtractPagesOperation::new(pages);
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Crop all pages in a PDF to the given bounding box (in points).
#[pyfunction]
fn crop<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    left: f32,
    bottom: f32,
    right: f32,
    top: f32,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = CropPagesOperation::new(CropBox {
                left,
                bottom,
                right,
                top,
            });
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Compare two PDFs and return a dict with `diff_detected` (bool) and `pages` (list[int]).
#[pyfunction]
fn compare<'py>(
    py: Python<'py>,
    pdf_a: Vec<u8>,
    pdf_b: Vec<u8>,
) -> PyResult<Bound<'py, PyDict>> {
    let result = py
        .detach(|| -> Result<(bool, Vec<u32>), PdfError> {
            let mut doc_a = LopdfDocument::from_bytes(&pdf_a)?;
            let mut tmp_b = tempfile::NamedTempFile::new()
                .map_err(PdfError::IoError)?;
            std::io::Write::write_all(&mut tmp_b, &pdf_b)
                .map_err(PdfError::IoError)?;
            let op = CompareOperation {
                input_b: Some(tmp_b.path().to_string_lossy().into_owned()),
                ..Default::default()
            };
            op.execute(&mut doc_a)?;
            let res = op
                .result
                .lock()
                .map_err(|_| PdfError::InvalidInput("Compare mutex poisoned".to_string()))?
                .take()
                .unwrap_or_default();
            Ok((res.diff_detected, res.pages))
        })
        .map_err(map_pdf_err)?;
    let dict = PyDict::new(py);
    dict.set_item("diff_detected", result.0)?;
    dict.set_item("pages", result.1)?;
    Ok(dict)
}

#[pyfunction]
#[pyo3(signature = (pdf, password = None))]
fn decrypt_bytes<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    password: Option<String>,
) -> PyResult<Bound<'py, PyBytes>> {
    decrypt(py, pdf, password)
}

#[pyfunction]
#[pyo3(signature = (
    pdf,
    remove_metadata = true,
    remove_attachments = true,
    remove_scripts = true,
    remove_thumbnails = true,
    remove_private_data = true
))]
fn sanitize_bytes<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    remove_metadata: bool,
    remove_attachments: bool,
    remove_scripts: bool,
    remove_thumbnails: bool,
    remove_private_data: bool,
) -> PyResult<Bound<'py, PyBytes>> {
    sanitize(
        py,
        pdf,
        remove_metadata,
        remove_attachments,
        remove_scripts,
        remove_thumbnails,
        remove_private_data,
    )
}

#[pyfunction]
fn extract_pages_bytes<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    pages: Vec<u32>,
) -> PyResult<Bound<'py, PyBytes>> {
    extract_pages(py, pdf, pages)
}

#[pyfunction]
#[pyo3(signature = (pdf, format = "json".to_string(), pages = None, include_bbox = false))]
fn extract_tables(
    py: Python<'_>,
    pdf: Vec<u8>,
    format: String,
    pages: Option<String>,
    include_bbox: bool,
) -> PyResult<String> {
    py.detach(|| {
        let mut options = TableExtractOptions {
            format,
            include_bbox,
            ..Default::default()
        };
        if let Some(p) = pages {
            options.pages = p;
        }
        let result = extract_tables_bytes(&pdf, &options)?;
        serde_json::to_string(&result)
            .map_err(|e| PdfError::InvalidInput(format!("Serialization error: {e}")))
    })
    .map_err(map_pdf_err)
}

#[pyfunction]
fn search(py: Python<'_>, pdf: Vec<u8>, query: String) -> PyResult<Vec<u32>> {
    py.detach(|| search_pdf_bytes(&pdf, &query))
        .map_err(map_pdf_err)
}

#[pyfunction]
fn scan_pii(py: Python<'_>, pdf: Vec<u8>) -> PyResult<String> {
    py.detach(|| {
        let options = PiiScanOptions::default();
        let report = run_scan_pii(&pdf, &options)?;
        serde_json::to_string(&report)
            .map_err(|e| PdfError::InvalidInput(format!("Serialization error: {e}")))
    })
    .map_err(map_pdf_err)
}

#[pyfunction]
fn bookmarks(py: Python<'_>, pdf: Vec<u8>) -> PyResult<String> {
    py.detach(|| {
        let doc = LopdfDocument::from_bytes(&pdf)?;
        let items = BookmarksOperation::extract(&doc.inner);
        serde_json::to_string(&items)
            .map_err(|e| PdfError::InvalidInput(format!("Serialization error: {e}")))
    })
    .map_err(map_pdf_err)
}

#[pyfunction]
#[pyo3(signature = (pdf, preset = None, custom_css = None))]
fn to_html(
    py: Python<'_>,
    pdf: Vec<u8>,
    preset: Option<String>,
    custom_css: Option<String>,
) -> PyResult<String> {
    py.detach(|| {
        let mut doc = LopdfDocument::from_bytes(&pdf)?;
        let op = PdfToHtmlOperation::with_options(preset, custom_css);
        op.execute(&mut doc)?;
        let html = op
            .extracted_html
            .lock()
            .map_err(|_| PdfError::InvalidInput("HTML mutex poisoned".to_string()))?
            .take()
            .unwrap_or_default();
        Ok(html)
    })
    .map_err(map_pdf_err)
}

#[pyfunction]
#[pyo3(signature = (pdf, document_name = "document.pdf".to_string()))]
fn to_json(py: Python<'_>, pdf: Vec<u8>, document_name: String) -> PyResult<String> {
    py.detach(|| {
        let mut doc = LopdfDocument::from_bytes(&pdf)?;
        let op = PdfToJsonOperation::new(document_name);
        op.execute(&mut doc)?;
        let json = op
            .extracted_json
            .lock()
            .map_err(|_| PdfError::InvalidInput("JSON mutex poisoned".to_string()))?
            .take()
            .unwrap_or_default();
        Ok(json)
    })
    .map_err(map_pdf_err)
}

#[pyfunction]
#[pyo3(signature = (pdf, title = None, author = None, subject = None, keywords = None))]
fn set_metadata<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    title: Option<String>,
    author: Option<String>,
    subject: Option<String>,
    keywords: Option<String>,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let mut op = MetadataOperation::new();
            op.title = title;
            op.author = author;
            op.subject = subject;
            op.keywords = keywords;
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (pdf, position = "bottom-center".to_string(), format = "{n}/{total}".to_string()))]
fn page_numbers<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    position: String,
    format: String,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = PageNumbersOperation::new(position, format);
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (
    pdf,
    target_size = "A4".to_string(),
    scale_factor = 1.0,
    maintain_aspect_ratio = true,
    center_content = true
))]
fn scale_pages<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    target_size: String,
    scale_factor: f32,
    maintain_aspect_ratio: bool,
    center_content: bool,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let options = PdfScalePagesOptions {
                target_size,
                scale_factor,
                maintain_aspect_ratio,
                center_content,
            };
            pdf_scale_pages_bytes(&pdf, &options)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn validate<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyDict>> {
    let valid = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = ValidateOperation::new();
            Ok::<bool, PdfError>(op.execute(&mut doc).is_ok())
        })
        .map_err(map_pdf_err)?;
    let dict = PyDict::new(py);
    dict.set_item("valid", valid)?;
    Ok(dict)
}

#[pyfunction]
fn hash_pdf<'py>(py: Python<'py>, input_path: String) -> PyResult<String> {
    py.detach(|| {
        let bytes = std::fs::read(&input_path)
            .map_err(|e| PdfError::InvalidInput(format!("Failed to read {input_path}: {e}")))?;
        let mut doc = LopdfDocument::from_bytes(&bytes)?;
        let op = IntegrityHashOperation::new(PathBuf::from(&input_path));
        op.execute(&mut doc)?;
        let (hash_hex, _) = op
            .hash_result
            .lock()
            .map_err(|_| PdfError::Other("Failed to acquire hash mutex lock".to_string()))?
            .take()
            .ok_or_else(|| PdfError::Other("Hash result was not populated".to_string()))?;
        Ok::<String, PdfError>(hash_hex)
    })
    .map_err(map_pdf_err)
}

#[pyfunction]
fn burst<'py>(py: Python<'py>, pdf: Vec<u8>, output_dir: String) -> PyResult<Vec<String>> {
    let paths = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let before: std::collections::HashSet<PathBuf> = if PathBuf::from(&output_dir).exists() {
                std::fs::read_dir(&output_dir)
                    .map_err(|e| PdfError::InvalidInput(format!("Failed to read {output_dir}: {e}")))?
                    .filter_map(|e| e.ok().map(|entry| entry.path()))
                    .collect()
            } else {
                std::collections::HashSet::new()
            };
            let op = BurstOperation::new(PathBuf::from(&output_dir));
            op.execute(&mut doc)?;
            let mut out: Vec<String> = std::fs::read_dir(&output_dir)
                .map_err(|e| PdfError::InvalidInput(format!("Failed to read {output_dir}: {e}")))?
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| !before.contains(p))
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            out.sort();
            Ok::<Vec<String>, PdfError>(out)
        })
        .map_err(map_pdf_err)?;
    Ok(paths)
}

#[pyfunction]
#[pyo3(signature = (
    pdf,
    start_number = 1,
    prefix = "".to_string(),
    padding = 6,
    position = "bottom-right".to_string()
))]
fn bates<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    start_number: u32,
    prefix: String,
    padding: usize,
    position: String,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = BatesNumberingOperation::new(start_number, prefix, padding)
                .with_position(position);
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (pdf, text, position = "bottom-center".to_string()))]
fn header_footer<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    text: String,
    position: String,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = HeaderFooterOperation::new(text, position);
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn linearize<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = LinearizeOperation::new();
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (pdf, sensitivity = 1))]
fn cleanup<'py>(py: Python<'py>, pdf: Vec<u8>, sensitivity: u8) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = RemoveBlankPagesOperation::new(sensitivity);
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn classify<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<String> {
    let result = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = PdfClassifyOperation::new();
            op.execute(&mut doc)?;
            let classification = op
                .classification
                .lock()
                .map_err(|_| PdfError::Other("Failed to acquire classification mutex lock".to_string()))?
                .take()
                .ok_or_else(|| PdfError::Other("Classification result was not populated".to_string()))?;
            Ok::<_, PdfError>(classification)
        })
        .map_err(map_pdf_err)?;
    serde_json::to_string(&result)
        .map_err(|e| PyRuntimeError::new_err(format!("Serialization error: {e}")))
}

#[pyfunction]
fn extract_images<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    output_dir: String,
) -> PyResult<Vec<String>> {
    let paths = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let before: std::collections::HashSet<PathBuf> = if PathBuf::from(&output_dir).exists() {
                std::fs::read_dir(&output_dir)
                    .map_err(|e| PdfError::InvalidInput(format!("Failed to read {output_dir}: {e}")))?
                    .filter_map(|e| e.ok().map(|entry| entry.path()))
                    .collect()
            } else {
                std::collections::HashSet::new()
            };
            let op = ExtractImagesOperation::new(PathBuf::from(&output_dir));
            op.execute(&mut doc)?;
            let mut out: Vec<String> = std::fs::read_dir(&output_dir)
                .map_err(|e| PdfError::InvalidInput(format!("Failed to read {output_dir}: {e}")))?
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| !before.contains(p))
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            out.sort();
            Ok::<Vec<String>, PdfError>(out)
        })
        .map_err(map_pdf_err)?;
    Ok(paths)
}

#[pyfunction]
fn auto_rotate<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| pdf_auto_rotate_bytes(&pdf, &PdfAutoRotateOptions::default()))
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn booklet<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| pdf_booklet_bytes(&pdf, &PdfBookletOptions::default()))
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn dedup_streams<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| pdf_dedup_streams_bytes(&pdf, &PdfDedupStreamsOptions::default()))
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (pdf, pattern))]
fn extract_patterns<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    pattern: String,
) -> PyResult<String> {
    let report = py
        .detach(|| {
            let mut patterns = std::collections::HashMap::new();
            patterns.insert("match".to_string(), pattern);
            let options = PdfExtractPatternsOptions {
                patterns,
                ..Default::default()
            };
            pdf_extract_patterns_bytes(&pdf, &options)
        })
        .map_err(map_pdf_err)?;
    String::from_utf8(report)
        .map_err(|e| PyRuntimeError::new_err(format!("Invalid UTF-8 in report: {e}")))
}

#[pyfunction]
fn invert_colors<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let options = InvertColorsOptions {
                mode: None,
                pages: None,
            };
            invert_pdf_colors(&mut doc.inner, &options)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn merge_alternate<'py>(
    py: Python<'py>,
    pdf_a: Vec<u8>,
    pdf_b: Vec<u8>,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            pdf_merge_alternate_bytes(&pdf_a, &pdf_b, &PdfMergeAlternateOptions::default())
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (pdf, pages_per_sheet = 2))]
fn nup<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    pages_per_sheet: u32,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let options = PdfNupOptions {
                nup: pages_per_sheet,
                ..Default::default()
            };
            pdf_nup_bytes(&pdf, &options)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (pdf, sheet_size = "A4".to_string()))]
fn posterize<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    sheet_size: String,
) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let options = PdfPosterizeOptions {
                target_sheet: sheet_size,
                ..Default::default()
            };
            pdf_posterize_bytes(&pdf, &options)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn remove_signatures<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            pdf_remove_signatures_bytes(&pdf, &PdfRemoveSignaturesOptions::default())
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn split_by_outline<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            pdf_split_by_outline_bytes(&pdf, &PdfSplitByOutlineOptions::default())
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (pdf, image_data))]
fn stamp<'py>(py: Python<'py>, pdf: Vec<u8>, image_data: String) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let options = PdfStampOptions {
                image_data: Some(image_data),
                ..Default::default()
            };
            pdf_stamp_bytes(&pdf, &options)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn to_epub<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| pdf_to_epub_bytes(&pdf, &PdfToEpubOptions::default()))
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (path, max_depth=None, include_content=false, preview_chars=200, format="json", include_bbox=false, include_counts=false))]
fn to_tree<'py>(
    py: Python<'py>,
    path: String,
    max_depth: Option<usize>,
    include_content: bool,
    preview_chars: usize,
    format: &str,
    include_bbox: bool,
    include_counts: bool,
) -> PyResult<Bound<'py, PyBytes>> {
    let pdf = std::fs::read(&path).map_err(|e| PyErr::new::<pyo3::exceptions::PyIOError, _>(e.to_string()))?;
    let options = paperpilot_pdf::operations::to_tree::ToTreeOptions {
        max_depth,
        include_content,
        preview_chars,
        format: format.to_string(),
        include_bbox,
        include_counts,
    };
    let bytes = py
        .detach(|| paperpilot_pdf::operations::to_tree::to_tree_bytes(&pdf, &options))
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
#[pyo3(signature = (pdf, max_depth=None, include_content=false, preview_chars=200, format="json", include_bbox=false, include_counts=false))]
fn to_tree_bytes<'py>(
    py: Python<'py>,
    pdf: Vec<u8>,
    max_depth: Option<usize>,
    include_content: bool,
    preview_chars: usize,
    format: &str,
    include_bbox: bool,
    include_counts: bool,
) -> PyResult<Bound<'py, PyBytes>> {
    let options = paperpilot_pdf::operations::to_tree::ToTreeOptions {
        max_depth,
        include_content,
        preview_chars,
        format: format.to_string(),
        include_bbox,
        include_counts,
    };
    let bytes = py
        .detach(|| paperpilot_pdf::operations::to_tree::to_tree_bytes(&pdf, &options))
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn to_pdfa<'py>(py: Python<'py>, pdf: Vec<u8>) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| {
            let mut doc = LopdfDocument::from_bytes(&pdf)?;
            let op = PdfAConversionOperation::new();
            op.execute(&mut doc)?;
            save_doc(doc)
        })
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &bytes))
}

struct ToolCatalogEntry {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    category: &'static str,
}

const TOOL_CATALOG: &[ToolCatalogEntry] = &[
    ToolCatalogEntry {
        id: "merge",
        name: "Merge PDFs",
        description: "Merge multiple PDF documents into a single PDF.",
        category: "organize",
    },
    ToolCatalogEntry {
        id: "split",
        name: "Split PDF",
        description: "Split a PDF at the specified 1-based page break points.",
        category: "organize",
    },
    ToolCatalogEntry {
        id: "compress",
        name: "Compress PDF",
        description: "Compress a PDF document (low, medium, high).",
        category: "optimize",
    },
    ToolCatalogEntry {
        id: "to_markdown",
        name: "PDF to Markdown",
        description: "Convert a PDF document into layout-aware Markdown.",
        category: "ai",
    },
    ToolCatalogEntry {
        id: "extract_text",
        name: "Extract Text",
        description: "Extract plain text from a PDF document.",
        category: "extract",
    },
    ToolCatalogEntry {
        id: "chunk_rag",
        name: "Chunk PDF for RAG",
        description: "Split a PDF into semantic RAG chunks with token counts.",
        category: "ai",
    },
    ToolCatalogEntry {
        id: "redact",
        name: "Redact PDF",
        description: "Redact matching text terms from a PDF document.",
        category: "security",
    },
    ToolCatalogEntry {
        id: "encrypt",
        name: "Encrypt PDF",
        description: "Encrypt a PDF document with user/owner passwords.",
        category: "security",
    },
    ToolCatalogEntry {
        id: "info",
        name: "PDF Info",
        description: "Return page count and PDF version metadata.",
        category: "inspect",
    },
    ToolCatalogEntry {
        id: "repair",
        name: "Repair PDF",
        description: "Repair a damaged PDF document.",
        category: "optimize",
    },
    ToolCatalogEntry {
        id: "rotate",
        name: "Rotate Pages",
        description: "Rotate PDF pages by 90, 180, or 270 degrees.",
        category: "organize",
    },
    ToolCatalogEntry {
        id: "watermark",
        name: "Watermark PDF",
        description: "Stamp a text watermark across PDF pages.",
        category: "edit",
    },
        ToolCatalogEntry {
        id: "ocr-image",
        name: "ocr-image",
        description: "Scaffolded ocr-image operation.",
        category: "pdf",
    },
        ToolCatalogEntry {
        id: "to_tree",
        name: "to_tree",
        description: "Scaffolded to_tree operation.",
        category: "pdf",
    },
        ToolCatalogEntry {
        id: "pdf_ua_lint",
        name: "pdf_ua_lint",
        description: "Scaffolded pdf_ua_lint operation.",
        category: "pdf",
    },
        ToolCatalogEntry {
        id: "pdf_fingerprint",
        name: "pdf_fingerprint",
        description: "Scaffolded pdf_fingerprint operation.",
        category: "pdf",
    },
    // PENTA_SCAFFOLD_TOOL_CATALOG_MARKER
];

fn list_tools_impl() -> Vec<serde_json::Value> {
    TOOL_CATALOG
        .iter()
        .map(|t| {
            serde_json::json!({
                "id": t.id,
                "name": t.name,
                "description": t.description,
                "category": t.category,
            })
        })
        .collect()
}

fn run_tool_impl(tool_id: &str, params_json: &str) -> Result<String, PdfError> {
    let params: serde_json::Value = if params_json.trim().is_empty() {
        serde_json::json!({})
    } else {
        serde_json::from_str(params_json)
            .map_err(|e| PdfError::InvalidInput(format!("Invalid params_json: {e}")))?
    };

    match tool_id {
        "list_tools" => serde_json::to_string(&list_tools_impl())
            .map_err(|e| PdfError::InvalidInput(format!("Serialization error: {e}"))),
        "info" => {
            let path = params
                .get("input_path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| PdfError::InvalidInput("Missing 'input_path' string".to_string()))?;
            let bytes = std::fs::read(path)
                .map_err(|e| PdfError::InvalidInput(format!("Failed to read {path}: {e}")))?;
            let doc = LopdfDocument::from_bytes(&bytes)?;
            let page_count = doc.inner.get_pages().len();
            let version = doc.inner.version.clone();
            serde_json::to_string(&serde_json::json!({
                "page_count": page_count,
                "version": version,
            }))
            .map_err(|e| PdfError::InvalidInput(format!("Serialization error: {e}")))
        }
        "extract_text" => {
            let path = params
                .get("input_path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| PdfError::InvalidInput("Missing 'input_path' string".to_string()))?;
            let bytes = std::fs::read(path)
                .map_err(|e| PdfError::InvalidInput(format!("Failed to read {path}: {e}")))?;
            let pages: Option<Vec<u32>> = params
                .get("pages")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_u64().map(|n| n as u32))
                        .collect()
                });
            let text = run_extract_text_bytes(&bytes, pages.as_deref())?;
            serde_json::to_string(&serde_json::json!({ "text": text }))
                .map_err(|e| PdfError::InvalidInput(format!("Serialization error: {e}")))
        }
        "pdf_ua_lint" => {
            let path = params
                .get("input_path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| PdfError::InvalidInput("Missing 'input_path' string".to_string()))?;
            let bytes = std::fs::read(path)
                .map_err(|e| PdfError::InvalidInput(format!("Failed to read {path}: {e}")))?;
            let result = paperpilot_pdf::pdf_ua_lint_bytes(&bytes)?;
            serde_json::to_string(&result)
                .map_err(|e| PdfError::InvalidInput(format!("Serialization error: {e}")))
        }
        "pdf_fingerprint" => {
            let path = params
                .get("input_path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| PdfError::InvalidInput("Missing 'input_path' string".to_string()))?;
            let bytes = std::fs::read(path)
                .map_err(|e| PdfError::InvalidInput(format!("Failed to read {path}: {e}")))?;
            let options_val = params.get("options").unwrap_or(&params);
            let mode = options_val
                .get("mode")
                .and_then(|v| v.as_str())
                .unwrap_or("embed");
            if mode == "extract" {
                let secret = options_val.get("secret").and_then(|v| v.as_str());
                let payload = paperpilot_pdf::pdf_fingerprint_extract_bytes(&bytes, secret)?;
                serde_json::to_string(&payload)
                    .map_err(|e| PdfError::InvalidInput(format!("Serialization error: {e}")))
            } else {
                let recipient_id = options_val
                    .get("recipient_id")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| {
                        PdfError::InvalidInput("Missing 'recipient_id' string".to_string())
                    })?
                    .to_string();
                let opts = paperpilot_pdf::PdfFingerprintOptions {
                    recipient_id,
                    secret: options_val
                        .get("secret")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                    issued_at: options_val
                        .get("issued_at")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                    metadata: options_val
                        .get("metadata")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                };
                let out = paperpilot_pdf::pdf_fingerprint_embed_bytes(&bytes, &opts)?;
                if let Some(out_path) = params.get("output_path").and_then(|v| v.as_str()) {
                    std::fs::write(out_path, &out).map_err(|e| {
                        PdfError::InvalidInput(format!("Failed to write {out_path}: {e}"))
                    })?;
                }
                serde_json::to_string(&serde_json::json!({
                    "embedded": true,
                    "bytes_len": out.len(),
                }))
                .map_err(|e| PdfError::InvalidInput(format!("Serialization error: {e}")))
            }
        }
        _ => {
            if TOOL_CATALOG.iter().any(|t| t.id == tool_id) {
                Err(PdfError::InvalidInput(format!(
                    "Tool '{tool_id}' is registered; call its dedicated Python function `paperpilot.{tool_id}(...)` directly."
                )))
            } else {
                Err(PdfError::InvalidInput(format!(
                    "Unknown tool_id '{tool_id}'. Call list_tools() to see available tools."
                )))
            }
        }
    }
}

/// List all registered PaperPilot tools in Python.
#[pyfunction]
fn list_tools(py: Python<'_>) -> PyResult<Py<PyList>> {
    let list = PyList::empty(py);
    for entry in TOOL_CATALOG {
        let d = PyDict::new(py);
        d.set_item("id", entry.id)?;
        d.set_item("name", entry.name)?;
        d.set_item("description", entry.description)?;
        d.set_item("category", entry.category)?;
        list.append(d)?;
    }
    Ok(list.unbind())
}

/// Run a PaperPilot tool by ID with a JSON parameter string.
#[pyfunction]
#[pyo3(signature = (tool_id, params_json = "{}"))]
fn run_tool(py: Python<'_>, tool_id: &str, params_json: &str) -> PyResult<String> {
    py.detach(|| run_tool_impl(tool_id, params_json))
        .map_err(map_pdf_err)
}

/// Lint PDF bytes against PDF/UA-1 accessibility requirements, returning JSON.
#[pyfunction]
fn pdf_ua_lint_bytes(py: Python<'_>, pdf: Vec<u8>) -> PyResult<String> {
    let result = py
        .detach(|| paperpilot_pdf::pdf_ua_lint_bytes(&pdf))
        .map_err(map_pdf_err)?;
    serde_json::to_string(&result)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
}

/// Embed a steganographic fingerprint into PDF bytes.
#[pyfunction]
#[pyo3(signature = (pdf, recipient_id, secret = None, issued_at = None, metadata = None))]
fn pdf_fingerprint_embed_bytes(
    py: Python<'_>,
    pdf: Vec<u8>,
    recipient_id: String,
    secret: Option<String>,
    issued_at: Option<String>,
    metadata: Option<String>,
) -> PyResult<Py<PyBytes>> {
    let opts = paperpilot_pdf::PdfFingerprintOptions {
        recipient_id,
        secret,
        issued_at,
        metadata,
    };
    let out = py
        .detach(|| paperpilot_pdf::pdf_fingerprint_embed_bytes(&pdf, &opts))
        .map_err(map_pdf_err)?;
    Ok(PyBytes::new(py, &out).unbind())
}

/// Extract and verify a steganographic fingerprint from PDF bytes, returning JSON.
#[pyfunction]
#[pyo3(signature = (pdf, secret = None))]
fn pdf_fingerprint_extract_bytes(
    py: Python<'_>,
    pdf: Vec<u8>,
    secret: Option<String>,
) -> PyResult<String> {
    let result = py
        .detach(|| paperpilot_pdf::pdf_fingerprint_extract_bytes(&pdf, secret.as_deref()))
        .map_err(map_pdf_err)?;
    serde_json::to_string(&result)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
}

/// Native Python bindings for PaperPilot.
/// Extract text directly from PNG/JPEG image bytes using local OCR.
#[pyfunction]
#[pyo3(signature = (image, language=None))]
fn ocr_image(py: Python<'_>, image: &[u8], language: Option<String>) -> PyResult<String> {
    let options = paperpilot_pdf::operations::ocr_image::OcrImageOptions { language };
    py.detach(|| paperpilot_pdf::operations::ocr_image::ocr_image_bytes(image, &options))
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
}

#[pymodule]
fn _paperpilot(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_function(wrap_pyfunction!(list_tools, m)?)?;
    m.add_function(wrap_pyfunction!(run_tool, m)?)?;
    m.add_function(wrap_pyfunction!(merge, m)?)?;
    m.add_function(wrap_pyfunction!(split, m)?)?;
    m.add_function(wrap_pyfunction!(compress, m)?)?;
    m.add_function(wrap_pyfunction!(to_markdown, m)?)?;
    m.add_function(wrap_pyfunction!(document_to_markdown, m)?)?;
    m.add_function(wrap_pyfunction!(iter_pages, m)?)?;
    m.add_function(wrap_pyfunction!(read_form, m)?)?;
    m.add_function(wrap_pyfunction!(fill_form, m)?)?;
    m.add_function(wrap_pyfunction!(sign_pdf, m)?)?;
    m.add_function(wrap_pyfunction!(verify_signatures, m)?)?;
    m.add_function(wrap_pyfunction!(extract_text, m)?)?;
    m.add_function(wrap_pyfunction!(chunk_rag, m)?)?;
    m.add_function(wrap_pyfunction!(redact, m)?)?;
    m.add_function(wrap_pyfunction!(redact_with_summary, m)?)?;
    m.add_function(wrap_pyfunction!(encrypt, m)?)?;
    m.add_function(wrap_pyfunction!(info, m)?)?;
    m.add_function(wrap_pyfunction!(repair, m)?)?;
    m.add_function(wrap_pyfunction!(rotate, m)?)?;
    m.add_function(wrap_pyfunction!(watermark, m)?)?;
    m.add_function(wrap_pyfunction!(merge_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(compress_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(to_markdown_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(document_to_markdown_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(extract_text_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(chunk_rag_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(info_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(rotate_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(watermark_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(split_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(redact_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(encrypt_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(repair_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(decrypt, m)?)?;
    m.add_function(wrap_pyfunction!(sanitize, m)?)?;
    m.add_function(wrap_pyfunction!(flatten, m)?)?;
    m.add_function(wrap_pyfunction!(delete_pages, m)?)?;
    m.add_function(wrap_pyfunction!(reorder_pages, m)?)?;
    m.add_function(wrap_pyfunction!(extract_pages, m)?)?;
    m.add_function(wrap_pyfunction!(crop, m)?)?;
    m.add_function(wrap_pyfunction!(compare, m)?)?;
    m.add_function(wrap_pyfunction!(decrypt_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(sanitize_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(extract_pages_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(extract_tables, m)?)?;
    m.add_function(wrap_pyfunction!(search, m)?)?;
    m.add_function(wrap_pyfunction!(scan_pii, m)?)?;
    m.add_function(wrap_pyfunction!(bookmarks, m)?)?;
    m.add_function(wrap_pyfunction!(to_html, m)?)?;
    m.add_function(wrap_pyfunction!(to_json, m)?)?;
    m.add_function(wrap_pyfunction!(set_metadata, m)?)?;
    m.add_function(wrap_pyfunction!(page_numbers, m)?)?;
    m.add_function(wrap_pyfunction!(scale_pages, m)?)?;
    m.add_function(wrap_pyfunction!(validate, m)?)?;
    m.add_function(wrap_pyfunction!(hash_pdf, m)?)?;
    m.add_function(wrap_pyfunction!(burst, m)?)?;
    m.add_function(wrap_pyfunction!(bates, m)?)?;
    m.add_function(wrap_pyfunction!(header_footer, m)?)?;
    m.add_function(wrap_pyfunction!(linearize, m)?)?;
    m.add_function(wrap_pyfunction!(cleanup, m)?)?;
    m.add_function(wrap_pyfunction!(classify, m)?)?;
    m.add_function(wrap_pyfunction!(extract_images, m)?)?;
    m.add_function(wrap_pyfunction!(auto_rotate, m)?)?;
    m.add_function(wrap_pyfunction!(booklet, m)?)?;
    m.add_function(wrap_pyfunction!(dedup_streams, m)?)?;
    m.add_function(wrap_pyfunction!(extract_patterns, m)?)?;
    m.add_function(wrap_pyfunction!(invert_colors, m)?)?;
    m.add_function(wrap_pyfunction!(merge_alternate, m)?)?;
    m.add_function(wrap_pyfunction!(nup, m)?)?;
    m.add_function(wrap_pyfunction!(posterize, m)?)?;
    m.add_function(wrap_pyfunction!(remove_signatures, m)?)?;
    m.add_function(wrap_pyfunction!(split_by_outline, m)?)?;
    m.add_function(wrap_pyfunction!(stamp, m)?)?;
    m.add_function(wrap_pyfunction!(to_epub, m)?)?;
    m.add_function(wrap_pyfunction!(to_tree, m)?)?;
    m.add_function(wrap_pyfunction!(to_tree_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(ocr_image, m)?)?;
    m.add_function(wrap_pyfunction!(to_pdfa, m)?)?;
    m.add_function(wrap_pyfunction!(pdf_ua_lint_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(pdf_fingerprint_embed_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(pdf_fingerprint_extract_bytes, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_minimal_pdf(text: &str) -> Vec<u8> {
        let stream = format!("BT /F1 12 Tf 72 720 Td ({text}) Tj ET");
        let objs = vec![
            "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_string(),
            "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n".to_string(),
            "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>\nendobj\n".to_string(),
            format!(
                "4 0 obj\n<< /Length {} >>\nstream\n{}\nendstream\nendobj\n",
                stream.len(),
                stream
            ),
            "5 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n".to_string(),
        ];

        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offsets = Vec::with_capacity(objs.len());
        for obj in &objs {
            offsets.push(out.len());
            out.extend_from_slice(obj.as_bytes());
        }
        let xref_pos = out.len();
        out.extend_from_slice(
            format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes(),
        );
        for off in offsets {
            out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
                objs.len() + 1
            )
            .as_bytes(),
        );
        out
    }

    #[test]
    fn test_info_operation() {
        let pdf = make_minimal_pdf("Info Test");
        let mut doc = LopdfDocument::from_bytes(&pdf).unwrap();
        let op = InfoOperation::new();
        op.execute(&mut doc).unwrap();
        let res = op.result.lock().unwrap().clone().unwrap();
        assert_eq!(res.page_count, 1);
        assert!(!res.version.is_empty());
    }

    #[test]
    fn test_extract_text_and_markdown() {
        let pdf = make_minimal_pdf("PaperPilot Rust Test");
        let pages = run_extract_text_bytes(&pdf, None).unwrap();
        assert_eq!(pages.len(), 1);
        assert!(pages[0].contains("PaperPilot"));

        let filtered = run_extract_text_bytes(&pdf, Some(&[1])).unwrap();
        assert_eq!(filtered.len(), 1);
        assert!(filtered[0].contains("PaperPilot"));
    }

    #[test]
    fn test_chunk_rag_bytes() {
        let pdf = make_minimal_pdf("Chunking test sentence for PaperPilot RAG.");
        let mut opts = ChunkOptions::default();
        opts.target_tokens = 128;
        opts.overlap_tokens = 16;
        let result = paperpilot_pdf::operations::multiformat::chunk_rag_bytes(&pdf, None, opts).unwrap();
        assert!(!result.chunks.is_empty());
        assert!(result.chunks[0].text.contains("PaperPilot"));
    }

    #[test]
    fn test_merge_and_split_operations() {
        let p1 = make_minimal_pdf("Page One");
        let p2 = make_minimal_pdf("Page Two");

        let mut base_doc = LopdfDocument::from_bytes(&p1).unwrap();
        let mut tf = tempfile::NamedTempFile::new().unwrap();
        tf.write_all(&p2).unwrap();
        let merge_op = MergeOperation::new(vec![tf.path().to_path_buf()]);
        merge_op.execute(&mut base_doc).unwrap();

        let mut merged_bytes = Vec::new();
        base_doc.inner.save_to(&mut merged_bytes).unwrap();

        let mut merged_doc = LopdfDocument::from_bytes(&merged_bytes).unwrap();
        let info_op = InfoOperation::new();
        info_op.execute(&mut merged_doc).unwrap();
        assert_eq!(info_op.result.lock().unwrap().as_ref().unwrap().page_count, 2);

        let temp_dir = tempfile::tempdir().unwrap();
        let split_op = SplitOperation::new(temp_dir.path().to_path_buf(), vec![1]);
        split_op.execute(&mut merged_doc).unwrap();

        let mut parts: Vec<PathBuf> = std::fs::read_dir(temp_dir.path())
            .unwrap()
            .filter_map(|e| e.ok().map(|entry| entry.path()))
            .filter(|p| p.extension().is_some_and(|ext| ext == "pdf"))
            .collect();
        parts.sort();
        assert_eq!(parts.len(), 2);
    }

    #[test]
    fn test_compress_redact_encrypt_repair() {
        let pdf = make_minimal_pdf("SecretToken123");

        let mut doc = LopdfDocument::from_bytes(&pdf).unwrap();
        CompressOperation::new(Some("medium".to_string()))
            .execute(&mut doc)
            .unwrap();
        let mut out = Vec::new();
        doc.inner.save_to(&mut out).unwrap();
        assert!(out.starts_with(b"%PDF-"));

        let mut doc = LopdfDocument::from_bytes(&pdf).unwrap();
        RedactOperation::from_patterns(vec!["SecretToken123".to_string()], None)
            .execute(&mut doc)
            .unwrap();
        let mut out = Vec::new();
        doc.inner.save_to(&mut out).unwrap();
        assert!(out.starts_with(b"%PDF-"));

        let mut doc = LopdfDocument::from_bytes(&pdf).unwrap();
        EncryptOperation {
            user_password: Some("pass".to_string()),
            owner_password: None,
        }
        .execute(&mut doc)
        .unwrap();
        let mut out = Vec::new();
        doc.inner.save_to(&mut out).unwrap();
        assert!(out.starts_with(b"%PDF-"));

        let repaired = RepairOperation::repair_bytes(&pdf).unwrap();
        assert!(repaired.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_rotate_and_watermark_operations() {
        let pdf = make_minimal_pdf("Rotate and Watermark");

        let mut doc = LopdfDocument::from_bytes(&pdf).unwrap();
        RotatePagesOperation::new(90, None)
            .execute(&mut doc)
            .unwrap();
        let mut out = Vec::new();
        doc.inner.save_to(&mut out).unwrap();
        assert!(out.starts_with(b"%PDF-"));

        let mut doc = LopdfDocument::from_bytes(&pdf).unwrap();
        WatermarkOperation {
            text: "CONFIDENTIAL".to_string(),
            angle: 45.0,
            opacity: 0.25,
            font_size: None,
            color: None,
            pages: None,
        }
        .execute(&mut doc)
        .unwrap();
        let mut out = Vec::new();
        doc.inner.save_to(&mut out).unwrap();
        assert!(out.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_list_tools_and_run_tool() {
        let tools = list_tools_impl();
        assert!(tools.len() >= 12);
        assert!(tools.iter().any(|t| t["id"] == "info"));
        assert!(tools.iter().any(|t| t["id"] == "extract_text"));

        let listed_json = run_tool_impl("list_tools", "{}").unwrap();
        assert!(listed_json.contains("\"id\":\"info\""));

        let pdf = make_minimal_pdf("RunTool Rust Test");
        let tmp = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(tmp.path(), &pdf).unwrap();
        let params = serde_json::json!({
            "input_path": tmp.path().to_string_lossy()
        })
        .to_string();

        let info_out = run_tool_impl("info", &params).unwrap();
        assert!(info_out.contains("\"page_count\":1"));

        let text_out = run_tool_impl("extract_text", &params).unwrap();
        assert!(text_out.contains("RunTool Rust Test"));

        assert!(run_tool_impl("nonexistent_tool", "{}").is_err());
    }

    #[test]
    fn test_pdf_ua_lint_and_fingerprint_roundtrip() {
        let pdf = make_minimal_pdf("Fingerprint & UA Lint Test");
        let tmp_in = tempfile::NamedTempFile::new().unwrap();
        let tmp_out = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(tmp_in.path(), &pdf).unwrap();

        // pdf_ua_lint via run_tool_impl
        let lint_params = serde_json::json!({
            "input_path": tmp_in.path().to_string_lossy()
        })
        .to_string();
        let lint_out = run_tool_impl("pdf_ua_lint", &lint_params).unwrap();
        assert!(lint_out.contains("\"compliant\""));
        assert!(lint_out.contains("\"score\""));

        // pdf_fingerprint embed via run_tool_impl
        let embed_params = serde_json::json!({
            "input_path": tmp_in.path().to_string_lossy(),
            "output_path": tmp_out.path().to_string_lossy(),
            "options": {
                "recipient_id": "user-42",
                "secret": "top-secret"
            }
        })
        .to_string();
        let embed_out = run_tool_impl("pdf_fingerprint", &embed_params).unwrap();
        assert!(embed_out.contains("\"embedded\":true"));

        // pdf_fingerprint extract via run_tool_impl
        let extract_params = serde_json::json!({
            "input_path": tmp_out.path().to_string_lossy(),
            "options": {
                "mode": "extract",
                "secret": "top-secret"
            }
        })
        .to_string();
        let extract_out = run_tool_impl("pdf_fingerprint", &extract_params).unwrap();
        assert!(extract_out.contains("\"recipient_id\":\"user-42\""));
        assert!(extract_out.contains("\"valid\":true"));
    }
}
