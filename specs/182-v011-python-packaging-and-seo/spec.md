# Spec 182: `v0.11.0` — Mixed Rust/Python Wheel Packaging, Automated Release Fixes & Web SEO Micro-Tool Routes

## Metadata
- **Spec Number**: 182
- **Title**: `v0.11.0` — Mixed Rust/Python Wheel (`paperpilot` + `pipe` + `loaders`), Release Automation & Web SEO Micro-Tool Routes
- **Branch**: `feature/v0.11.0`
- **Status**: ✅ Completed

---

## 1. Goals
1. **Mixed Rust/Python Wheel (`paperpilot-py`)**:
   - Restructure `paperpilot-py/python/` into a proper `paperpilot/` package (`__init__.py`, `pipe.py`, `loaders.py`) with `module-name = "paperpilot._paperpilot"` and `python-source = "python"` in `paperpilot-py/pyproject.toml`.
   - Re-export all 68 native Rust functions from `_paperpilot` in `paperpilot/__init__.py`, plus `pipe` / `Pipe` and `PaperPilotPDFLoader` / `PaperPilotPDFReader`.
   - Ensure `maturin build` / `sdist` includes all `.py` files (`.gitignore` negations verified) and `pip install` works cleanly.
2. **Automated Release Fixes**:
   - Ensure `.github/workflows/release.yml` uses `HOMEBREW_TAP_TOKEN` (with clear fallback/error message if unset) so `KrushnaVardhanReddy/homebrew-tap` bumps automatically on `v*` tags.
   - Ensure `.github/workflows/pypi.yml` supports both `v*` tag pushes (with provenance) and `workflow_dispatch`.
3. **Web SEO Micro-Tool Routes (`apps/web`)**:
   - Support clean `/tools/<tool-id>` routes (e.g. `/tools/pdf-to-markdown`, `/tools/compress-pdf`, `/tools/sanitize-pdf`, `/tools/merge-pdf`, `/tools/split-pdf`) that open the browser WASM playground directly on that tool with per-route `<title>` / `<meta name="description">`.

---

## 2. TDD Task Breakdown

### Phase A: Python Mixed Wheel (TDD)
- [x] **Task A1 (Tests first)**: Add wheel-packaging & import tests in `paperpilot-py/tests/test_package_exports.py` verifying `from paperpilot import pipe, Pipe, to_markdown, ocr_image, PaperPilotPDFLoader, PaperPilotPDFReader` and `paperpilot_pipe` backwards-compatibility alias.
- [x] **Task A2 (Implementation)**: Create `paperpilot-py/python/paperpilot/__init__.py`, `pipe.py`, `loaders.py` (with lazy framework imports), update `paperpilot-py/src/lib.rs` `#[pymodule] fn _paperpilot`, and update `paperpilot-py/pyproject.toml` (`module-name = "paperpilot._paperpilot"`, `python-source = "python"`).
- [x] **Task A3 (Verify)**: Run `maturin build --offline` (or `maturin develop`) and `pytest paperpilot-py/tests/ -v` — 0 failures, 0 skips.

### Phase B: Release Automation
- [x] **Task B1**: Inspect `.github/workflows/release.yml` Homebrew tap step and ensure it uses `secrets.HOMEBREW_TAP_TOKEN` cleanly.
- [x] **Task B2**: Update `.github/workflows/pypi.yml` `Publish to PyPI` condition if needed.

### Phase C: Web SEO Micro-Tool Routes (TDD)
- [x] **Task C1 (Tests first)**: Add unit/route-mapping tests for `/tools/<slug>` → WASM tool ID + metadata (`title`, `description`).
- [x] **Task C2 (Implementation)**: Wire `/tools/<slug>` routing in `apps/web/src/App.svelte` / `OperationsView.svelte` and update `document.title` / meta description.
- [x] **Task C3 (Verify)**: Run `npm --prefix apps/web run build` and `make review-check` — 0 errors.
- [x] **Task C4 (`sitemap.xml`)**: Add all `/tools/<slug>` SEO routes to `apps/web/public/sitemap.xml` and verify `dist/sitemap.xml`.

### Phase D: LangChain Integration & Document-to-Markdown Alias
- [x] **Task D1 (`document_to_markdown` Alias)**: Add `document_to_markdown` alias across Python (`paperpilot-py`), CLI (`paperpilot-cli`), REST (`paperpilot-gateway`), MCP (`paperpilot-mcp`), and Desktop UI (`apps/desktop`, displayed as "Document to Markdown").
- [x] **Task D2 (`PaperPilotLoader` & `PaperPilotDirectoryLoader`)**: Implement `PaperPilotLoader` and `PaperPilotDirectoryLoader` with directory & glob loading and LangChain `BaseLoader` compatibility (`lazy_load()` / `load()`).
- [x] **Task D3 (`integrations/langchain-paperpilot/`)**: Scaffold the `langchain-paperpilot` partner package (`pyproject.toml`, `DOCS_TEMPLATE.mdx`, tests, and loader exports).
- [x] **Task D4 (`integrations/llama-index-readers-paperpilot/`)**: Scaffold the `llama-index-readers-paperpilot` partner package (`pyproject.toml`, `README.md`, `llama_index/readers/paperpilot/__init__.py` re-exporting `PaperPilotPDFReader` / `PaperPilotReader`, and tests).
- [x] **Task D5 (`integrations/haystack-paperpilot/`)**: Scaffold the `haystack-paperpilot` partner package (`pyproject.toml`, `README.md`, `haystack_paperpilot/__init__.py` implementing `PaperPilotConverter` with `run(sources=..., mode="markdown"|"rag")`, and tests).
