---
title: Python SDK Typed Tools
description: Complete reference of all typed functions and _bytes variants in the usepaperpilot Python SDK.
---

All typed functions in `paperpilot` are defined in `paperpilot.pyi` with full type annotations.

## Return Types

```python
class RagChunk(TypedDict, total=False):
    index: int
    text: str
    token_count: int
    page_start: int
    page_end: int
    headings: list[str]

class PdfInfo(TypedDict):
    page_count: int
    version: str

class ToolInfo(TypedDict):
    id: str
    name: str
    description: str
    category: str

class CompareResult(TypedDict):
    diff_detected: bool
    pages: list[int]
```

## Core Tools

| Function | Signature | Description |
| :--- | :--- | :--- |
| `merge` | `(pdfs: list[bytes]) -> bytes` | Merge multiple PDFs into one. |
| `split` | `(pdf: bytes, ranges: str) -> list[bytes]` | Split a PDF by page ranges (e.g. `"1-3,4-6"`). |
| `compress` | `(pdf: bytes, level: str = "medium") -> bytes` | Compress a PDF (`"low"`, `"medium"`, `"high"`). |
| `to_markdown` | `(pdf: bytes) -> str` | Convert PDF content to Markdown. |
| `extract_text` | `(pdf: bytes, pages: list[int] \| None = None) -> str` | Extract plain text, optionally for specific 1-based pages. |
| `chunk_rag` | `(pdf: bytes, max_tokens: int = 512, overlap: int = 50) -> list[RagChunk]` | Split PDF into token-bounded RAG chunks. |
| `redact` | `(pdf: bytes, terms: list[str], overlay_text: str \| None = None) -> bytes` | Redact matching terms from a PDF. |
| `encrypt` | `(pdf: bytes, user_password: str, owner_password: str \| None = None) -> bytes` | Encrypt a PDF with user/owner passwords. |
| `info` | `(pdf: bytes) -> PdfInfo` | Return `page_count` and `version`. |
| `repair` | `(pdf: bytes) -> bytes` | Repair a damaged PDF structure. |
| `rotate` | `(pdf: bytes, degrees: int, pages: list[int] \| None = None) -> bytes` | Rotate all or selected pages. |
| `watermark` | `(pdf: bytes, text: str, angle: float = 45.0, opacity: float = 0.2, font_size: float \| None = None, color: str \| None = None, pages: list[int] \| None = None) -> bytes` | Stamp a text watermark across pages. |

### Core `_bytes` Variants

The following explicit `_bytes` aliases share the exact same signatures as their counterparts above:

- `merge_bytes(pdfs: list[bytes]) -> bytes`
- `compress_bytes(pdf: bytes, level: str = "medium") -> bytes`
- `to_markdown_bytes(pdf: bytes) -> str`
- `extract_text_bytes(pdf: bytes, pages: list[int] | None = None) -> str`
- `chunk_rag_bytes(pdf: bytes, max_tokens: int = 512, overlap: int = 50) -> list[RagChunk]`
- `info_bytes(pdf: bytes) -> PdfInfo`
- `rotate_bytes(pdf: bytes, degrees: int, pages: list[int] | None = None) -> bytes`
- `watermark_bytes(pdf: bytes, text: str, angle: float = 45.0, opacity: float = 0.2, font_size: float | None = None, color: str | None = None, pages: list[int] | None = None) -> bytes`
- `split_bytes(pdf: bytes, ranges: str) -> list[bytes]`
- `redact_bytes(pdf: bytes, terms: list[str], overlay_text: str | None = None) -> bytes`
- `encrypt_bytes(pdf: bytes, user_password: str, owner_password: str | None = None) -> bytes`
- `repair_bytes(pdf: bytes) -> bytes`

## Batch 1: Security, Page Manipulation & Comparison

| Function | Signature | Description |
| :--- | :--- | :--- |
| `decrypt` | `(pdf: bytes, password: str \| None = None) -> bytes` | Decrypt a password-protected PDF. |
| `sanitize` | `(pdf: bytes, remove_metadata: bool = True, remove_attachments: bool = True, remove_scripts: bool = True, remove_thumbnails: bool = True, remove_private_data: bool = True) -> bytes` | Strip sensitive metadata, scripts, and attachments. |
| `flatten` | `(pdf: bytes) -> bytes` | Flatten form fields and annotations. |
| `delete_pages` | `(pdf: bytes, pages: list[int]) -> bytes` | Remove specified pages. |
| `reorder_pages` | `(pdf: bytes, order: list[int]) -> bytes` | Reorder pages according to `order`. |
| `extract_pages` | `(pdf: bytes, pages: list[int]) -> bytes` | Extract a subset of pages into a new PDF. |
| `crop` | `(pdf: bytes, left: float, bottom: float, right: float, top: float) -> bytes` | Crop page boxes by coordinates. |
| `compare` | `(pdf_a: bytes, pdf_b: bytes) -> CompareResult` | Compare two PDFs and return differing page numbers. |

**Batch 1 `_bytes` Variants:**
- `decrypt_bytes(pdf: bytes, password: str | None = None) -> bytes`
- `sanitize_bytes(pdf: bytes, remove_metadata: bool = True, remove_attachments: bool = True, remove_scripts: bool = True, remove_thumbnails: bool = True, remove_private_data: bool = True) -> bytes`
- `extract_pages_bytes(pdf: bytes, pages: list[int]) -> bytes`

## Batch 2: Extraction, Conversion & Formatting

| Function | Signature | Description |
| :--- | :--- | :--- |
| `extract_tables` | `(pdf: bytes, format: str = "json", pages: str \| None = None) -> str` | Extract tables as JSON or CSV. |
| `search` | `(pdf: bytes, query: str) -> list[int]` | Return page numbers matching `query`. |
| `scan_pii` | `(pdf: bytes) -> str` | Scan for PII and return structured findings. |
| `bookmarks` | `(pdf: bytes) -> str` | Extract document bookmarks/outline. |
| `to_html` | `(pdf: bytes, preset: str \| None = None, custom_css: str \| None = None) -> str` | Render PDF content to HTML. |
| `to_json` | `(pdf: bytes, document_name: str = "document.pdf") -> str` | Export structured PDF representation as JSON. |
| `set_metadata` | `(pdf: bytes, title: str \| None = None, author: str \| None = None, subject: str \| None = None, keywords: str \| None = None) -> bytes` | Update PDF document metadata fields. |
| `page_numbers` | `(pdf: bytes, position: str = "bottom-center", format: str = "{n}/{total}") -> bytes` | Add formatted page numbers. |
| `scale_pages` | `(pdf: bytes, target_size: str = "A4", scale_factor: float = 1.0, maintain_aspect_ratio: bool = True, center_content: bool = True) -> bytes` | Resize/scale pages to a target paper size. |
| `validate` | `(pdf: bytes) -> dict[str, Any]` | Validate PDF structure and compliance. |
| `hash_pdf` | `(input_path: str) -> str` | Compute cryptographic hash of a PDF file on disk. |
| `burst` | `(pdf: bytes, output_dir: str) -> list[str]` | Burst PDF into single-page files in `output_dir`. |
| `bates` | `(pdf: bytes, start_number: int = 1, prefix: str = "", padding: int = 6, position: str = "bottom-right") -> bytes` | Apply Bates numbering. |
| `header_footer` | `(pdf: bytes, text: str, position: str = "bottom-center") -> bytes` | Add header or footer text. |
| `linearize` | `(pdf: bytes) -> bytes` | Linearize PDF for fast web viewing. |

## Batch 3: Optimization, Layout & Specialized Exports

| Function | Signature | Description |
| :--- | :--- | :--- |
| `cleanup` | `(pdf: bytes, sensitivity: int = 1) -> bytes` | Clean up unused objects and streams. |
| `classify` | `(pdf: bytes) -> str` | Classify document type/structure. |
| `extract_images` | `(pdf: bytes, output_dir: str) -> list[str]` | Extract embedded images to `output_dir`. |
| `auto_rotate` | `(pdf: bytes) -> bytes` | Automatically detect and fix page orientation. |
| `booklet` | `(pdf: bytes) -> bytes` | Impose pages into booklet layout. |
| `dedup_streams` | `(pdf: bytes) -> bytes` | Deduplicate identical PDF content streams. |
| `extract_patterns` | `(pdf: bytes, pattern: str) -> str` | Extract regex/pattern matches from text. |
| `invert_colors` | `(pdf: bytes) -> bytes` | Invert PDF colors (dark mode). |
| `merge_alternate` | `(pdf_a: bytes, pdf_b: bytes) -> bytes` | Interleave pages from two PDFs. |
| `nup` | `(pdf: bytes, pages_per_sheet: int = 2) -> bytes` | Arrange multiple pages per sheet. |
| `posterize` | `(pdf: bytes, sheet_size: str = "A4") -> bytes` | Split large pages across multiple sheets. |
| `remove_signatures` | `(pdf: bytes) -> bytes` | Strip digital signatures. |
| `split_by_outline` | `(pdf: bytes) -> bytes` | Split PDF using its bookmark outline. |
| `stamp` | `(pdf: bytes, image_data: str) -> bytes` | Stamp an image onto pages. |
| `to_epub` | `(pdf: bytes) -> bytes` | Convert PDF to EPUB format. |
| `to_pdfa` | `(pdf: bytes) -> bytes` | Convert PDF to archival PDF/A format. |
