#![allow(clippy::collapsible_if)]
#![allow(clippy::collapsible_match)]
#![allow(clippy::ptr_arg)]
#![allow(clippy::needless_borrow)]
pub mod annotate;
pub mod ask;
pub mod doctor;
#[cfg(feature = "pdf")]
pub mod fill_batch;
pub mod group_a;
pub mod group_b;
pub mod group_c;
pub mod group_d;
pub mod group_e;
pub mod images_to_gif;
pub mod img_convert;
pub mod img_crop_to_content;
pub mod img_deskew;
pub mod img_optimize_for_llm;
pub mod img_redact;
#[cfg(feature = "office")]
#[cfg(feature = "office")]
pub mod office;
pub mod pdf_attachments;
pub mod pdf_auto_rotate;
pub mod pdf_booklet;
pub mod pdf_change_permissions;
pub mod pdf_chunk;
pub mod pdf_comic_archive;
pub mod pdf_dedup_streams;
pub mod pdf_edit_text;
pub mod pdf_extract_patterns;
pub mod pdf_invert_colors;
pub mod pdf_merge_alternate;
pub mod pdf_nup;
pub mod pdf_overlay_underlay;
pub mod pdf_posterize;
pub mod pdf_remove_signatures;
pub mod pdf_scale_pages;
pub mod pdf_split_by_outline;
pub mod pdf_split_scanned_book;
pub mod pdf_stamp;
pub mod pdf_stitch_canvas;
pub mod pdf_timestamp;
pub mod pdf_to_epub;
pub mod pdf_to_gif;
pub mod pdf_validate_signatures;
pub mod pii;
pub mod sanitize;
pub mod showcase_gif;
pub mod table;
pub mod validate;
pub mod workflow;
pub mod ocr_image;
pub mod ocr_setup;
pub mod to_tree;
pub mod pdf_ua_lint;
pub mod pdf_fingerprint;

use crate::cli::{
    AiMediaCommands, Commands, DocumentOpsCommands, ExtendedPdfCommands, ExtractionCommands,
};
use paperpilot_core::error::OperationResult;
use std::sync::atomic::{AtomicBool, Ordering};

static FORCE_MMAP: AtomicBool = AtomicBool::new(false);

/// Configures whether CLI commands force zero-copy `memmap2` loading regardless of file size.
pub fn set_force_mmap(enabled: bool) {
    FORCE_MMAP.store(enabled, Ordering::Relaxed);
}

/// Returns `true` if `--mmap` (or `PAPERPILOT_MMAP=1/true`) is active.
pub fn is_force_mmap() -> bool {
    FORCE_MMAP.load(Ordering::Relaxed)
        || std::env::var("PAPERPILOT_MMAP")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
}

/// Returns the threshold override (`Some(1)` when forced, `None` for the default 10 MB auto-detection).
pub fn mmap_threshold() -> Option<u64> {
    if is_force_mmap() { Some(1) } else { None }
}

/// Returns `true` if memory-mapped streaming should be used for `path` (via `--mmap` or file >= 10 MB).
pub fn should_use_mmap(path: &std::path::Path) -> bool {
    if is_force_mmap() {
        return true;
    }
    std::fs::metadata(path)
        .map(|m| m.len() >= paperpilot_core::document_source::DEFAULT_MMAP_THRESHOLD_BYTES)
        .unwrap_or(false)
}

/// Opens a [`DocumentSource`] using `--mmap` or the default 10 MB auto-detection threshold.
pub fn open_document_source(
    path: &std::path::Path,
) -> OperationResult<paperpilot_core::document_source::DocumentSource> {
    paperpilot_core::document_source::DocumentSource::open(path, mmap_threshold())
        .map_err(paperpilot_core::error::PdfError::IoError)
}

/// Loads a [`LopdfDocument`] using zero-copy `memmap2` when `--mmap` is set or file size >= 10 MB.
#[cfg(feature = "pdf")]
pub fn load_document(
    path: &std::path::Path,
) -> OperationResult<paperpilot_pdf::document::LopdfDocument> {
    if is_force_mmap() {
        paperpilot_pdf::document::LopdfDocument::from_file_mmap(path)
    } else {
        paperpilot_pdf::document::LopdfDocument::load_with_threshold(path, None)
    }
}

fn resolve_input_path(path: &std::path::Path) -> OperationResult<std::path::PathBuf> {
    if let Some(s) = path.to_str()
        && (s.starts_with("http://") || s.starts_with("https://"))
    {
        return paperpilot_core::url_fetch::resolve_url_to_temp_file(s);
    }
    Ok(path.to_path_buf())
}

pub fn execute_command(command: &Commands) -> OperationResult<()> {
    match command {
        Commands::Doctor { json } => {
            doctor::run(*json).map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))
        }
        #[cfg(feature = "pdf")]
        Commands::FillBatch(args) => fill_batch::run(args)?.outcome(),
        Commands::Completions { shell } => {
            use clap::CommandFactory;
            let mut app = crate::cli::Cli::command();
            let bin_name = app.get_name().to_string();
            clap_complete::generate(*shell, &mut app, bin_name, &mut std::io::stdout());
            Ok(())
        }
        // Group A
        Commands::Ask {
            prompt,
            input,
            yes,
            offline,
            output,
            dry_run,
        } => ask::handle_ask(
            prompt,
            input.as_deref(),
            *yes,
            *offline,
            output.as_deref(),
            *dry_run,
            false, // matches_json, to be fully precise we might need this from cli if it was passed, but the cli definition doesn't have a json flag within the subcommand, so false for now, or check global args. We'll stick to false or modify ask to not need it.
        ),
        Commands::Merge { input, output } => {
            let resolved: Result<Vec<_>, _> = input.iter().map(|p| resolve_input_path(p)).collect();
            group_a::handle_merge(&resolved?, output)
        }
        Commands::Split {
            input,
            pages,
            every,
            output,
        } => group_a::handle_split(&resolve_input_path(input)?, pages, *every, output),
        Commands::Extract {
            input,
            pages,
            output,
        } => group_a::handle_extract(&resolve_input_path(input)?, pages, output),
        Commands::Delete {
            input,
            pages,
            output,
        } => group_a::handle_delete(&resolve_input_path(input)?, pages, output),
        Commands::Reorder {
            input,
            order,
            output,
        } => group_a::handle_reorder(&resolve_input_path(input)?, order, output),
        Commands::Rotate {
            input,
            pages,
            degrees,
            output,
        } => group_a::handle_rotate(
            &resolve_input_path(input)?,
            &pages.clone().unwrap_or_else(|| "all".to_string()),
            *degrees,
            output,
        ),
        Commands::Crop {
            input,
            pages,
            rect,
            x,
            y,
            width,
            height,
            output,
        } => {
            let resolved_rect = rect.clone().unwrap_or_else(|| {
                format!(
                    "{},{},{},{}",
                    x.unwrap_or(0.0),
                    y.unwrap_or(0.0),
                    width.unwrap_or(0.0),
                    height.unwrap_or(0.0)
                )
            });
            let resolved_pages = pages.clone().unwrap_or_else(|| "all".to_string());
            group_a::handle_crop(input, &resolved_pages, &resolved_rect, output)
        }
        Commands::Burst { input, output } => {
            group_a::handle_burst(&resolve_input_path(input)?, output)
        }
        Commands::RemoveBlank {
            input,
            sensitivity,
            output,
        } => group_a::handle_remove_blank(&resolve_input_path(input)?, *sensitivity, output),

        // Flattened Subcommand Groups (split to keep clap parser & dispatch stack frames bounded)
        Commands::DocumentOps(sub) => execute_document_ops(sub),
        Commands::Info { input, output } => {
            group_b::handle_info(&resolve_input_path(input)?, output.as_deref())
        }
        Commands::Signature {
            input,
            cert,
            output,
        } => group_b::handle_signature(&resolve_input_path(input)?, cert, output),
        Commands::PdfA { input, output } => {
            group_b::handle_pdf_a(&resolve_input_path(input)?, output)
        }
        Commands::PageNumbers {
            input,
            output,
            position,
        } => group_b::handle_page_numbers(&resolve_input_path(input)?, output, position),
        Commands::Extraction(sub) => execute_extraction(sub),
        Commands::ImagesToPdf { images, output } => {
            let resolved: Result<Vec<_>, _> =
                images.iter().map(|p| resolve_input_path(p)).collect();
            group_c::handle_images_to_pdf(&resolved?, output)
        }
        Commands::Workflow { .. } | Commands::Run { .. } => workflow::execute(command, false).0,
        Commands::ExtendedPdf(sub) => execute_extended_pdf(sub),
        Commands::AiMedia(sub) => execute_ai_media(sub),
        Commands::PdfEditText {
            input,
            output,
            find,
            replace,
            page,
            occurrence,
            match_case,
        } => {
            if let Some(s) = input.to_str()
                && paperpilot_core::url_fetch::is_url(s)
            {
                let bytes = paperpilot_core::url_fetch::resolve_url_to_bytes(s)?;
                let mut tmp = tempfile::NamedTempFile::new()
                    .map_err(paperpilot_core::error::PdfError::IoError)?;
                std::io::Write::write_all(&mut tmp, &bytes)
                    .map_err(paperpilot_core::error::PdfError::IoError)?;
                pdf_edit_text::handle_pdf_edit_text_command(
                    &tmp.path().to_path_buf(),
                    output,
                    find,
                    replace,
                    *page,
                    *occurrence,
                    *match_case,
                )
            } else {
                pdf_edit_text::handle_pdf_edit_text_command(
                    input,
                    output,
                    find,
                    replace,
                    *page,
                    *occurrence,
                    *match_case,
                )
            }
        }
        Commands::OcrImage {
            input,
            output,
            language,
        } => ocr_image::handle_ocr_image_command(input, output, language.as_deref()),
        Commands::OcrSetup {
            list,
            language,
            models_dir,
            refresh,
            clear_cache,
        } => ocr_setup::handle_ocr_setup(
            *list,
            language.as_deref(),
            models_dir.as_deref(),
            *refresh,
            *clear_cache,
        ),
        Commands::ToTree {
            input,
            output,
            max_depth,
            include_content,
            format,
            include_bbox,
            include_counts,
        } => to_tree::handle_to_tree_command(
            input,
            output,
            *max_depth,
            *include_content,
            format,
            *include_bbox,
            *include_counts,
        ),
        Commands::PdfUaLint { input, output } => pdf_ua_lint::handle_pdf_ua_lint_command(input, output),
        Commands::PdfFingerprint { input, output } => pdf_fingerprint::handle_pdf_fingerprint_command(input, output),
        Commands::ListTools => {
            println!("PaperPilot Available Tools (52 Core & Conversion Engines):\n");
            println!("{:<4} {:<24} {:<12} DESCRIPTION", "#", "TOOL ID", "STATUS");
            println!("{}", "-".repeat(80));

            let tools = [
                (
                    "pdf_merge",
                    "Stable (v0.5)",
                    "Merge multiple PDF files into one",
                ),
                (
                    "pdf_split",
                    "Stable (v0.5)",
                    "Split PDF into separate files or ranges",
                ),
                (
                    "pdf_rotate",
                    "Stable (v0.5)",
                    "Rotate pages by 90, 180, or 270 degrees",
                ),
                (
                    "pdf_compress",
                    "Stable (v0.5)",
                    "Optimize and compress PDF file size",
                ),
                (
                    "pdf_extract_pages",
                    "Stable (v0.5)",
                    "Extract specific pages into a new document",
                ),
                (
                    "pdf_delete_pages",
                    "Stable (v0.5)",
                    "Delete selected pages from document",
                ),
                (
                    "pdf_reorder_pages",
                    "Stable (v0.5)",
                    "Reorder document pages by index sequence",
                ),
                (
                    "pdf_crop",
                    "Stable (v0.5)",
                    "Crop pages to specified rectangular margins",
                ),
                (
                    "pdf_flatten",
                    "Stable (v0.5)",
                    "Flatten form fields and annotations into static content",
                ),
                (
                    "pdf_metadata",
                    "Stable (v0.5)",
                    "Read and update PDF metadata fields",
                ),
                (
                    "pdf_watermark",
                    "Stable (v0.5)",
                    "Add text watermarks with custom opacity and angle",
                ),
                (
                    "pdf_info",
                    "Stable (v0.5)",
                    "Display document metadata, page count, and dimensions",
                ),
                (
                    "pdf_extract_text",
                    "Stable (v0.5)",
                    "Extract raw text from PDF documents",
                ),
                (
                    "pdf_extract_images",
                    "Stable (v0.5)",
                    "Extract embedded raster images from document",
                ),
                (
                    "pdf_encrypt",
                    "Stable (v0.5)",
                    "Password protect and encrypt PDF files",
                ),
                (
                    "pdf_decrypt",
                    "Stable (v0.5)",
                    "Remove encryption password from document",
                ),
                (
                    "pdf_burst",
                    "Stable (v0.5)",
                    "Burst document into individual single-page PDFs",
                ),
                (
                    "pdf_remove_blank",
                    "Stable (v0.5)",
                    "Detect and remove empty or blank pages",
                ),
                (
                    "pdf_page_numbers",
                    "Stable (v0.5)",
                    "Apply dynamic page numbers (e.g. Page X of Y)",
                ),
                (
                    "pdf_header_footer",
                    "Stable (v0.5)",
                    "Add formatted headers and footers across pages",
                ),
                (
                    "pdf_bates",
                    "Stable (v0.5)",
                    "Apply legal Bates stamp numbering sequences",
                ),
                (
                    "pdf_linearize",
                    "Stable (v0.5)",
                    "Linearize document for fast web viewing",
                ),
                (
                    "pdf_repair",
                    "Stable (v0.5)",
                    "Repair damaged or corrupted PDF xref tables",
                ),
                (
                    "pdf_search",
                    "Stable (v0.5)",
                    "Search text with regex matching across document",
                ),
                (
                    "pdf_compare",
                    "Stable (v0.5)",
                    "Visual diff between two PDF documents",
                ),
                (
                    "pdf_hash",
                    "Stable (v0.5)",
                    "Compute SHA256 integrity hash of document",
                ),
                (
                    "pdf_validate",
                    "Stable (v0.5)",
                    "Validate conformance with PDF ISO standards",
                ),
                (
                    "pdf_bookmarks",
                    "Stable (v0.5)",
                    "Extract and inspect document bookmark outline",
                ),
                (
                    "pdf_render",
                    "Stable (v0.5)",
                    "Rasterize PDF page to crisp PNG image at custom DPI",
                ),
                (
                    "pdf_images_to_pdf",
                    "Stable (v0.5)",
                    "Assemble JPEG/PNG image sequence into single PDF",
                ),
                (
                    "pdf_annotate",
                    "Stable (v0.5)",
                    "Add annotations, highlights, and notes",
                ),
                (
                    "pdf_sign",
                    "Stable (v0.5)",
                    "Digitally sign PDF with X.509 certificate",
                ),
                (
                    "pdf_to_pdf_a",
                    "Stable (v0.5)",
                    "Convert document to archival PDF/A standard",
                ),
                (
                    "pdf_redact",
                    "Stable (v0.5)",
                    "Permanently sanitize and redact sensitive text",
                ),
                (
                    "pdf_read_form",
                    "Stable (v0.5)",
                    "Read AcroForm interactive form field values",
                ),
                (
                    "pdf_fill_form",
                    "Stable (v0.5)",
                    "Fill AcroForm interactive form fields",
                ),
                (
                    "pdf_create_form_field",
                    "Stable (v0.5)",
                    "Add new interactive form fields to PDF",
                ),
                (
                    "pdf_classify_type",
                    "Stable (v0.5)",
                    "Classify document type (invoice, contract, receipt)",
                ),
                (
                    "pdf_rag_chunks",
                    "Stable (v0.5)",
                    "Chunk document text for AI RAG embedding pipelines",
                ),
                (
                    "pdf_chunk",
                    "Stable (v0.6)",
                    "Structure-aware semantic chunking with dynamic overlap for AI agents",
                ),
                (
                    "pdf_ocr",
                    "Preview",
                    "Client-side neural OCR via ocrs and rten engine",
                ),
                (
                    "pdf_to_markdown",
                    "Preview",
                    "High-fidelity PDF to Markdown with embedded media",
                ),
                (
                    "pdf_to_html",
                    "Preview",
                    "Convert PDF to responsive semantic HTML",
                ),
                (
                    "pdf_to_docx",
                    "Preview",
                    "Decompile PDF to editable Word OpenXML (.docx)",
                ),
                (
                    "pdf_to_xlsx",
                    "Preview",
                    "Extract tabular data to Excel spreadsheet (.xlsx)",
                ),
                (
                    "pdf_to_pptx",
                    "Preview",
                    "Convert PDF slides to PowerPoint presentation (.pptx)",
                ),
                (
                    "pdf_to_json",
                    "Preview",
                    "Export complete PDF layout AST to JSON",
                ),
                (
                    "json_to_pdf",
                    "Preview",
                    "Synthesize styled PDF directly from JSON AST",
                ),
                (
                    "office_to_markdown",
                    "Stable (v0.5)",
                    "Convert DOCX/XLSX/PPTX directly to Markdown",
                ),
                (
                    "office_extract_text",
                    "Stable (v0.5)",
                    "Extract text from Word, Excel, and PowerPoint",
                ),
                (
                    "office_modernize_legacy",
                    "Stable (v0.5)",
                    "Modernize legacy binary DOC/XLS/PPT to modern formats",
                ),
                (
                    "excel_to_json",
                    "Stable (v0.5)",
                    "Ingest Excel spreadsheet to structured JSON",
                ),
                (
                    "excel_to_csv",
                    "Stable (v0.5)",
                    "Export Excel worksheets to standard CSV files",
                ),
                (
                    "pdf_fingerprint",
                    "Preview",
                    "Embed or extract an invisible HMAC-SHA256 recipient fingerprint in a PDF",
                ),
                (
                    "pdf_ua_lint",
                    "Preview",
                    "Audit a PDF against PDF/UA-1 (ISO 14289-1) accessibility requirements",
                ),
                (
                    "to_tree",
                    "Preview",
                    "Build a deterministic hierarchical bookmark and heading tree index with page ranges and token estimates for vectorless RAG.",
                ),
                (
                    "ocr-image",
                    "Preview",
                    "Extract text directly from PNG/JPEG images using local OCR",
                ),
                (
                    "pdf_edit_text",
                    "Preview",
                    "Find and replace text typos in-place inside PDF content streams",
                ),
                (
                    "img_redact",
                    "Preview",
                    "Apply permanent, irreversible pixel-level redaction over sensitive image regions",
                ),
                (
                    "img_crop_to_content",
                    "Preview",
                    "Detect document boundaries and auto-crop background margins from scanned images",
                ),
                (
                    "img_convert",
                    "Preview",
                    "Convert images between PNG, JPEG, WebP, TIFF, and AVIF formats",
                ),
                (
                    "img_deskew",
                    "Preview",
                    "Detect text angle and straighten tilted scanned document images",
                ),
                (
                    "img_optimize_for_llm",
                    "Preview",
                    "Downscale and optimize images for LLM vision token economy and clarity",
                ),
                (
                    "images_to_gif",
                    "Preview",
                    "Stitch a sequence of images into a single animated looping GIF",
                ),
                (
                    "showcase_gif",
                    "Preview",
                    "Generate animated showcase demo GIF comparing before and after transformations",
                ),
                (
                    "pdf_to_gif",
                    "Preview",
                    "Convert multi-page PDF documents into animated looping GIF previews",
                ),
                (
                    "pdf_extract_patterns",
                    "Preview",
                    "Scan document for custom keywords and regex patterns with match contexts [Input: .pdf | Output: .json]",
                ),
                (
                    "pdf_to_epub",
                    "Preview",
                    "Convert fixed-layout PDF documents into reflowable EPUB 3.0 eBooks",
                ),
                (
                    "pdf_dedup_streams",
                    "Preview",
                    "Lossless hash-based indirect object stream deduplication & CMYK-safe image compression",
                ),
                (
                    "pdf_posterize",
                    "Preview",
                    "Tile oversized PDF pages across a grid of standard printable sheets with overlap margins and cut guides",
                ),
                (
                    "pdf_split_by_outline",
                    "Preview",
                    "Split multi-chapter PDF documents based on their /Outlines bookmark hierarchy",
                ),
                (
                    "pdf_merge_alternate",
                    "Preview",
                    "Interleave pages from two PDF documents.",
                ),
                (
                    "pdf_comic_archive",
                    "Preview",
                    "Convert between PDF documents and comic book archive formats (CBZ/CBR).",
                ),
                (
                    "pdf_split_scanned_book",
                    "Preview",
                    "Detect center binding gutter spine and split two-up page scans into single pages.",
                ),
                (
                    "pdf_change_permissions",
                    "Preview",
                    "Configure user and owner permissions for printing, copying, and modification.",
                ),
                (
                    "pdf_timestamp",
                    "Preview",
                    "Apply RFC 3161 cryptographically verified TSA timestamp tokens.",
                ),
                (
                    "pdf_attachments",
                    "Preview",
                    "Inspect, extract, or embed file attachments into PDF portfolios.",
                ),
                (
                    "pdf_stitch_canvas",
                    "Preview",
                    "Combine multiple pages vertically or horizontally into a continuous single-page canvas.",
                ),
                (
                    "pdf_auto_rotate",
                    "Preview",
                    "Heuristically detect text baseline and rotation angle to automatically upright pages.",
                ),
                (
                    "pdf_overlay_underlay",
                    "Preview",
                    "Apply letterheads, watermarked stationary, and templates as background or foreground.",
                ),
                (
                    "pdf_stamp",
                    "Preview",
                    "Place coordinate-exact images, logos, and badges onto PDF pages.",
                ),
                (
                    "pdf_remove_signatures",
                    "Preview",
                    "Strip digital signature fields, cryptographic locks, and widget annotations.",
                ),
                (
                    "pdf_scale_pages",
                    "Preview",
                    "Scale page dimensions between standard formats or percentages.",
                ),
                (
                    "pdf_nup",
                    "Preview",
                    "Combine multiple pages per sheet in a 2, 4, 9, or 16-up grid layout.",
                ),
                (
                    "pdf_booklet",
                    "Preview",
                    "Reorder and impose pages for 2-sided folding booklet printing.",
                ),
                (
                    "pdf_validate_signatures",
                    "Preview",
                    "Cryptographically verify digital signatures, certificate chains, and document integrity.",
                ),
            ];

            for (idx, (id, status, desc)) in tools.iter().enumerate() {
                println!("{:<4} {:<24} {:<12} {}", idx + 1, id, status, desc);
            }
            println!("\nTotal: {} tools registered.", tools.len());
            Ok(())
        }
        #[cfg(feature = "office")]
        #[cfg(feature = "office")]
        Commands::Office { command } => office::handle_office_command(command),

        #[cfg(feature = "daemon")]
        #[cfg(feature = "daemon")]
        Commands::Serve {
            port,
            bind,
            max_body_mb,
        } => {
            if let Some(mb) = max_body_mb {
                unsafe {
                    std::env::set_var("PAPERPILOT_MAX_BODY_LIMIT_MB", mb);
                }
            }
            let rt = tokio::runtime::Runtime::new()
                .map_err(paperpilot_core::error::PdfError::IoError)?;
            rt.block_on(async {
                paperpilot_gateway::server::start(*port, bind, std::future::pending()).await
            })
            .map_err(paperpilot_core::error::PdfError::IoError)?;
            Ok(())
        }

        Commands::Ui => Ok(()),
    }
}

fn execute_document_ops(command: &DocumentOpsCommands) -> OperationResult<()> {
    match command {
        DocumentOpsCommands::Compress {
            input,
            quality,
            output,
        } => group_b::handle_compress(&resolve_input_path(input)?, quality, output),
        DocumentOpsCommands::Repair { input, output } => {
            group_b::handle_repair(&resolve_input_path(input)?, output)
        }
        DocumentOpsCommands::Linearize { input, output } => {
            group_b::handle_linearize(&resolve_input_path(input)?, output)
        }
        DocumentOpsCommands::Encrypt {
            input,
            user_password,
            owner_password,
            output,
        } => group_b::handle_encrypt(
            &resolve_input_path(input)?,
            user_password,
            owner_password,
            output,
        ),
        DocumentOpsCommands::Decrypt {
            input,
            password,
            output,
        } => group_b::handle_decrypt(&resolve_input_path(input)?, password, output),
        DocumentOpsCommands::Watermark {
            input,
            text,
            angle,
            opacity,
            color,
            font_size,
            output,
        } => group_b::handle_watermark(
            &resolve_input_path(input)?,
            text,
            *angle,
            *opacity,
            color.clone(),
            *font_size,
            output,
        ),
        DocumentOpsCommands::Redact(args) => {
            let crate::cli::RedactArgs {
                input,
                pages,
                rect,
                data,
                query,
                regex,
                overlay_text,
                occurrence,
                detail,
                output,
            } = args.as_ref();
            group_b::handle_redact(
                &resolve_input_path(input)?,
                pages,
                rect,
                data.as_deref(),
                query.as_deref(),
                regex.as_deref(),
                overlay_text.as_deref(),
                Some(occurrence),
                *detail,
                output,
            )
        }
        DocumentOpsCommands::PiiScan(args) => {
            let crate::cli::PiiScanArgs {
                input,
                output,
                scan_ssn,
                scan_credit_cards,
                scan_emails,
                scan_phones,
                scan_iban,
            } = args.as_ref();
            pii::handle_pii_scan(
                &resolve_input_path(input)?,
                output,
                *scan_ssn,
                *scan_credit_cards,
                *scan_emails,
                *scan_phones,
                *scan_iban,
            )
        }
        DocumentOpsCommands::Sanitize {
            input,
            output,
            remove_metadata,
            remove_attachments,
            remove_scripts,
        } => sanitize::handle_sanitize_command(
            &resolve_input_path(input)?,
            output,
            *remove_metadata,
            *remove_attachments,
            *remove_scripts,
        ),
        DocumentOpsCommands::Metadata {
            input,
            title,
            author,
            subject,
            keywords,
            output,
        } => group_b::handle_metadata(
            &resolve_input_path(input)?,
            title,
            author,
            subject,
            keywords,
            output,
        ),
        DocumentOpsCommands::Flatten { input, output } => {
            group_b::handle_flatten(&resolve_input_path(input)?, output)
        }
        DocumentOpsCommands::InvertColors {
            input,
            output,
            mode,
            pages,
        } => crate::commands::pdf_invert_colors::handle_invert_colors(input, output, mode, pages),
        DocumentOpsCommands::HeaderFooter {
            input,
            text,
            position,
            output,
        } => group_b::handle_header_footer(&resolve_input_path(input)?, text, position, output),
        DocumentOpsCommands::Bates {
            input,
            prefix,
            start,
            position,
            output,
        } => group_b::handle_bates(
            &resolve_input_path(input)?,
            prefix,
            *start,
            position,
            output,
        ),
    }
}

fn execute_extraction(command: &ExtractionCommands) -> OperationResult<()> {
    match command {
        ExtractionCommands::ExtractText {
            input,
            output,
            format,
        } => group_c::handle_extract_text(&resolve_input_path(input)?, output, format),
        ExtractionCommands::ExtractImages { input, output } => {
            group_c::handle_extract_images(&resolve_input_path(input)?, output)
        }
        ExtractionCommands::ExtractTables {
            input,
            output,
            format,
            pages,
            include_bbox,
            ..
        } => table::execute(
            resolve_input_path(input)?,
            output.clone(),
            format.clone(),
            pages.clone(),
            *include_bbox,
        ),
        ExtractionCommands::Search {
            input,
            query,
            dir,
            output,
        } => {
            let target = match (input, dir) {
                (Some(p), _) => resolve_input_path(p)?,
                (None, Some(d)) => resolve_input_path(d)?,
                (None, None) => std::path::PathBuf::from("."),
            };
            group_c::handle_search(&target, query, output.as_deref())
        }
        ExtractionCommands::Render {
            input,
            page,
            dpi,
            format,
            output,
        } => group_c::handle_render_with_options(
            &resolve_input_path(input)?,
            output,
            *page,
            *dpi,
            format.as_deref(),
        ),
        ExtractionCommands::Compare {
            input,
            input_b,
            output,
            mode,
        } => group_c::handle_compare(
            &resolve_input_path(input)?,
            &resolve_input_path(input_b)?,
            output.as_deref(),
            mode.as_deref(),
        ),
        ExtractionCommands::Ocr {
            input,
            output,
            format,
            clipboard,
            tier,
            language,
        } => group_c::handle_ocr(
            &resolve_input_path(input)?,
            output.as_deref(),
            format,
            *clipboard,
            tier.as_deref(),
            language.as_deref(),
        ),
        ExtractionCommands::Bookmarks { input } => {
            group_c::handle_bookmarks(&resolve_input_path(input)?)
        }
        ExtractionCommands::Annotate {
            input,
            data,
            output,
        } => annotate::handle_annotate(&resolve_input_path(input)?, data, output),
        ExtractionCommands::Validate { input, output } => {
            validate::handle_validate(&resolve_input_path(input)?, output.clone())
        }
        ExtractionCommands::Hash { input, output } => {
            validate::handle_hash(&resolve_input_path(input)?, output.clone())
        }
        ExtractionCommands::Verify {
            input,
            expected_hash,
        } => validate::handle_verify(&resolve_input_path(input)?, expected_hash),
        ExtractionCommands::Form { command: form_cmd } => match form_cmd {
            crate::cli::FormCommands::Read { input, output } => {
                group_e::handle_form_read(&resolve_input_path(input)?, output.as_deref())
            }
            crate::cli::FormCommands::Fill {
                input,
                data,
                output,
            } => group_e::handle_form_fill(&resolve_input_path(input)?, data, output),
            crate::cli::FormCommands::AddField {
                input,
                name,
                label,
                r#type,
                page,
                rect,
                output,
            } => group_e::handle_form_add_field(
                &resolve_input_path(input)?,
                name,
                r#type,
                *page,
                rect,
                label.clone(),
                output,
            ),
        },
        ExtractionCommands::Convert {
            format,
            input,
            output,
            css,
            css_preset,
            inline_css,
            split_pages,
            pages,
        } => {
            if (*split_pages || pages.is_some())
                && matches!(format.to_lowercase().as_str(), "md" | "markdown")
            {
                let resolved = resolve_input_path(input)?;
                let bytes = std::fs::read(&resolved)
                    .map_err(paperpilot_core::error::PdfError::IoError)?;
                let hint = resolved.extension().and_then(|e| e.to_str());
                let detected = paperpilot_pdf::operations::multiformat::detect_format(&bytes, hint)
                    .or_else(|e| {
                        if bytes.windows(5).any(|w| w == b"%PDF-") {
                            Ok(paperpilot_pdf::operations::multiformat::DocumentFormat::Pdf)
                        } else {
                            Err(e)
                        }
                    })
                    .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;

                let (md, per_page) = if matches!(
                    detected,
                    paperpilot_pdf::operations::multiformat::DocumentFormat::Pdf
                ) {
                    let mut doc = paperpilot_pdf::document::LopdfDocument::load(&resolved)?;
                    let mut op =
                        paperpilot_pdf::operations::conversion::PdfToMarkdownOperation::new();
                    if let Some(p) = pages.as_deref() {
                        op = op.with_pages(p);
                    }
                    use paperpilot_core::traits::PdfOperation;
                    op.execute(&mut doc)?;
                    let md = op
                        .extracted_markdown
                        .lock()
                        .unwrap()
                        .clone()
                        .unwrap_or_default();
                    let pages_vec = op.extracted_pages.lock().unwrap().clone();
                    (md, pages_vec)
                } else if *split_pages {
                    let pages_vec =
                        paperpilot_pdf::operations::multiformat::to_markdown_pages_with_pages(
                            &bytes,
                            hint,
                            pages.as_deref(),
                        )
                        .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
                    (String::new(), Some(pages_vec))
                } else {
                    let md = paperpilot_pdf::operations::multiformat::to_markdown_bytes_with_pages(
                        &bytes,
                        hint,
                        pages.as_deref(),
                    )
                    .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
                    (md, None)
                };

                if *split_pages {
                    if let Some(pages_vec) = per_page {
                        group_d::write_split_pages_list(
                            output.as_deref(),
                            &resolved,
                            &pages_vec,
                        )?;
                    } else {
                        group_d::write_split_pages_markdown(output.as_deref(), &resolved, &md)?;
                    }
                } else {
                    let out_path = output
                        .as_deref()
                        .unwrap_or_else(|| std::path::Path::new("output.md"));
                    std::fs::write(out_path, md)
                        .map_err(paperpilot_core::error::PdfError::IoError)?;
                }
                Ok(())
            } else {
                group_d::handle_convert(
                    format,
                    &resolve_input_path(input)?,
                    output.as_deref(),
                    css.as_deref(),
                    css_preset.as_deref(),
                    inline_css.as_deref(),
                )
            }
        }
        ExtractionCommands::Classify { input, output } => {
            group_d::handle_classify(&resolve_input_path(input)?, output.as_deref())
        }
    }
}

fn execute_extended_pdf(command: &ExtendedPdfCommands) -> OperationResult<()> {
    match command {
        ExtendedPdfCommands::PdfValidateSignatures {
            input,
            output,
            baseline,
        } => {
            pdf_validate_signatures::handle_pdf_validate_signatures_command(input, output, baseline)
        }
        ExtendedPdfCommands::PdfBooklet { input, output } => {
            pdf_booklet::handle_pdf_booklet_command(input, output)
        }
        ExtendedPdfCommands::PdfNup(args) => {
            let crate::cli::PdfNupArgs {
                input,
                output,
                nup,
                ordering,
                margin,
                spacing,
                draw_borders,
            } = args.as_ref();
            pdf_nup::handle_pdf_nup_command(
                input,
                output,
                *nup,
                ordering.clone(),
                *margin,
                *spacing,
                *draw_borders,
            )
        }
        ExtendedPdfCommands::PdfScalePages {
            input,
            output,
            target_size,
            scale_factor,
        } => pdf_scale_pages::handle_pdf_scale_pages_command(
            input,
            output,
            target_size.clone(),
            *scale_factor,
        ),
        ExtendedPdfCommands::PdfRemoveSignatures { input, output } => {
            pdf_remove_signatures::handle_pdf_remove_signatures_command(input, output)
        }
        ExtendedPdfCommands::PdfStamp(args) => {
            let crate::cli::PdfStampArgs {
                input,
                output,
                image,
                x,
                y,
                width,
                height,
                opacity,
                pages,
            } = args.as_ref();
            pdf_stamp::handle_pdf_stamp_command(
                input,
                output,
                image.as_ref(),
                *x,
                *y,
                *width,
                *height,
                *opacity,
                pages.as_deref(),
            )
        }
        ExtendedPdfCommands::PdfOverlayUnderlay(args) => {
            let crate::cli::PdfOverlayUnderlayArgs {
                input,
                output,
                stationery,
                template,
                mode,
                pages,
                opacity,
            } = args.as_ref();
            pdf_overlay_underlay::handle_pdf_overlay_underlay_command(
                input,
                output,
                stationery.as_ref().or(template.as_ref()),
                mode.as_deref(),
                pages.as_deref(),
                *opacity,
            )
        }
        ExtendedPdfCommands::PdfAutoRotate { input, output } => {
            pdf_auto_rotate::handle_pdf_auto_rotate_command(input, output)
        }
        ExtendedPdfCommands::PdfStitchCanvas {
            input,
            output,
            direction,
            margin,
            spacing,
        } => pdf_stitch_canvas::handle_pdf_stitch_canvas_command(
            input, output, direction, margin, spacing,
        ),
        ExtendedPdfCommands::PdfAttachments {
            input,
            output,
            action,
            file_name,
            file,
        } => {
            pdf_attachments::handle_pdf_attachments_command(input, output, action, file_name, file)
        }
        ExtendedPdfCommands::PdfTimestamp {
            input,
            output,
            server_url: _,
        } => pdf_timestamp::handle_pdf_timestamp_command(input, output),
        ExtendedPdfCommands::PdfChangePermissions {
            input,
            output,
            allow_print: _,
            allow_copy: _,
            allow_modify: _,
        } => pdf_change_permissions::handle_pdf_change_permissions_command(input, output),
        ExtendedPdfCommands::PdfSplitScannedBook(args) => {
            let crate::cli::PdfSplitScannedBookArgs {
                input,
                output,
                reading_direction,
                gutter_overlap,
                split_horizontal,
            } = args.as_ref();
            pdf_split_scanned_book::handle_pdf_split_scanned_book_command(
                input,
                output,
                reading_direction,
                *gutter_overlap,
                *split_horizontal,
            )
        }
        ExtendedPdfCommands::PdfComicArchive { input, output } => {
            pdf_comic_archive::handle_pdf_comic_archive_command(input, output)
        }
        ExtendedPdfCommands::PdfSplitByOutline { input, output } => {
            pdf_split_by_outline::handle_pdf_split_by_outline_command(input, output)
        }
        ExtendedPdfCommands::PdfMergeAlternate(args) => {
            let crate::cli::PdfMergeAlternateArgs {
                input_a,
                input_b,
                output,
                reverse_a,
                reverse_b,
                step,
                step_b,
            } = args.as_ref();
            pdf_merge_alternate::handle_pdf_merge_alternate_command(
                input_a, input_b, output, *reverse_a, *reverse_b, *step, *step_b,
            )
        }
        ExtendedPdfCommands::PdfPosterize(args) => {
            let crate::cli::PdfPosterizeArgs {
                input,
                output,
                target_sheet,
                grid,
                overlap,
                scale,
                guides,
            } = args.as_ref();
            pdf_posterize::handle_pdf_posterize_command(
                input,
                output,
                target_sheet,
                grid,
                overlap,
                scale,
                guides,
            )
        }
        ExtendedPdfCommands::PdfFillForm {
            input,
            data,
            output,
        } => group_e::handle_form_fill(&resolve_input_path(input)?, data, output),
        ExtendedPdfCommands::PdfCreateFormField(args) => {
            let crate::cli::PdfCreateFormFieldArgs {
                input,
                name,
                label,
                r#type,
                page,
                rect,
                output,
            } = args.as_ref();
            group_e::handle_form_add_field(
                &resolve_input_path(input)?,
                name,
                r#type,
                *page,
                rect,
                label.clone(),
                output,
            )
        }
        ExtendedPdfCommands::PdfDedupStreams { input, output } => {
            pdf_dedup_streams::handle_pdf_dedup_streams_command(input, output)
        }
        ExtendedPdfCommands::PdfToEpub { input, output } => {
            pdf_to_epub::handle_pdf_to_epub_command(input, output)
        }
        ExtendedPdfCommands::PdfToHtml {
            input: _,
            output: _,
        } => {
            println!("Executing pdf-to-html...");
            Ok(())
        }
        ExtendedPdfCommands::PdfToMarkdown {
            input,
            output,
            split_pages,
            pages,
            include_bbox,
            extract_math,
            extract_figures,
        } => {
            let bytes = std::fs::read(input).map_err(paperpilot_core::error::PdfError::IoError)?;
            let hint = input.extension().and_then(|e| e.to_str());
            if *include_bbox || *extract_math || *extract_figures {
                if *include_bbox && *split_pages {
                    return Err(paperpilot_core::error::PdfError::InvalidFormat(
                        "--include-bbox cannot be combined with --split-pages".to_string(),
                    ));
                }
                if *include_bbox && pages.is_some() {
                    return Err(paperpilot_core::error::PdfError::InvalidFormat(
                        "--include-bbox cannot be combined with --pages".to_string(),
                    ));
                }
                let (total_pages, parsed_pages) = if pages.is_some() || *split_pages {
                    let doc = paperpilot_pdf::document::LopdfDocument::from_bytes(&bytes)?;
                    let total = paperpilot_core::traits::PdfDocument::page_count(&doc)? as usize;
                    let parsed = if let Some(spec) = pages.as_deref() {
                        Some(
                            paperpilot_pdf::operations::conversion::parse_page_range_1based(spec, total)?
                                .into_iter()
                                .map(|p| p as u32)
                                .collect::<Vec<u32>>(),
                        )
                    } else {
                        None
                    };
                    (total, parsed)
                } else {
                    (0, None)
                };
                if *split_pages {
                    let target_pages = parsed_pages
                        .unwrap_or_else(|| (1..=total_pages as u32).collect());
                    let mut pages_vec = Vec::with_capacity(target_pages.len());
                    for page in target_pages {
                        let md = paperpilot_pdf::operations::multiformat::to_markdown_with_page_options(
                            &bytes,
                            hint,
                            Some(&[page]),
                            false,
                            *extract_math,
                            *extract_figures,
                        )
                        .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
                        pages_vec.push(md);
                    }
                    group_d::write_split_pages_list(Some(output), input, &pages_vec)?;
                } else {
                    let out = paperpilot_pdf::operations::multiformat::to_markdown_with_page_options(
                        &bytes,
                        hint,
                        parsed_pages.as_deref(),
                        *include_bbox,
                        *extract_math,
                        *extract_figures,
                    )
                    .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
                    std::fs::write(output, out).map_err(paperpilot_core::error::PdfError::IoError)?;
                }
            } else if *split_pages {
                let pages_vec =
                    paperpilot_pdf::operations::multiformat::to_markdown_pages_with_pages(
                        &bytes,
                        hint,
                        pages.as_deref(),
                    )
                    .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
                group_d::write_split_pages_list(Some(output), input, &pages_vec)?;
            } else {
                let md = paperpilot_pdf::operations::multiformat::to_markdown_bytes_with_pages(
                    &bytes,
                    hint,
                    pages.as_deref(),
                )
                .map_err(|e| paperpilot_core::error::PdfError::Other(e.to_string()))?;
                std::fs::write(output, md).map_err(paperpilot_core::error::PdfError::IoError)?;
            }
            Ok(())
        }
        ExtendedPdfCommands::PdfToJson {
            input: _,
            output: _,
        } => {
            println!("Executing pdf-to-json...");
            Ok(())
        }
        ExtendedPdfCommands::JsonToPdf { input, output } => group_d::handle_convert(
            "json_to_pdf",
            &resolve_input_path(input)?,
            Some(output),
            None,
            None,
            None,
        ),
    }
}

fn execute_ai_media(command: &AiMediaCommands) -> OperationResult<()> {
    match command {
        AiMediaCommands::MdToPdf(args) => {
            let crate::cli::StyledConversionArgs {
                input,
                output,
                preset,
                css,
                custom_css,
                orientation,
            } = args.as_ref();
            group_d::handle_convert_with_orientation(
                "md_to_pdf",
                &resolve_input_path(input)?,
                Some(output),
                css.as_deref(),
                preset.as_deref(),
                custom_css.as_deref(),
                orientation.as_deref(),
            )
        }
        AiMediaCommands::HtmlToPdf(args) => {
            let crate::cli::StyledConversionArgs {
                input,
                output,
                preset,
                css,
                custom_css,
                orientation,
            } = args.as_ref();
            group_d::handle_convert_with_orientation(
                "html_to_pdf",
                &resolve_input_path(input)?,
                Some(output),
                css.as_deref(),
                preset.as_deref(),
                custom_css.as_deref(),
                orientation.as_deref(),
            )
        }
        AiMediaCommands::ConvertExcel(args) => {
            let crate::cli::StyledConversionArgs {
                input,
                output,
                preset,
                css,
                custom_css,
                orientation,
            } = args.as_ref();
            group_d::handle_convert_with_orientation(
                "excel_to_pdf",
                &resolve_input_path(input)?,
                Some(output),
                css.as_deref(),
                preset.as_deref(),
                custom_css.as_deref(),
                orientation.as_deref(),
            )
        }
        AiMediaCommands::RagChunks { input, output } => {
            let resolved = resolve_input_path(input)?;
            let mut doc = load_document(&resolved)?;
            let op = paperpilot_pdf::operations::rag_chunks::PdfRagChunksOperation::new();
            use paperpilot_core::traits::PdfOperation;
            op.execute(&mut doc)?;
            let chunks = op.chunks.lock().unwrap().clone();
            let json_str = serde_json::to_string_pretty(&chunks).unwrap_or_default();
            if let Some(out) = output {
                let _ = std::fs::write(out, &json_str);
            }
            println!("{}", json_str);
            Ok(())
        }
        AiMediaCommands::PdfChunk(args) => {
            let crate::cli::PdfChunkArgs {
                input,
                target_tokens,
                overlap,
                strip_boilerplate,
                no_strip_boilerplate,
                break_on_headings,
                no_break_on_headings,
                output,
            } = args.as_ref();
            let resolved = resolve_input_path(input)?;
            let final_strip = if *no_strip_boilerplate {
                false
            } else {
                *strip_boilerplate
            };
            let final_break = if *no_break_on_headings {
                false
            } else {
                *break_on_headings
            };
            pdf_chunk::handle_pdf_chunk_command(
                &resolved,
                *target_tokens,
                *overlap,
                final_strip,
                final_break,
                output.as_ref(),
            )?;
            Ok(())
        }
        AiMediaCommands::WorkspaceSearch(args) => {
            let crate::cli::WorkspaceSearchArgs {
                input,
                dir,
                query,
                formats,
                output,
            } = args.as_ref();
            use paperpilot_core::traits::PdfOperation;

            let target = match (input, dir) {
                (Some(p), _) => resolve_input_path(p)?,
                (None, Some(d)) => resolve_input_path(d)?,
                (None, None) => std::path::PathBuf::from("."),
            };
            let q = query.as_deref().unwrap_or("test");

            let formats_str = formats.as_deref().unwrap_or("all");
            let supported_all = ["pdf", "txt", "md", "docx", "xlsx", "csv", "json"];
            let active_formats: Vec<String> = if formats_str.eq_ignore_ascii_case("all") {
                supported_all.iter().map(|&s| s.to_string()).collect()
            } else {
                formats_str
                    .split(',')
                    .map(|s| s.trim().to_ascii_lowercase())
                    .filter(|s| !s.is_empty())
                    .collect()
            };

            let mut files_to_scan: Vec<std::path::PathBuf> = Vec::new();
            if target.is_dir() {
                fn collect_files(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
                    if let Ok(entries) = std::fs::read_dir(dir) {
                        for entry in entries.flatten() {
                            let p = entry.path();
                            if p.is_dir() {
                                collect_files(&p, files);
                            } else if p.is_file() {
                                files.push(p);
                            }
                        }
                    }
                }
                collect_files(&target, &mut files_to_scan);
            } else if target.is_file() {
                files_to_scan.push(target.clone());
            }

            let mut structured_matches: Vec<serde_json::Value> = Vec::new();
            let mut page_numbers_legacy: Vec<u32> = Vec::new();

            for file_path in &files_to_scan {
                let ext = file_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();

                if !active_formats.is_empty() && !active_formats.contains(&ext) {
                    continue;
                }

                let file_name = file_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string();

                match ext.as_str() {
                    "pdf" => {
                        if let Ok(mut doc) = load_document(file_path) {
                            let op = paperpilot_pdf::operations::search::SearchOperation::new(
                                q.to_string(),
                            );
                            if op.execute(&mut doc).is_ok() {
                                let p = op.match_pages.lock().unwrap().clone();
                                page_numbers_legacy.extend(&p);
                                for page_num in p {
                                    let snippet = match doc.inner.extract_text(&[page_num]) {
                                        Ok(t) => {
                                            if let Some(idx) =
                                                t.to_ascii_lowercase().find(&q.to_ascii_lowercase())
                                            {
                                                let start = idx.saturating_sub(40);
                                                let end = (idx + q.len() + 40).min(t.len());
                                                t[start..end].replace('\n', " ").trim().to_string()
                                            } else {
                                                format!("Match on page {}", page_num)
                                            }
                                        }
                                        Err(_) => format!("Match on page {}", page_num),
                                    };
                                    structured_matches.push(serde_json::json!({
                                        "file": file_name,
                                        "type": "pdf",
                                        "location": format!("page {}", page_num),
                                        "snippet": snippet,
                                    }));
                                }
                            }
                        }
                    }
                    "txt" | "md" | "json" | "csv" => {
                        if let Ok(content) = std::fs::read_to_string(file_path) {
                            for (line_idx, line) in content.lines().enumerate() {
                                if line.to_ascii_lowercase().contains(&q.to_ascii_lowercase()) {
                                    let snippet = line.trim().to_string();
                                    structured_matches.push(serde_json::json!({
                                        "file": file_name,
                                        "type": ext,
                                        "location": format!("line {}", line_idx + 1),
                                        "snippet": snippet,
                                    }));
                                }
                            }
                        }
                    }
                    "docx" => {
                        if let Ok(buf) = std::fs::read(file_path) {
                            if let Ok(docx) = docx_rs::read_docx(&buf) {
                                use docx_rs::{DocumentChild, ParagraphChild, RunChild};
                                let mut line_idx = 1;
                                for child in &docx.document.children {
                                    if let DocumentChild::Paragraph(p) = child {
                                        let mut line = String::new();
                                        for pc in &p.children {
                                            if let ParagraphChild::Run(r) = pc {
                                                for rc in &r.children {
                                                    if let RunChild::Text(t) = rc {
                                                        line.push_str(&t.text);
                                                    }
                                                }
                                            }
                                        }
                                        if line
                                            .to_ascii_lowercase()
                                            .contains(&q.to_ascii_lowercase())
                                        {
                                            structured_matches.push(serde_json::json!({
                                                "file": file_name,
                                                "type": "docx",
                                                "location": format!("line {}", line_idx),
                                                "snippet": line.trim(),
                                            }));
                                        }
                                        line_idx += 1;
                                    }
                                }
                            }
                        }
                    }
                    "xlsx" => {
                        use calamine::{Reader, open_workbook_auto};
                        if let Ok(mut workbook) = open_workbook_auto(file_path) {
                            for sheet_name in workbook.sheet_names().to_vec() {
                                if let Ok(range) = workbook.worksheet_range(&sheet_name) {
                                    for (r_idx, row) in range.rows().enumerate() {
                                        let row_str = row
                                            .iter()
                                            .map(|c| c.to_string())
                                            .collect::<Vec<_>>()
                                            .join(" | ");
                                        if row_str
                                            .to_ascii_lowercase()
                                            .contains(&q.to_ascii_lowercase())
                                        {
                                            structured_matches.push(serde_json::json!({
                                                "file": file_name,
                                                "type": "xlsx",
                                                "location": format!("{} row {}", sheet_name, r_idx + 1),
                                                "snippet": row_str.trim(),
                                            }));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }

            let total_matches = structured_matches.len();
            if total_matches == 0 {
                println!("No workspace matches found for '{}'.", q);
            } else {
                println!(
                    "Found {} workspace matches for '{}' across formats: {:?}",
                    total_matches, q, active_formats
                );
            }

            let res_json = serde_json::json!({
                "query": q,
                "total_matches": total_matches,
                "formats_searched": active_formats,
                "matches": structured_matches,
                "pages": page_numbers_legacy,
            });

            if let Some(out) = output {
                if let Some(parent) = out.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(
                    out,
                    serde_json::to_string_pretty(&res_json).unwrap_or_default(),
                );
            }
            Ok(())
        }
        AiMediaCommands::SemanticSearch(args) => {
            let crate::cli::SemanticSearchArgs {
                input,
                dir,
                query,
                limit,
                output,
            } = args.as_ref();
            use paperpilot_pdf::operations::pdf_chunk::{ChunkOptions, PdfChunkOperation};

            let q = query.as_deref().unwrap_or("test");
            let lim = limit.unwrap_or(5);

            let target = match (input, dir) {
                (Some(p), _) => resolve_input_path(p)?,
                (None, Some(d)) => resolve_input_path(d)?,
                (None, None) => std::path::PathBuf::from("."),
            };

            let mut pdf_files: Vec<std::path::PathBuf> = Vec::new();
            if target.is_dir() {
                fn collect_pdfs(dir: &std::path::Path, pdfs: &mut Vec<std::path::PathBuf>) {
                    if let Ok(entries) = std::fs::read_dir(dir) {
                        for entry in entries.flatten() {
                            let p = entry.path();
                            if p.is_dir() {
                                collect_pdfs(&p, pdfs);
                            } else if p.is_file()
                                && p.extension()
                                    .and_then(|e| e.to_str())
                                    .map(|s| s.eq_ignore_ascii_case("pdf"))
                                    .unwrap_or(false)
                            {
                                pdfs.push(p);
                            }
                        }
                    }
                }
                collect_pdfs(&target, &mut pdf_files);
            } else if target.is_file() {
                pdf_files.push(target.clone());
            }

            fn tokenize(s: &str) -> Vec<String> {
                s.to_ascii_lowercase()
                    .split(|c: char| !c.is_alphanumeric())
                    .filter(|w| !w.is_empty() && w.len() > 1)
                    .map(|w| w.to_string())
                    .collect()
            }

            let q_tokens = tokenize(q);

            struct ScoredChunk {
                chunk_id: String,
                page: u32,
                score: f64,
                heading: String,
                content: String,
            }

            let mut all_scored_chunks: Vec<ScoredChunk> = Vec::new();

            for pdf_path in &pdf_files {
                let file_name = pdf_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("doc.pdf");
                if let Ok(source) = open_document_source(pdf_path) {
                    let chunk_opts = ChunkOptions {
                        target_tokens: 300,
                        overlap_tokens: 40,
                        strip_boilerplate: true,
                        break_on_headings: true,
                        include_bbox: false,
                    };
                    if let Ok(chunk_res) = PdfChunkOperation::chunk_source(&source, chunk_opts) {
                        for chunk in chunk_res.chunks {
                            let heading_str = chunk.headings_context.join(" > ");
                            let chunk_tokens = tokenize(&chunk.text);
                            let heading_tokens = tokenize(&heading_str);

                            let mut token_counts: std::collections::HashMap<String, usize> =
                                std::collections::HashMap::new();
                            for t in &chunk_tokens {
                                *token_counts.entry(t.clone()).or_insert(0) += 1;
                            }
                            for t in &heading_tokens {
                                *token_counts.entry(t.clone()).or_insert(0) += 2;
                            }

                            let mut match_score = 0.0;
                            if !q_tokens.is_empty() {
                                let mut matched_q_tokens = 0;
                                for qt in &q_tokens {
                                    if let Some(count) = token_counts.get(qt) {
                                        matched_q_tokens += 1;
                                        match_score += 1.0 + (*count as f64 * 0.2);
                                    }
                                }
                                let overlap_ratio = matched_q_tokens as f64 / q_tokens.len() as f64;
                                let exact_phrase_boost = if chunk
                                    .text
                                    .to_ascii_lowercase()
                                    .contains(&q.to_ascii_lowercase())
                                {
                                    1.5
                                } else {
                                    0.0
                                };
                                match_score =
                                    (match_score * 0.5 + overlap_ratio * 0.5 + exact_phrase_boost)
                                        .min(1.0);
                            }

                            let final_score = (match_score * 100.0).round() / 100.0;
                            let chunk_id = format!("{}_chunk_{}", file_name, chunk.chunk_index);

                            if final_score > 0.0 {
                                all_scored_chunks.push(ScoredChunk {
                                    chunk_id,
                                    page: chunk.page_start,
                                    score: final_score,
                                    heading: if heading_str.is_empty() {
                                        "Document Section".to_string()
                                    } else {
                                        heading_str
                                    },
                                    content: chunk.text,
                                });
                            }
                        }
                    }
                }
            }

            all_scored_chunks.sort_by(|a, b| {
                b.score
                    .partial_cmp(&a.score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            all_scored_chunks.truncate(lim);

            let total_results = all_scored_chunks.len();
            let results_json: Vec<serde_json::Value> = all_scored_chunks
                .into_iter()
                .map(|sc| {
                    serde_json::json!({
                        "chunk_id": sc.chunk_id,
                        "page": sc.page,
                        "score": sc.score,
                        "heading": sc.heading,
                        "content": sc.content,
                    })
                })
                .collect();

            println!(
                "Found {} ranked semantic matches for '{}' (limit: {})",
                total_results, q, lim
            );

            let res_json = serde_json::json!({
                "query": q,
                "total_results": total_results,
                "results": results_json,
                "matches": []
            });

            if let Some(out) = output {
                if let Some(parent) = out.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(
                    out,
                    serde_json::to_string_pretty(&res_json).unwrap_or_default(),
                );
            }
            Ok(())
        }
        AiMediaCommands::PdfExtractPatterns(args) => {
            let crate::cli::PdfExtractPatternsArgs {
                input,
                output,
                keywords,
                patterns,
                case_sensitive,
                context_len,
            } = args.as_ref();
            pdf_extract_patterns::handle_pdf_extract_patterns_command(
                input,
                output,
                keywords,
                patterns,
                *case_sensitive,
                *context_len,
            )
        }
        AiMediaCommands::PdfToGif(args) => {
            let crate::cli::PdfToGifArgs {
                input,
                output,
                fps,
                delay,
                max_pages,
                width,
            } = args.as_ref();
            pdf_to_gif::handle_pdf_to_gif_command(input, output, *fps, *delay, *max_pages, *width)
        }
        AiMediaCommands::ShowcaseGif(args) => {
            let crate::cli::ShowcaseGifArgs {
                input,
                output,
                fps,
                delay,
                width,
                transition_frames,
            } = args.as_ref();
            showcase_gif::handle_showcase_gif_command(
                input,
                output,
                *fps,
                *delay,
                *width,
                *transition_frames,
            )
        }
        AiMediaCommands::ImagesToGif(args) => {
            let crate::cli::ImagesToGifArgs {
                input,
                inputs,
                output,
                fps,
                delay,
                width,
            } = args.as_ref();
            images_to_gif::handle_images_to_gif_command(
                input,
                inputs.as_deref(),
                output,
                *fps,
                *delay,
                *width,
            )
        }
        AiMediaCommands::ImgOptimizeForLlm {
            input,
            output,
            max_dim,
            quality,
        } => img_optimize_for_llm::handle_img_optimize_for_llm_command(
            input, output, *max_dim, *quality,
        ),
        AiMediaCommands::ImgDeskew {
            input,
            output,
            angle,
        } => img_deskew::handle_img_deskew_command(input, output, *angle),
        AiMediaCommands::ImgConvert {
            input,
            output,
            format,
            quality,
        } => img_convert::handle_img_convert_command(input, output, format, *quality),
        AiMediaCommands::ImgCropToContent {
            input,
            output,
            threshold,
            padding,
        } => img_crop_to_content::handle_img_crop_to_content_command(
            input, output, *threshold, *padding,
        ),
        AiMediaCommands::ImgRedact {
            input,
            output,
            rect,
            color,
        } => img_redact::handle_img_redact_command(input, output, rect, color),
    }
}
