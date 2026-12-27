# PaperPilot — Session Handoff Guide

> **Single Source of Truth** for resuming work on PaperPilot.  
> Start any new agent or human session by reading this document.  
> **Date of Last Update:** December 22, 2026
>
> **Active Target (Milestone: `v0.16.0` — Complete; Branch: `feature/v0.16.0`):**
> - **`v0.16.0` Completed (Phase 6.8)**: Mixed-Language / Multi-Script OCR (`OcrsBackend`), Scanned-PDF OCR Fallback, and Public Accuracy & Speed Benchmarks (Spec 224).
>
> **Previous Milestone (`v0.14.0` — Active; `v0.13.0` Released):**
> 1. **`v0.13.0` Released & Verified**: Full `include_bbox` parity (Spec 200), self-healing PDF loading (Spec 201), Web Studio sample gallery (Spec 202), interactive visual preview (Spec 203), complex table reconstruction (Spec 204), initial Issue #428 fixes (Spec 205), live download breakdown popover (Spec 206), `pdf_ua_lint` (Spec 198), `pdf_fingerprint` (Spec 199), bounded-memory `pdf_diff`, `extract_tables` ~15.7× speedup, and 101/101 Desktop E2E tools passing.
> 2. **`v0.14.0` In Progress (Branch: `release/v0.14.0`)**:
>    - ✅ **Spec 207 (`table_coords.rs`) — Coordinate-Based `(x, y)` Span Table Detector**: Pure-Rust detector wired into `table.rs` with per-page refinement, `is_finite()` guards, `include_bbox`-gated identical-bbox replacement, prose edge-band trimming, and real CLI E2E verification passing all Issue #428 cases (`2201.09044.pdf` p9/p10/`9-10` and `2109.15103.pdf` p7). `paperpilot-pdf --lib`: **305/305 passing**.
>    - ✅ **Spec 208 (`table.rs` Single-Parse Cache)**: Opens `pdf_oxide::api::Pdf::from_bytes` once per document in `extract_tables_document` and caches `extract_spans` per page in a `HashMap`, eliminating duplicate parsing and skipping unused bbox work on replaced pages.
>    - ✅ **Spec 209 (`math_latex.rs` Formula / Equation Extraction to LaTeX)**: Pure-Rust extractor (0 new deps) returning display/inline LaTeX, equation numbers, and tight `bbox`es; verified on *Attention Is All You Need* (`1706.03762.pdf`), `2201.09044.pdf`, and `2109.15103.pdf`.
>    - ✅ **Spec 210 (`extract_math` Parity)**: Opt-in `extract_math` wired across Core (`to_markdown_with_math_options`), CLI (`--extract-math`), MCP (`pdf_to_markdown`, `document_to_markdown`), Python SDK (`extract_math=False`), Desktop UI (`extractMath`), and Docs. WASM does not expose `to_markdown`.
>    - ✅ **Spec 211 (Desktop UI Toggles)**: Added `Include BBox Citations` and `Extract Math Equations (LaTeX)` checkboxes in `OperationsPanel.svelte` with `$derived` mutual-exclusion masking (`svelte-check`: 0 errors).
>    - ✅ **Spec 212 (`figure_captions.rs` Figure / Caption Pairing)**: Pure-Rust extractor (0 new deps) pairing `Figure N:` / `Fig. N:` captions with nearby embedded image/Form XObject bboxes; verified on `1706.03762.pdf` (Figures 1–5), `2201.09044.pdf`, and `2109.15103.pdf`.
>    - ✅ **Spec 213 (`extract_figures` Parity)**: Opt-in `extract_figures` wired across Core (`to_markdown_with_full_options`), CLI (`--extract-figures`), MCP (`pdf_to_markdown`, `document_to_markdown`), Python SDK (`extract_figures=False`), Desktop UI (`OperationsPanel.svelte` + `operationArgsBuilder.ts`), and Docs; Local AI Review found 0 critical issues.
>    - ✅ **Spec 214 (Interactive Visual Redaction Box Drawing)**: Pointer drag drawing in `VisualPreviewCanvas.svelte` (`onpointerdown/move/up/cancel`, primary-button guard, dashed outline + corner handles, natural coordinate scaling, edge-rounded sync back to `OperationsView.svelte`).
>    - ✅ **Spec 215 (BERT `1810.04805` Edge-Case Fixes & 6-PDF Corpus E2E)**: Stripped `arXiv:` margin stamps, dehyphenated soft/line-break hyphens, normalized page-1 title blocks, and added `real_arxiv_corpus_e2e.rs` (`make test-corpus`).
>    - ✅ **Spec 216 (Document-Geometry Header/Footer Stripping & `conversion.rs` Bypass Fix)**: Replaced hardcoded `0.08`/`0.12` margin bands with page-extrema + Y-bucket clustering (`xycut.rs`), fixed `has_structured_md` bypass (`conversion.rs`), and added `postext_headers_e2e.rs` (`senales.pdf` 22× → 0×, `deep-sky.pdf` 7× → 0×).
>    - ✅ **Spec 217 (`to-tree` & 2-Column `extract-tables` Fixes)**: Ignored empty/`(Untitled)` bookmarks, added `pdf_oxide` fallback for `"Untitled Document"`, tightened heading classification (`to_tree.rs`), and rejected 2-column prose / sparse-row false positives (`table_coords.rs`). `paperpilot-pdf --lib`: **329/329**, `make test-corpus`: **8/8** passing.
>    - ✅ **Security Quick Fixes (`cargo audit`: 28 → 20)**: Bumped `calamine 0.38.0 → 0.39.0` (`tools/penta-interface-e2e`) and `reqwest 0.11 → 0.12` (`paperpilot-ai`). Track `pyo3 0.24 → 0.29` and `rsa 0.9.10 → 0.10` as separate `v0.15.0` PRs; monitor upstream `zip 8.6.0` (`docx-rs`, `office_oxide`, `rust_xlsxwriter`) and `libsql 0.10.0` (`rustls 0.22.4` / `h2 0.3.27`).
   - 🔜 **`v0.15.0` Tracked (Postext 10-Book QA)**: All 10 new Postext books (`tests/fixtures/postext/`) exited `0` with valid UTF-8 and `0` standalone numeric page numbers; strip remaining running book/chapter headers (`hongloumeng.pdf`, `kokoro.pdf`, `paradise-lost.pdf`, `postext.pdf`, `bioquimica-feduchi.pdf`) in `v0.15.0` via `(pattern, y_bucket)` matching in `xycut.rs` (they are already detected by `detect_repeating_margin_headers_footers` but fall outside `edge_proximity` when another element sits closer to the edge).
   - 🔜 **`v0.15.0`–`v0.16.0` Tracked (Competitor Gaps from `COMPETITORS.md`)**: Optional ONNX/pure-Rust OCR fallback for scanned/image-only PDFs, reproducible public accuracy/speed benchmarks (Spec 224 vs Docling, Marker, PyMuPDF4LLM, Unstructured), and schema-guided JSON `extract` + chart understanding.
>    - ✅ **Release & CI Upgrades**: `deploy-pages` reuses `wasm-pkg-dist` artifact, `pypi.yml` auto-triggered via `workflow_call` after release, `publish-npm` switched to zero-token **OIDC Trusted Publishing** (`--provenance`), and `zap.yml` hardened with `swatinem/rust-cache@v2` + `timeout-minutes: 20`.
>    - ✅ **Mandatory Process**: Added `AGENTS.md` + `.agents/rules/spec-tdd-review.md` (`Spec → TDD (Red → Green → Real E2E) → Local AI Review → Verify & Ship`).
> 3. **Active Branch**: `release/v0.14.0`.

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
