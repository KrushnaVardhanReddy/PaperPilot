# Spec 192: PDF-to-Markdown `--pages` (Page Selection)

## Overview
Add optional `pages` parameter (`Option<String>`, 1-based inclusive page numbers and ranges such as `"3"` or `"1-5,10"`) to PDF-to-Markdown across all PaperPilot interfaces (`paperpilot-pdf`, `paperpilot-cli`, `paperpilot-py`, `paperpilot-mcp`, and `apps/desktop`).

## Requirements
1. **Core (`paperpilot-pdf`)**:
   - `PdfToMarkdownOperation` supports `pages: Option<String>` (with builder `.with_pages(impl Into<String>)`).
   - `multiformat::to_markdown_bytes_with_options` (or equivalent) / `PdfToMarkdownOperation` filters pages using the existing 1-based inclusive page-range parser in `paperpilot-pdf`.
   - When `pages` is `None` or `"all"`, all pages are converted (preserving existing behavior).
   - When `pages` is `Some(...)`, only the selected 1-based pages are converted to Markdown.
   - Invalid page range strings or out-of-bounds page numbers return an explicit `PdfError`.

2. **CLI (`paperpilot-cli`)**:
   - `pdf-to-markdown` accepts `--pages <PAGES>`.
   - `convert` accepts `--pages <PAGES>` when converting PDF to Markdown.

3. **Python (`paperpilot-py`)**:
   - `to_markdown` and `document_to_markdown` accept `pages: Optional[str] = None`.

4. **MCP (`paperpilot-mcp`)**:
   - `pdf_to_markdown` schema and handler accept optional `pages: String`.

5. **Desktop UI (`apps/desktop`)**:
   - `OperationsPanel.svelte` for `pdf_to_markdown` / `pdf_convert_markdown` includes a `pages` text input (placeholder `"e.g. 1-3, 5"`).
   - `operationArgsBuilder.ts` wires `pages` to `--pages` when non-empty.
   - `operationArgsBuilder.test.ts` includes unit tests for `pages` on `pdf_to_markdown`.

6. **Documentation**:
   - Update `paperpilot-py/README.md` to document `pages`.

## Verification (Spec-TDD)
- Write failing unit tests in `paperpilot-pdf` first, then implement.
- Run `CARGO_BUILD_JOBS=4 cargo test -p paperpilot-pdf --lib`
- Run `CARGO_BUILD_JOBS=4 cargo test -p paperpilot-cli --lib`
- Run `XDG_CONFIG_HOME=/tmp ASTRO_TELEMETRY_DISABLED=1 CARGO_BUILD_JOBS=4 make ci-check`
- Run `CARGO_BUILD_JOBS=4 make review-check`
