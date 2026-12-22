---
title: Python SDK Typed Tools
description: Complete reference of all 68 exported functions and _bytes variants in the usepaperpilot Python SDK.
---

All typed functions in `paperpilot` are defined in `paperpilot.pyi` with full type annotations. Every function accepts `bytes` (or `str` for file/directory paths where noted) and returns typed Python objects.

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

## Generic Tool Dispatch

| Function | Signature | Description |
| :--- | :--- | :--- |
| [`list_tools`](/python/tools/list_tools/) | `() -> list[ToolInfo]` | List all available tools with IDs, names, descriptions, and categories. |
| [`run_tool`](/python/tools/run_tool/) | `(tool_id: str, params_json: str = "{}") -> str` | Execute any tool dynamically by ID with a JSON parameter string. |

```python
import json
import paperpilot

tools = paperpilot.list_tools()
for tool in tools[:3]:
    print(tool["id"], "-", tool["category"])

result = paperpilot.run_tool(
    "info",
    json.dumps({"input": "document.pdf"}),
)
print(json.loads(result))
```

## Extraction & RAG

| Function | Signature | Description |
| :--- | :--- | :--- |
| [`extract_text`](/python/tools/extract_text/) | `(pdf: bytes, pages: list[int] \| None = None) -> str` | Extract plain text, optionally for specific 1-based pages. |
| [`extract_text_bytes`](/python/tools/extract_text/) | `(pdf: bytes, pages: list[int] \| None = None) -> str` | Explicit `_bytes` alias for `extract_text`. |
| [`to_markdown`](/python/tools/to_markdown/) | `(pdf: bytes, include_bbox: bool = False) -> str` | Convert PDF content to Markdown (or JSON with `bbox` citations when `include_bbox=True`). |
| [`to_markdown_bytes`](/python/tools/to_markdown/) | `(pdf: bytes, include_bbox: bool = False) -> str` | Explicit `_bytes` alias for `to_markdown`. |
| [`chunk_rag`](/python/tools/chunk_rag/) | `(pdf: bytes, max_tokens: int = 512, overlap: int = 50) -> list[RagChunk]` | Split PDF into token-bounded RAG chunks. |
| [`chunk_rag_bytes`](/python/tools/chunk_rag/) | `(pdf: bytes, max_tokens: int = 512, overlap: int = 50) -> list[RagChunk]` | Explicit `_bytes` alias for `chunk_rag`. |
| [`extract_tables`](/python/tools/extract_tables/) | `(pdf: bytes, format: str = "json", pages: str \| None = None, include_bbox: bool = False) -> str` | Extract tables as JSON or CSV (with `bbox` citations when `include_bbox=True`). |
| [`search`](/python/tools/search/) | `(pdf: bytes, query: str) -> list[int]` | Return 1-based page numbers matching `query`. |
| [`extract_patterns`](/python/tools/extract_patterns/) | `(pdf: bytes, pattern: str) -> str` | Extract regex/pattern matches from text. |
| [`extract_images`](/python/tools/extract_images/) | `(pdf: bytes, output_dir: str) -> list[str]` | Extract embedded images to `output_dir`. |
| [`bookmarks`](/python/tools/bookmarks/) | `(pdf: bytes) -> str` | Extract document bookmarks/outline. |
| [`classify`](/python/tools/classify/) | `(pdf: bytes) -> str` | Classify document type and structure. |

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

# Plain text & Markdown
text = paperpilot.extract_text(pdf, pages=[1, 2])
text_b = paperpilot.extract_text_bytes(pdf, pages=[1, 2])
md = paperpilot.to_markdown(pdf)
md_b = paperpilot.to_markdown_bytes(pdf)

# RAG chunking
chunks = paperpilot.chunk_rag(pdf, max_tokens=512, overlap=50)
chunks_b = paperpilot.chunk_rag_bytes(pdf, max_tokens=512, overlap=50)

# Tables, search, patterns, images, bookmarks, classification
tables_json = paperpilot.extract_tables(pdf, format="json", pages="1-3")
matching_pages = paperpilot.search(pdf, "invoice")
emails_json = paperpilot.extract_patterns(pdf, r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}")
image_paths = paperpilot.extract_images(pdf, "./extracted_images")
outline = paperpilot.bookmarks(pdf)
doc_class = paperpilot.classify(pdf)
```

## Manipulation & Pages

| Function | Signature | Description |
| :--- | :--- | :--- |
| [`merge`](/python/tools/merge/) | `(pdfs: list[bytes]) -> bytes` | Merge multiple PDFs into one. |
| [`merge_bytes`](/python/tools/merge/) | `(pdfs: list[bytes]) -> bytes` | Explicit `_bytes` alias for `merge`. |
| [`merge_alternate`](/python/tools/merge_alternate/) | `(pdf_a: bytes, pdf_b: bytes) -> bytes` | Interleave pages from two PDFs. |
| [`split`](/python/tools/split/) | `(pdf: bytes, ranges: str) -> list[bytes]` | Split a PDF by page ranges (e.g. `"1-3,4-6"`). |
| [`split_bytes`](/python/tools/split/) | `(pdf: bytes, ranges: str) -> list[bytes]` | Explicit `_bytes` alias for `split`. |
| [`split_by_outline`](/python/tools/split_by_outline/) | `(pdf: bytes) -> bytes` | Split PDF using its bookmark outline. |
| [`burst`](/python/tools/burst/) | `(pdf: bytes, output_dir: str) -> list[str]` | Burst PDF into single-page files in `output_dir`. |
| [`delete_pages`](/python/tools/delete_pages/) | `(pdf: bytes, pages: list[int]) -> bytes` | Remove specified 1-based pages. |
| [`reorder_pages`](/python/tools/reorder_pages/) | `(pdf: bytes, order: list[int]) -> bytes` | Reorder pages according to `order`. |
| [`extract_pages`](/python/tools/extract_pages/) | `(pdf: bytes, pages: list[int]) -> bytes` | Extract a subset of pages into a new PDF. |
| [`extract_pages_bytes`](/python/tools/extract_pages/) | `(pdf: bytes, pages: list[int]) -> bytes` | Explicit `_bytes` alias for `extract_pages`. |
| [`rotate`](/python/tools/rotate/) | `(pdf: bytes, degrees: int, pages: list[int] \| None = None) -> bytes` | Rotate all or selected pages. |
| [`rotate_bytes`](/python/tools/rotate/) | `(pdf: bytes, degrees: int, pages: list[int] \| None = None) -> bytes` | Explicit `_bytes` alias for `rotate`. |
| [`auto_rotate`](/python/tools/auto_rotate/) | `(pdf: bytes) -> bytes` | Automatically detect and fix page orientation. |
| [`crop`](/python/tools/crop/) | `(pdf: bytes, left: float, bottom: float, right: float, top: float) -> bytes` | Crop page boxes by coordinates. |
| [`scale_pages`](/python/tools/scale_pages/) | `(pdf: bytes, target_size: str = "A4", scale_factor: float = 1.0, maintain_aspect_ratio: bool = True, center_content: bool = True) -> bytes` | Resize/scale pages to a target paper size. |
| [`nup`](/python/tools/nup/) | `(pdf: bytes, pages_per_sheet: int = 2) -> bytes` | Arrange multiple pages per sheet. |
| [`booklet`](/python/tools/booklet/) | `(pdf: bytes) -> bytes` | Impose pages into booklet layout. |
| [`posterize`](/python/tools/posterize/) | `(pdf: bytes, sheet_size: str = "A4") -> bytes` | Split large pages across multiple sheets. |
| [`page_numbers`](/python/tools/page_numbers/) | `(pdf: bytes, position: str = "bottom-center", format: str = "{n}/{total}") -> bytes` | Add formatted page numbers. |
| [`header_footer`](/python/tools/header_footer/) | `(pdf: bytes, text: str, position: str = "bottom-center") -> bytes` | Add header or footer text. |
| [`bates`](/python/tools/bates/) | `(pdf: bytes, start_number: int = 1, prefix: str = "", padding: int = 6, position: str = "bottom-right") -> bytes` | Apply Bates numbering. |
| [`watermark`](/python/tools/watermark/) | `(pdf: bytes, text: str, angle: float = 45.0, opacity: float = 0.2, font_size: float \| None = None, color: str \| None = None, pages: list[int] \| None = None) -> bytes` | Stamp a text watermark across pages. |
| [`watermark_bytes`](/python/tools/watermark/) | `(pdf: bytes, text: str, angle: float = 45.0, opacity: float = 0.2, font_size: float \| None = None, color: str \| None = None, pages: list[int] \| None = None) -> bytes` | Explicit `_bytes` alias for `watermark`. |
| [`stamp`](/python/tools/stamp/) | `(pdf: bytes, image_data: str) -> bytes` | Stamp an image onto pages. |
| [`flatten`](/python/tools/flatten/) | `(pdf: bytes) -> bytes` | Flatten form fields and annotations. |
| [`invert_colors`](/python/tools/invert_colors/) | `(pdf: bytes) -> bytes` | Invert PDF colors (dark mode). |

```python
import base64
import paperpilot

with open("a.pdf", "rb") as f:
    pdf_a = f.read()
with open("b.pdf", "rb") as f:
    pdf_b = f.read()

# Merging & splitting
merged = paperpilot.merge([pdf_a, pdf_b])
merged_b = paperpilot.merge_bytes([pdf_a, pdf_b])
interleaved = paperpilot.merge_alternate(pdf_a, pdf_b)
parts = paperpilot.split(merged, "1-2,3-4")
parts_b = paperpilot.split_bytes(merged, "1-2,3-4")
by_outline = paperpilot.split_by_outline(merged)
page_files = paperpilot.burst(pdf_a, "./burst_pages")

# Page selection & ordering
trimmed = paperpilot.delete_pages(pdf_a, [2])
reordered = paperpilot.reorder_pages(pdf_a, [3, 1, 2])
subset = paperpilot.extract_pages(pdf_a, [1, 3])
subset_b = paperpilot.extract_pages_bytes(pdf_a, [1, 3])

# Orientation, cropping & layout
rotated = paperpilot.rotate(pdf_a, 90, pages=[1])
rotated_b = paperpilot.rotate_bytes(pdf_a, 90, pages=[1])
auto_rot = paperpilot.auto_rotate(pdf_a)
cropped = paperpilot.crop(pdf_a, left=36.0, bottom=36.0, right=576.0, top=756.0)
scaled = paperpilot.scale_pages(pdf_a, target_size="A4", scale_factor=1.0, maintain_aspect_ratio=True, center_content=True)
two_up = paperpilot.nup(pdf_a, pages_per_sheet=2)
booklet_pdf = paperpilot.booklet(pdf_a)
poster_pdf = paperpilot.posterize(pdf_a, sheet_size="A4")

# Numbering, headers, watermarks, stamps & visual transforms
numbered = paperpilot.page_numbers(pdf_a, position="bottom-center", format="{n}/{total}")
with_header = paperpilot.header_footer(pdf_a, text="Confidential", position="top-right")
bates_pdf = paperpilot.bates(pdf_a, start_number=1, prefix="EX-", padding=6, position="bottom-right")
watermarked = paperpilot.watermark(pdf_a, "DRAFT", angle=45.0, opacity=0.2, font_size=48.0, color="#FF0000", pages=[1])
watermarked_b = paperpilot.watermark_bytes(pdf_a, "DRAFT", angle=45.0, opacity=0.2)

with open("logo.png", "rb") as img:
    img_b64 = base64.b64encode(img.read()).decode("ascii")
stamped = paperpilot.stamp(pdf_a, img_b64)

flattened = paperpilot.flatten(pdf_a)
dark_mode = paperpilot.invert_colors(pdf_a)
```

## Security & Redaction

| Function | Signature | Description |
| :--- | :--- | :--- |
| [`encrypt`](/python/tools/encrypt/) | `(pdf: bytes, user_password: str, owner_password: str \| None = None) -> bytes` | Encrypt a PDF with user/owner passwords. |
| [`encrypt_bytes`](/python/tools/encrypt/) | `(pdf: bytes, user_password: str, owner_password: str \| None = None) -> bytes` | Explicit `_bytes` alias for `encrypt`. |
| [`decrypt`](/python/tools/decrypt/) | `(pdf: bytes, password: str \| None = None) -> bytes` | Decrypt a password-protected PDF. |
| [`decrypt_bytes`](/python/tools/decrypt/) | `(pdf: bytes, password: str \| None = None) -> bytes` | Explicit `_bytes` alias for `decrypt`. |
| [`redact`](/python/tools/redact/) | `(pdf: bytes, terms: list[str], overlay_text: str \| None = None) -> bytes` | Redact matching terms from a PDF. |
| [`redact_bytes`](/python/tools/redact/) | `(pdf: bytes, terms: list[str], overlay_text: str \| None = None) -> bytes` | Explicit `_bytes` alias for `redact`. |
| [`scan_pii`](/python/tools/scan_pii/) | `(pdf: bytes) -> str` | Scan for PII and return structured findings. |
| [`sanitize`](/python/tools/sanitize/) | `(pdf: bytes, remove_metadata: bool = True, remove_attachments: bool = True, remove_scripts: bool = True, remove_thumbnails: bool = True, remove_private_data: bool = True) -> bytes` | Strip sensitive metadata, scripts, and attachments. |
| [`sanitize_bytes`](/python/tools/sanitize/) | `(pdf: bytes, remove_metadata: bool = True, remove_attachments: bool = True, remove_scripts: bool = True, remove_thumbnails: bool = True, remove_private_data: bool = True) -> bytes` | Explicit `_bytes` alias for `sanitize`. |
| [`remove_signatures`](/python/tools/remove_signatures/) | `(pdf: bytes) -> bytes` | Strip digital signatures. |

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

# Encryption & decryption
encrypted = paperpilot.encrypt(pdf, user_password="secret", owner_password="admin")
encrypted_b = paperpilot.encrypt_bytes(pdf, user_password="secret", owner_password="admin")
decrypted = paperpilot.decrypt(encrypted, password="secret")
decrypted_b = paperpilot.decrypt_bytes(encrypted, password="secret")

# Redaction & PII scanning
pii_report = paperpilot.scan_pii(pdf)
redacted = paperpilot.redact(pdf, terms=["SSN", "Confidential"], overlay_text="[REDACTED]")
redacted_b = paperpilot.redact_bytes(pdf, terms=["SSN", "Confidential"], overlay_text="[REDACTED]")

# Sanitization & signature removal
clean = paperpilot.sanitize(
    pdf,
    remove_metadata=True,
    remove_attachments=True,
    remove_scripts=True,
    remove_thumbnails=True,
    remove_private_data=True,
)
clean_b = paperpilot.sanitize_bytes(pdf)
unsigned = paperpilot.remove_signatures(pdf)
```

## Conversion & Inspection

| Function | Signature | Description |
| :--- | :--- | :--- |
| [`to_html`](/python/tools/to_html/) | `(pdf: bytes, preset: str \| None = None, custom_css: str \| None = None) -> str` | Render PDF content to HTML. |
| [`to_json`](/python/tools/to_json/) | `(pdf: bytes, document_name: str = "document.pdf") -> str` | Export structured PDF representation as JSON. |
| [`to_epub`](/python/tools/to_epub/) | `(pdf: bytes) -> bytes` | Convert PDF to EPUB format. |
| [`to_pdfa`](/python/tools/to_pdfa/) | `(pdf: bytes) -> bytes` | Convert PDF to archival PDF/A format. |
| [`info`](/python/tools/info/) | `(pdf: bytes) -> PdfInfo` | Return `page_count` and `version`. |
| [`info_bytes`](/python/tools/info/) | `(pdf: bytes) -> PdfInfo` | Explicit `_bytes` alias for `info`. |
| [`set_metadata`](/python/tools/set_metadata/) | `(pdf: bytes, title: str \| None = None, author: str \| None = None, subject: str \| None = None, keywords: str \| None = None) -> bytes` | Update PDF document metadata fields. |
| [`validate`](/python/tools/validate/) | `(pdf: bytes) -> dict[str, Any]` | Validate PDF structure and compliance. |
| [`compare`](/python/tools/compare/) | `(pdf_a: bytes, pdf_b: bytes) -> CompareResult` | Compare two PDFs and return differing page numbers. |
| [`hash_pdf`](/python/tools/hash_pdf/) | `(input_path: str) -> str` | Compute cryptographic hash of a PDF file on disk. |

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()
with open("other.pdf", "rb") as f:
    other = f.read()

# Format conversions
html = paperpilot.to_html(pdf, preset="clean", custom_css="body { font-family: sans-serif; }")
json_str = paperpilot.to_json(pdf, document_name="document.pdf")
epub_bytes = paperpilot.to_epub(pdf)
pdfa_bytes = paperpilot.to_pdfa(pdf)

# Metadata, validation, comparison & hashing
meta = paperpilot.info(pdf)
meta_b = paperpilot.info_bytes(pdf)
updated = paperpilot.set_metadata(
    pdf,
    title="Annual Report",
    author="Jane Doe",
    subject="Finance",
    keywords="2026, report",
)
validation = paperpilot.validate(pdf)
diff = paperpilot.compare(pdf, other)
digest = paperpilot.hash_pdf("document.pdf")
```

## Optimization & Repair

| Function | Signature | Description |
| :--- | :--- | :--- |
| [`compress`](/python/tools/compress/) | `(pdf: bytes, level: str = "medium") -> bytes` | Compress a PDF (`"low"`, `"medium"`, `"high"`). |
| [`compress_bytes`](/python/tools/compress/) | `(pdf: bytes, level: str = "medium") -> bytes` | Explicit `_bytes` alias for `compress`. |
| [`repair`](/python/tools/repair/) | `(pdf: bytes) -> bytes` | Repair a damaged PDF structure. |
| [`repair_bytes`](/python/tools/repair/) | `(pdf: bytes) -> bytes` | Explicit `_bytes` alias for `repair`. |
| [`linearize`](/python/tools/linearize/) | `(pdf: bytes) -> bytes` | Linearize PDF for fast web viewing. |
| [`cleanup`](/python/tools/cleanup/) | `(pdf: bytes, sensitivity: int = 1) -> bytes` | Clean up unused objects and streams. |
| [`dedup_streams`](/python/tools/dedup_streams/) | `(pdf: bytes) -> bytes` | Deduplicate identical PDF content streams. |

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

compressed = paperpilot.compress(pdf, level="high")
compressed_b = paperpilot.compress_bytes(pdf, level="medium")
repaired = paperpilot.repair(pdf)
repaired_b = paperpilot.repair_bytes(pdf)
web_ready = paperpilot.linearize(pdf)
cleaned = paperpilot.cleanup(pdf, sensitivity=2)
deduped = paperpilot.dedup_streams(pdf)
```
