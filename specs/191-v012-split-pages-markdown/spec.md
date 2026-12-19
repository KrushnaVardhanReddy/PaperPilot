# Spec 191: Split Pages Markdown Output (`--split-pages`)

## Overview
Add `--split-pages` flag to `paperpilot-cli` for Markdown conversion commands (`pdf-to-markdown` and `convert --format markdown|md`), writing per-page Markdown files (`page_001.md`, `page_002.md`, ...) instead of a single combined `.md` file.

## CLI Interface
- `paperpilot-cli pdf-to-markdown --input <FILE> --output <PATH> [--split-pages]`
- `paperpilot-cli convert --format md|markdown --input <FILE> [--output <PATH>] [--split-pages]`

## Output Directory Resolution
When `--split-pages` is enabled:
1. If `--output` is omitted (only possible in `convert`), write to `<input_stem>_pages/` in the current directory (or `output_pages/` if input has no stem).
2. If `--output` is an existing directory, or has no file extension (e.g. `out_dir/` or `out_dir`), write `page_001.md`, `page_002.md`, ... directly inside that directory (creating it if needed).
3. If `--output` is a file path with an extension (e.g. `out.md`), write `page_001.md`, `page_002.md`, ... into `<parent>/<stem>_pages/` (e.g. `out_pages/page_001.md`).

## Per-Page Splitting Behavior
- Each page `i` (1-indexed) is written to `page_{i:03}.md` (e.g. `page_001.md`, `page_002.md`, ..., `page_999.md`, `page_1000.md`).
- If the input is a PDF, extract per-page Markdown (splitting on page boundaries / per-page extraction).
- If the document has 1 page (or no page breaks), write `page_001.md`.

## Acceptance Criteria
- Unit/integration tests verify:
  - Output directory resolution for directory path, `.md` file path, and omitted `--output`.
  - Per-page file naming (`page_001.md`, `page_002.md`, ...).
  - Multi-page PDF produces multiple `page_NNN.md` files with expected content.
  - CLI parsing accepts `--split-pages` on both `pdf-to-markdown` and `convert`.
- Documentation updated in `paperpilot-cli/README.md`.
- `cargo test -p paperpilot-cli`, `make ci-check`, and `make review-check` pass.
