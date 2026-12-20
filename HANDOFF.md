# PaperPilot — Session Handoff Guide

> **Single Source of Truth** for resuming work on PaperPilot.  
> Start any new agent or human session by reading this document.  
> **Date of Last Update:** December 20, 2026
>
> **Active Target (Milestone: `v0.13.0` — Ready to Ship; `v0.12.0` Released):**
> 1. **`v0.11.0`–`v0.11.2` Completed & Published**: Unified multi-format ingestion (PDF, DOCX, PPTX, XLSX, HTML, EPUB, CSV, JSON, MD, TXT, XML, Images), LaTeX math & complex table reconstruction, `page_chunks=True` streaming, `document_to_markdown` alias across Python/CLI/REST/MCP/Desktop UI, LangChain `BaseLoader` + `PaperPilotDirectoryLoader`, PyPI releases (`usepaperpilot==0.11.1`, `langchain-paperpilot==0.11.1`, `llama-index-readers-paperpilot==0.11.2`, `haystack-paperpilot==0.11.2`), interactive WASM blog + Colab notebooks, **Vectorless Tree-Traversal RAG (`to_tree`)** across all 5 interfaces + Python SDK, optional **`bbox` citations** (`specs/185-v012-bbox-citations/`), **public accuracy benchmarks** (`specs/186-v012-accuracy-benchmarks/`), Python release benchmarks (`0.68ms–3.2ms`), QPDF edge-case corpus QA (`519/519` passing + `/ObjStm` cycle fix), Desktop E2E (`16/16` passing), SEO/`llms.txt` updates, and Dependabot PRs #412–#416 synced.
> 2. **`v0.13.0` Ready to Ship (All 15 packages bumped to `0.13.0`)**:
>    - **Verso/recto running header filtering & column-break ordering** (`xycut.rs`).
>    - **Cross-page running header/footer frequency pass** (`Spec 195`).
>    - **Multi-page Markdown table stitching** (`Spec 196`).
>    - **`compare --mode text`** (`pdf_diff_bytes` unified diff, `Spec 197`).
>    - **`pdf_ua_lint`** PDF/UA-1 accessibility linter (`Spec 198`).
>    - **`pdf_fingerprint`** steganographic HMAC-SHA256 fingerprinting (`Spec 199`).
>    - **Full `include_bbox` parity** across Core, CLI (`pdf-to-markdown --include-bbox`), MCP (`pdf_to_markdown`, `document_to_markdown`), REST Gateway (`handlers.rs`), Python SDK (`paperpilot-py`), and Desktop UI (`operationArgsBuilder.ts`) (`Spec 200`).
>    - **Automatic in-memory PDF healing** (`RepairOperation::load_document_resilient`) across the remaining 14 operations + `to_tree` (`Spec 201`).
>    - **Rich Web Studio sample gallery** (`Document`, `Invoice / Memo`, `Fillable Form` pills in `DropZone.svelte`) (`Spec 202`).
>    - **Interactive pre-download visual preview** (`VisualPreviewCanvas.svelte` — Before/After canvas preview for Rotate, Watermark, Bates Numbering, and Redact) (`Spec 203`).
>    - **Complex table reconstruction** (ragged row normalization, `colspan`/`rowspan` expansion, multi-page header deduplication; Cell Exact-Match & F1: `1.0000`) (`Spec 204`).
>    - **Performance**: `extract_tables` skips image extraction/encoding (~15.7× faster on image-heavy PDFs); `to_html` uses fast PNG encoding (`CompressionType::Fast` / `FilterType::NoFilter`) and parallel `rayon` encoding on native targets.
>    - **E2E**: Added Suite 4 (`e2e_unmocked_suite4_missing_tools.spec.ts`, 101/101 passing), fixed 4 stale assertions/locators in Suites 1–2, and dynamic `pdf_merge` page count in `top12_cleanroom_audit.rs`.
>    - **Release**: All 15 workspace crates, Python packages, and MCP npm package bumped to `0.13.0`.
>    - **Next Up**: Enterprise expansion. See [`ROADMAP.md`](ROADMAP.md) and [`PHASES.md`](PHASES.md).
> 3. **Active Branch**: `fix/xycut-verso-recto-column-break`.

---

## ✅ Pre-Release Local Checklist (Before Triggering `release.yml`)

Run these locally **before** merging to `main` and triggering `Release Build & Publish`:
1. **`make review-check`** — runs `clippy`, workspace `cargo check`, `wasm32-unknown-unknown` check, Rust unit tests (`paperpilot-pdf`, `paperpilot-cli`, `paperpilot-mcp`), `mypy`, `apps/web`, and `apps/desktop`.
2. **`wasm-pack build --target web --release paperpilot-wasm`** — verifies the exact CI WASM release build.
3. **`make ai-review BASE=main HEAD=HEAD`** — runs the local adversarial diff review (`scripts/ai_review.py`) with 0 rate limits.
4. **Post-merge sanity check**: after merging `feature/dev` -> `main`, verify `git diff feature/dev main -- paperpilot-pdf/Cargo.toml paperpilot-wasm/Cargo.toml` is empty before triggering `release.yml`.

---

## 🛠️ Architectural & Operational Rules

1. **System Resource Constraint (`-j 4` is MANDATORY on local machine):**
   - **ALWAYS** pass `-j 4` for all local `cargo test`, `cargo build`, or `cargo check` commands (e.g. `cargo test -p paperpilot-pdf -j 4`).
   - Unbounded cargo compilations will exhaust memory and freeze the host machine / log off the system.

2. **Feature Branch Protocol (No Direct Pushes to `main`):**
   - All development, bug fixes, and experiments must occur on dedicated feature branches or reviewed into `feature/dev`. Never push directly to `main`.

3. **The Single Core Runner + 5 Wrappers Architecture Pattern:**
   - Every tool operation MUST have exactly **ONE** core in-memory engine implementation in `paperpilot-pdf`:
     ```rust
     pub fn run_operation_bytes(input_bytes: &[u8], config: &Config) -> Result<Vec<u8>, OperationError>
     ```
   - 5 Thin Interface Wrappers: CLI (`paperpilot-cli`), MCP (`paperpilot-mcp`), REST Gateway (`paperpilot-gateway`), WASM Engine (`paperpilot-wasm`), and Desktop/Embed (`apps/desktop`, `apps/embed`).

4. **Zero-Mock Policy on Tests:**
   - Test fixtures must be real disk fixtures or synthesized byte buffers (`fixtures/`, `paperpilot-pdf/tests/fixtures/`). Never mock PDF bytes or operation responses.

5. **WASM Isolation Guarantee:**
   - Never add OS-specific filesystem watchers or native network sockets (`mio`, `tokio/net`, `notify`) to `paperpilot-core` or common dependencies of `paperpilot-wasm`.

6. **Knowledge Graph Maintenance:**
   - After modifying project code files, run `graphify-rs build` to keep the knowledge graph synchronized.

---

## 🛠️ Quick Command Reference

```bash
# 1. Review & CI Checks
CARGO_BUILD_JOBS=4 make review-check
CARGO_BUILD_JOBS=4 make ci-check

# 2. Rust Unit Tests (Always use -j 4)
cargo test -p paperpilot-pdf --lib -j 4
cargo test -p paperpilot-mcp --lib -j 4
cargo test -p paperpilot-gateway -j 4
cargo test -p paperpilot-cli -j 4

# 3. Python & QPDF Corpus Tests
# Setup: create a virtualenv, install dependencies, and build the `_paperpilot` extension:
#   python -m venv .venv && source .venv/bin/activate
#   pip install pytest maturin
#   CARGO_BUILD_JOBS=4 maturin develop -m paperpilot-py/Cargo.toml
python -m pytest paperpilot-py/tests/ -v

# 4. Desktop Vitest & WebdriverIO E2E
pnpm --dir apps/desktop test
CARGO_BUILD_JOBS=4 make test-desktop-e2e

# 5. Knowledge Graph Refresh
graphify-rs build
```

---

## Constraints / Do Not Touch

- **Never commit compiled binaries** (e.g., `paperpilot-py/python/paperpilot/_paperpilot.abi3.so`, `target/`).
- **Never merge `feature/linkedin-showcase-assets` into `feature/dev`** (only sync `feature/dev` -> `feature/linkedin-showcase-assets`).
- **Always run `make review-check` before pushing**.
- **Keep `ocr-image` and other native-only tools out of WASM/Web** unless an explicit JS/WASM implementation exists.

---

## 🚀 What You Should Do Next

1. **Release `usepaperpilot` v0.12.0 (and integrations) via GitHub Actions**: Bump the package version to `0.12.0` in `paperpilot-py/pyproject.toml` and `paperpilot-py/Cargo.toml`, merge `feature/v0.12.0`, and tag/release `v0.12.0`. `.github/workflows/pypi.yml` automatically publishes `usepaperpilot` and then builds and publishes `integrations/langchain-paperpilot`, `integrations/llama-index-readers-paperpilot`, and `integrations/haystack-paperpilot` to PyPI.
2. **Open a PR to `github.com/langchain-ai/docs`**:
   - From `KrushnaVardhanReddy/LangChaindDocs:feat/paperpilot-document-loader` → `langchain-ai/docs:main`.
3. **Publish Showcase Posts**:
   - Start with Week 30 (`to_tree` Vectorless RAG), then Week 32 (Python Benchmarks), Week 01 (PII Redaction), and Week 31 (`document_to_markdown` + LangChain).
