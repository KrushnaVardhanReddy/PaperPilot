# PaperPilot — Development Phases & Executive Dashboard

> **Single Source of Truth for Architecture Milestones & Development Progress**  
> For detailed tasks, specs, and session handoffs, navigate to each modular phase below.  
> Each phase has a clear exit condition — don't move to the next phase until it's met.

---

## 🏛️ Licensing Model (LOCKED)

**Decision: Open Core** — like GitLab, HashiCorp Vault, and Outline.

| Tier | License | What's included |
|---|---|---|
| **Community (Free)** | Apache 2.0 | Core engine, CLI, MCP server, Desktop app, all PDF operations |
| **Enterprise (Paid)** | Commercial | SSO (SAML/OIDC), RBAC, Audit logs, Multi-org, License key management, Group Policy |
| **Cloud (Paid)** | Commercial | Managed hosting, Cloud MCP gateway, Billing, SLA monitoring |

**Rules:**
- Everything in Phases 1–5 is **Apache 2.0** — always free, always open.
- Everything in Phase 6 (Enterprise) and Phase 7 (Cloud) is **Commercial** — gated behind a license key.
- The boundary must never move. Enterprise features must never sneak into the Apache-licensed core.

---

## 🧭 Modular Phases Navigation & Progress Dashboard

| Phase | Scope & Title | Status | Exit Condition / Summary | Detailed Spec File |
|:---:|---|:---:|---|:---:|
| **01** | **Rust Core Engine** | ✅ **100% Done** | 100 pure-Rust operations, zero-panic parser, verified CLI | [phase-01-rust-core.md](file:///home/krushna/Project/PaperPilot/phases/phase-01-rust-core.md) |
| **02** | **MCP Server** | ✅ **100% Done** | 100 MCP tools registered, parameter-aligned, and validated across Waves 1–22 | [phase-02-mcp-server.md](file:///home/krushna/Project/PaperPilot/phases/phase-02-mcp-server.md) |
| **03** | **Desktop + Mobile App** | ✅ **100% Done** | All 100 tools wired with dedicated Svelte 5 UI parameter panels, WDIO desktop E2E suite initialized | [phase-03-desktop-mobile-app.md](phases/phase-03-desktop-mobile-app.md) |

| **04** | **AI Layer & Workflows** | ✅ **100% Done** | Watched folders, declarative `.ppflow` workflows, instant recipes, and `cli_ask` natural language assistant | [phase-04-ai-layer.md](phases/phase-04-ai-layer.md) |
| **05** | **Advanced Intelligence** | ✅ **100% Done** | Neural OCR, on-device SLM, RAG chunking, pattern extraction, and vector semantic search | [phase-05-advanced-intelligence.md](file:///home/krushna/Project/PaperPilot/phases/phase-05-advanced-intelligence.md) |
| **06** | **Enterprise Security** | ✅ **Done** | Air-gapped Ed25519 license validator (Spec 193), tamper-evident SIEM audit logging (Specs 193 & 194); full Enterprise suite in `PaperPilot-Enterprise` | [phase-06-enterprise.md](file:///home/krushna/Project/PaperPilot/phases/phase-06-enterprise.md) |
| **07** | **Managed Cloud Gateway** | ✅ **Done** | Implemented in `PaperPilot-Enterprise` (`packages/edge-gateway`, Cloudflare Edge Workers, rate limiting, D1 metering, Stripe billing) | [phase-07-managed-cloud.md](file:///home/krushna/Project/PaperPilot/phases/phase-07-managed-cloud.md) |
| **08** | **Growth & Security** | ✅ **100% Done** | Multi-scanner audit clean (Semgrep SAST 0 findings, Cargo Audit 0 criticals, Trivy FS clean, dependencies pruned) | [phase-08-growth-platform.md](file:///home/krushna/Project/PaperPilot/phases/phase-08-growth-platform.md) |
| **09** | **Advanced Editing** | ✅ **100% Done** | Form filling, digital signatures, flattening, visual annotations, bates numbering, watermarks | [phase-09-advanced-editing.md](file:///home/krushna/Project/PaperPilot/phases/phase-09-advanced-editing.md) |
| **10** | **WebAssembly (WASM)** | ✅ **100% Done** | Zero-server WASM sandbox, pure-Rust bundle compiled cleanly without `mio`/network bloat | [phase-10-webassembly-wasm.md](file:///home/krushna/Project/PaperPilot/phases/phase-10-webassembly-wasm.md) |
| **11** | **Browser Extensions** | ✅ **Done** | Manifest V3 companion extension (`apps/extension/`, `apps/extension-source.zip`) with in-tab PDF actions | [ROADMAP.md](ROADMAP.md) |
| **12** | **Office Ecosystem** | ✅ **100% Done** | Complete `.docx`, `.xlsx`, `.pptx`, `.md`, `.csv` bidirectional conversions and modernization | [phase-12-future-roadmap-office.md](file:///home/krushna/Project/PaperPilot/phases/phase-12-future-roadmap-office.md) |
| **13** | **Universal Document OS** | 🔮 **Future Vision** | Cross-format conversion matrix and air-gapped document intelligence | [phase-13-universal-document-os.md](file:///home/krushna/Project/PaperPilot/phases/phase-13-universal-document-os.md) |

---

## 🎯 Active Development Focus & Parallel Jules Sprints
- **`v0.11.0`–`v0.11.2` PyPI Releases (COMPLETE)**:
  - Published `usepaperpilot==0.11.1`, `langchain-paperpilot==0.11.1`, `llama-index-readers-paperpilot==0.11.2`, and `haystack-paperpilot==0.11.2`.
- **`v0.12.0` (`a46bd130` — COMPLETE)**:
  - **Pluggable `OcrBackend` Trait** (`specs/187-v012-pluggable-ocr-backend/spec.md`) — ✅ **Implemented** (`OcrsBackend` default, `OcrOperationImpl::with_backend`).
  - **Full PAdES / X.509 Cryptographic Signing & Verification** (`specs/188-v012-pades-x509-signing/spec.md`) — ✅ **Implemented** (`SigningConfig`, `SignatureVerificationResult`, `sign_pdf_bytes`, `verify_signatures`).
  - **XY-Cut Multi-Column & Footnotes, `--pages` / `--split-pages`, and Colab Suite** (`#422`).
  - **`paperpilot-pdf --lib` Test Suite**: 268 passing tests.
- **Phase 6.0: Pre-Enterprise Adoption, Distribution & UX Polish (ACTIVE)**:
  - **Item 1: `@usepaperpilot/mcp` on npm (`npx` runner)**: ✅ `packages/paperpilot-mcp/` created — zero-install one-liner for Claude Desktop, Cursor, and agent configs (`npx -y @usepaperpilot/mcp`).
  - **Item 2: One-Click Sample PDFs in Web Studio**: ✅ Live on `usepaperpilot.com` (`✨ Try with Sample PDF` + `View Sample`, 3 sample PDFs in `apps/web/public/samples/`).
  - **Item 3: Interactive Pre-Download Preview**: Real-time before/after canvas preview for visual operations (Redact, Watermark, Bates Numbering, Rotate).
  - **Item 4: Package Manager Distribution**:
    - Publish core CLI to `crates.io` and enable `cargo binstall paperpilot-cli`.
    - Publish official Homebrew Tap (`brew install usepaperpilot/tap/paperpilot`) & Windows Winget manifest.
  - **Item 5: Automatic In-Memory PDF Healing**: ✅ Robust pre-flight self-repair (`RepairOperation::load_document_resilient`) wired across remaining production `lopdf::Document::load_mem` call sites in `paperpilot-pdf/src/operations/` (`specs/201-self-healing-load-mem/`).
  - **Item 6: Community Launch & Social Proof**: Deliver GitHub README hero split-screen GIF and coordinated technical launch on `r/rust`, `r/selfhosted`, and Hacker News ("Show HN").

- **Phase 6.1 (Tier 1 Developer Onboarding & Distribution)**:
  - **Task 6.1.1 (Spec 161)**: Universal one-line install scripts (`install.sh`, `install.ps1`, Homebrew formula `paperpilot.rb`) — ✅ **MERGED (PR #339)**.
  - **Task 6.1.3 (Spec 162)**: AI framework integration recipes (LangChain `PaperPilotLoader`, LlamaIndex `PaperPilotReader`, Claude/Cursor MCP presets, n8n OCR workflow) — ✅ **MERGED (PR #338)**.
  - **Task 6.1.2 (Spec 160)**: System diagnostics engine (`paperpilot doctor`, `GET /health`, `GET /api/v1/doctor`, Settings UI modal) — ✅ **Merged & Verified**.

- **Phase 6.2 (`paperpilot-py` Python SDK — PyO3 / Maturin — COMPLETE)**:
  - **Done:**
    - PyO3 + `maturin` (`abi3-py39`) crate (`paperpilot-py/`) with 98 `fn` definitions in `src/lib.rs`, `list_tools()`, `run_tool()`, `paperpilot.pyi` type stubs, `penta-scaffold` Python binding hook, `.github/workflows/pypi.yml`, Rust unit tests, and real Python `tmp_path` integration tests.
    - Published to PyPI (`usepaperpilot`, `langchain-paperpilot`, `llama-index-readers-paperpilot`, `haystack-paperpilot`).
    - LangChain / LlamaIndex / FastAPI example recipes & 7 Colab notebooks (`paperpilot-py/examples/`).

- **Phase 6.3 (`v0.11.0` — Mixed Rust/Python Wheel, Release Automation & Web SEO)**:
  - Bundled `paperpilot` (`_paperpilot` + `pipe` + `PaperPilotPDFLoader` / `PaperPilotPDFReader`) into a mixed Rust/Python wheel (`specs/182-v011-python-packaging-and-seo`).
  - Automated `release.yml` (`HOMEBREW_TAP_TOKEN`) and `pypi.yml` (`workflow_dispatch` + tag publish).
  - Added `/tools/<slug>` SEO routes + `apps/web/public/sitemap.xml`.

- **Phase 6.4 (`v0.12.0+` — COMPLETE)**:
  - **P0**: ✅ Bounding-box citations (`bbox` `(page, x, y, w, h)`) in `to_markdown`, `to_tree`, and `extract_tables` — full parity across Core, CLI, MCP, REST, Python, and Desktop UI (Spec 200).
  - **P0**: ✅ Public side-by-side layout & complex-table benchmarks (`paperpilot-py/BENCHMARKS_COMPARISON.md`, `paperpilot-py/benchmarks/`).
  - **P1**: ✅ Cryptographic digital signatures (PAdES / X.509) & programmatic AcroForm read/write in `paperpilot-py` / CLI.
  - **P1**: ✅ Pluggable `OcrBackend` trait in `paperpilot-pdf` (keeping `ocrs` + `rten` as the pure-Rust/WASM default) for `PaperPilot-Enterprise` `oar-ocr` / `oar-ocr-vl` tiers.
  - **P2**: ✅ Async job/webhook callbacks delivered in `PaperPilot-Enterprise` (Spec 030).
  *(Note: Unified multi-format ingestion `document_to_markdown`, `page_chunks`, and `extract_tables`/LaTeX reconstruction are already implemented in `v0.11.0`.)*

- **Phase 6.5 (`v0.13.0` — COMPLETE)**:
  - **Layout & Extraction**:
    - ✅ Cross-page running header/footer frequency pass (digit-normalized `\d+` → `#` across pages) to strip alternating verso/recto headers even with single-space formatting (Spec 195).
    - ✅ Multi-page table stitching (merge tables split across page breaks into one Markdown table, Spec 196).
  - **AI-Agent & Developer Ergonomics**:
    - ✅ Structural PDF diff (Spec 197, consolidated into `compare --mode text`) for section/paragraph-level comparison in CLI and MCP.
    - ✅ PDF/UA accessibility linter (`pdf_ua_lint`, Spec 198) for screen-reader compliance.
  - **Pure-Rust Security**:
    - ✅ Steganographic PDF fingerprinting (`pdf_fingerprint`, Spec 199, 0 external deps) for leak-tracing watermarks.
  - Wired across all interfaces (`penta-scaffold`) and `paperpilot-py`.

- **Phase 6.6 (`v0.14.0+` — Competitive Feature Parity Roadmap — Planned)**:
  - **Visual Interactive Editing (vs Adobe, Foxit, Smallpdf)**:
    - Live click-to-edit text & images on canvas (drag/resize textboxes, images, and signatures).
    - ✅ Interactive pre-download before/after canvas preview for Redact, Watermark, Bates Numbering, and Rotate (Spec 203 — `VisualPreviewCanvas.svelte`).
    - ✅ Visual redaction box drawing directly on rendered pages (Spec 214 — interactive pointer drag in `VisualPreviewCanvas.svelte` with dashed selection outline, corner handles, edge-rounded coordinates, and bidirectional sync with `OperationsView.svelte`).
    - ✅ Draw/type/upload handwritten signature stamp UI with interactive placement (already built in Desktop — `Create & Adopt Signature` modal with Type/Draw/Upload, Full Signature/Initials, Ink Color, and 4 cursive styles).
  - **Document AI & Layout (vs Docling, Marker, Unstructured)**:
    - ✅ Complex table reconstruction (Spec 204 — ragged row normalization, `colspan`/`rowspan` expansion, multi-page header deduplication; accuracy benchmark Cell Exact-Match & F1: `1.0000`).
    - ✅ Coordinate-based `(x, y)` span table detector (Spec 207 — `table_coords.rs` using `extract_spans`; resolves all Issue #428 cases: borderless Table 4 on `2201.09044` p9, distinct tight bboxes for stacked Tables 5 & 6 on p10, multi-page `9-10`, and model-names header + `AvgRank` row on `2109.15103` p7; 305/305 `paperpilot-pdf --lib` tests passing).
    - ✅ Formula / math equation OCR to LaTeX for academic PDFs (Spec 209 — pure-Rust `math_latex.rs` using `extract_spans`; detects display & inline equations, Greek/math symbols, `\sqrt{...}`, subscripts/superscripts, and equation numbers; verified on *Attention Is All You Need* `1706.03762.pdf`, `2201.09044.pdf`, and `2109.15103.pdf`).
    - ✅ Figure / chart / diagram caption pairing and structured extraction (Spec 212 — pure-Rust `figure_captions.rs` using `extract_spans` + `lopdf` XObject bboxes; verified on *Attention Is All You Need* `1706.03762.pdf`, `2201.09044.pdf`, and `2109.15103.pdf`).
    - Improved multilingual & skewed/noisy scan OCR (open-core default vs `oar-ocr` / `oar-ocr-vl` in Enterprise).
  - **Forms & Collaboration (vs Acrobat, PDFgear, Foxit)**:
    - Visual drag-and-drop PDF form builder (text, checkbox, radio, dropdown, signature fields).
    - Rich in-page annotations & markup UX (sticky notes, freehand ink, arrows/shapes, highlight/underline/strikethrough).
    - Annotation comment threads (reply, resolve, filter).
  - **Standards & Prepress (vs Acrobat Pro, Ghostscript, veraPDF)**:
    - Full PDF/A-2b / PDF/A-3b & PDF/X conversion + validation (CMYK/ICC color profiles, font embedding repair).
    - Interactive PDF/UA tag-tree editing / auto-tagging remediation (building on `pdf_ua_lint`).
  - **Ecosystem & Distribution (vs Stirling-PDF, PyMuPDF, MarkItDown)**:
    - One-command package managers (`brew install`, `winget`, `crates.io` / `cargo binstall`, `npx @usepaperpilot/mcp` on npm).
    - ✅ Rich Web Studio sample gallery (Spec 202 — Document, Invoice / Memo, Fillable Form pills in `DropZone.svelte`).

- **Phase 6.7 (`v0.15.0` — RAG Power-Ups, Multi-Box Redaction & Distribution — Planned)**:
  - **Page-Aware `extract_math` & `extract_figures`**: Wire existing `math_latex::extract_equations_bytes(..., pages)` through `multiformat.rs`/CLI/MCP/Python, add `pages: Option<&[u32]>` to `figure_captions::extract_figure_captions_bytes`, and lift the `pages`/`split_pages` mutual-exclusion guard.
  - **Lightweight `to_tree` Counts**: Add optional `equation_count`, `table_count`, and `figure_count` per tree node so agents can target rich pages without bloating token estimates.
  - **Integration Wrapper Parity**: Forward `include_bbox`, `extract_math`, and `extract_figures` in `langchain-paperpilot`, `llama-index-readers-paperpilot`, and `haystack-paperpilot`.
  - **Multi-Box Redaction**: Extend `VisualPreviewCanvas.svelte` to draw, select, and delete multiple redaction boxes per image/page.
  - **PII Redaction Summary & Disclaimer**: Add a short "what was found and removed" summary (categories detected + counts) alongside a plain note that unusual formats can be missed so a quick visual check is still worthwhile (Discussion #411).
  - **Distribution**: Publish `paperpilot-cli` to `crates.io` / `cargo binstall` and add a Windows `winget` manifest.
  - **Security & Dependency Upgrades**: Dedicated PRs for `pyo3 0.24 → 0.29` (`paperpilot-py`) and `rsa 0.9.10 → 0.10` (`paperpilot-pdf` signing); monitor upstream `zip 9.x` (`docx-rs`, `office_oxide`, `rust_xlsxwriter`) and `libsql` (`rustls 0.22.4` / `h2 0.3.27`).
  - **Multi-Page Book Running-Header Polish**: Strip surviving verso/recto running book titles and chapter headers found across the 10 new Postext books (`hongloumeng.pdf`, `kokoro.pdf`, `paradise-lost.pdf`, `postext.pdf`, `bioquimica-feduchi.pdf`). Root cause: `detect_repeating_margin_headers_footers` already detects them, but `is_edge_candidate` misses them when another element (e.g., folio) sits closer to the edge—needs `(pattern, y_bucket)` matching in `xycut.rs`.
  - **Competitor Gap Closure (`COMPETITORS.md`)**:
    - **Scanned-PDF OCR Fallback**: Optional ONNX/pure-Rust OCR fallback for image-only PDFs and handwriting.
    - **Public Accuracy & Speed Benchmarks (`v0.16.0` / Spec 224)**: Reproducible precision/recall/speed suite vs Docling, Marker, PyMuPDF4LLM, and Unstructured.
    - **Schema-Guided JSON Extraction & Chart Understanding**: Direct JSON-schema `extract` API and chart/graph interpretation.

- **Phase 6.8 (`v0.16.0` — COMPLETE)**:
  - ✅ **Mixed-Language / Multi-Script OCR**: Multi-language / mixed-script OCR support in `OcrsBackend` (on-demand script-specific / multilingual recognition models for documents mixing English headings with regional scripts, Discussion #411).
  - ✅ **Scanned-PDF OCR Fallback**: Pure-Rust OCR fallback for image-only / scanned PDFs.
  - ✅ **Public Accuracy & Speed Benchmarks (`v0.16.0` / Spec 224)**: Reproducible precision/recall/speed suite vs Docling, Marker, PyMuPDF4LLM, and Unstructured.

For session handoff, checklist, and developer guides, see [`HANDOFF.md`](file:///home/krushna/Project/PaperPilot/HANDOFF.md).

