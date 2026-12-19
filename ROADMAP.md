# PaperPilot Master Roadmap & Comprehensive Task Tracker

> **Architecture Mandate:** 100% Pure-Rust engine, Zero-Python/Zero-C++ runtime, Penta-Interface Parity (Core Engine ➔ CLI ➔ MCP Server ➔ REST Gateway ➔ WASM/Edge).

## Current Status & Milestones Update — December 2026 (`v0.11.0` & `v0.12.0`)

- **`v0.11.0` (Completed)**:
  - **Unified Multi-Format Ingestion**: Full pure-Rust ingestion for **PDF, DOCX, PPTX, XLSX, HTML, EPUB, CSV, JSON, MD, TXT, XML, and Images**.
  - **LaTeX Math & Complex Table Reconstruction**: High-accuracy math formula extraction and complex multi-span table reconstruction in Markdown output.
  - **Streaming (`page_chunks=True`)**: Memory-efficient per-page chunked streaming for large documents.
  - **AcroForm Read/Write & Structural Signature Inspection**: Interactive form field reading/writing and structural ByteRange signature inspection (detached CMS / PKCS#7 X.509 cryptographic signing and signature verification added in `v0.12.0`).
  - **`document_to_markdown` Alias & Penta-Interface Parity**: Unified `document_to_markdown` alias across **Python SDK, CLI, REST Gateway, MCP Server, and Desktop UI**.
  - **AI Framework Integrations & Packages**: LangChain `BaseLoader` + `PaperPilotDirectoryLoader`, standalone `langchain-paperpilot`, `llama-index-readers-paperpilot`, and `haystack-paperpilot` packages.
  - **Interactive WASM Blog & Colab Notebooks**: Live browser-based WASM demo and interactive Google Colab notebooks.
  - **Vectorless Tree-Traversal RAG (`to_tree`)**: Deterministic, zero-LLM-token hierarchical bookmark/heading/page-range tree index for MCP agents and long-document RAG (inspired by PageIndex), with full Penta-Interface Parity (Core Engine ➔ CLI ➔ MCP Server ➔ REST Gateway ➔ Python SDK / WASM). See [`specs/183-v012-vectorless-tree-rag/`](specs/183-v012-vectorless-tree-rag/spec.md).
- **`v0.12.0` (Planned)**:
  - **Multi-Format RAG & Enterprise Expansion**: Continued enterprise governance, async job orchestration, and cross-format RAG enhancements (see [`specs/183-v012-multiformat-rag-and-enterprise/spec.md`](specs/183-v012-multiformat-rag-and-enterprise/spec.md)).
  - **Bounding-Box Citations (`bbox`) in Community**: Return `(page, x, y, w, h)` coordinates in `to_markdown`, `to_tree`, and `extract_tables` so AI/RAG apps can highlight exact source citations.
  - **Public Accuracy Benchmarks**: Publish layout, reading-order, and complex-table accuracy benchmarks alongside `BENCHMARKS.md` speed numbers to drive developer adoption.
  - **Multi-Column Reading Order (XY-Cut) & Footnote Separation**: Reorder multi-column PDF layouts (e.g., academic papers, legal filings) using spatial XY-cut column detection and separate page-bottom footnotes from the main body stream in `to_markdown` / `document_to_markdown`.
  - **Pluggable `OcrBackend` Trait (Implemented)**: Extracted `OcrBackend` trait in `paperpilot-pdf` with `OcrsBackend` (`ocrs` + `rten`) as the zero-C++/WASM-safe default and `OcrOperationImpl::with_backend`, enabling `PaperPilot-Enterprise` and custom callers to inject higher-accuracy backends (`oar-ocr`, `oar-ocr-vl`) without duplicating PDF rendering or coordinate-mapping logic.
  - **Full PAdES / X.509 Cryptographic Signing & Verification (Implemented)**: Added `SigningConfig`, `SignatureVerificationResult`, `sign_pdf_bytes`, and `verify_signatures` for pure-Rust PKCS#7/CMS PAdES signing and X.509 certificate verification.

## Current Status & Milestones Update — November 2026

- **Core Engine & Penta-Interface Parity (Phases 1–5, 8–10, 12)**: ✅ **100% Complete**. All 100 pure-Rust tools are implemented, validated with zero-mock tests across all 5 surfaces (Core Engine, CLI, MCP Server, REST Gateway, Desktop UI).
- **Spec 170 (Native Image Intelligence & Animated Showcase GIF Engine)**: ✅ **100% Complete**. 8 new pure-Rust tools (`pdf_to_gif`, `showcase_gif`, `images_to_gif`, `img_deskew`, `img_crop_to_content`, `img_redact`, `img_optimize_for_llm`, `img_convert`) with zero external runtime dependencies.
- **Spec 171 (Glama TDQS Grade A+ Enhancement)**: ✅ **100% Complete**. Hardened MCP JSON schemas with strict `"additionalProperties": false`, 4-section documentation standards per tool, and negative usage constraints in `paperpilot-mcp/src/server.rs`.
- **WASM Engine & Web Studio Catalog Expansion**: ✅ **Complete**. 54 browser-safe operations supported in `paperpilot-wasm`, full UI bindings in `apps/web`.
- **REST Gateway Semantic Route Aliasing**: ✅ **Complete**. Primary semantic routes (`/api/v1/image/*`, `/api/v1/office/*`) active alongside backwards-compatible `/api/v1/pdf/*` legacy aliases.
- **Phase 0 Real Desktop E2E (@wdio/tauri-service)**: ✅ **Verified**. WebdriverIO suite with `tauri-driver` and WebKitGTK initialized and verified with passing smoke test.
- **Penta-Scaffold v2**: ✅ **Upgraded**. Single command scaffolds Core, CLI, MCP, WASM, Desktop UI wiring, WDIO Desktop E2E test, Documentation, and OpenAPI spec.
- **Documentation Milestone & Versioning**: ✅ **Updated**. 100 tools indexed in Astro / Starlight handbook with `v0.8.2 (Current Release)` default, version switching dropdown (`v0.8.2`, `v0.8.1`, `v0.8.0`, `v0.7.0`, `v0.6.0`, `v0.5.0`), and dynamic sidebar / tool index version filtering with direct-visit compatibility guards.
- **Distribution & Packages (v0.8.2)**:
  - Official GitHub Release `v0.8.2` tagged and binaries published for Linux, macOS, Windows, Android APK, and WASM.
  - `@usepaperpilot/mcp@0.8.2` published to npmjs.com.

---

## 🎯 Global Architecture & Wave Dependency Flow

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ WAVE 1: FOUNDATIONS & GENERATORS                                            │
│ • 5.9.79: Pure-Rust Tool Scaffolding Generator (`penta-scaffold`)           │
│ • 5.9.78: Universal Remote PDF URL Ingestion                                │
│ • 5.9.58: Pure-Rust Spatial Table Extraction (Stage 2 - Merged ✅)          │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ WAVE 2: CORE DOCUMENT OPERATIONS SPRINT (Parity with Acrobat Pro & Stirling)│
│ • 5.9.61: Digital Signature Verification Engine (`pdf_validate_signatures`) │
│ • 5.9.62: Accessibility & PDF/UA Compliance (`pdf_validate_accessibility`)  │
│ • 5.9.63: Semantic Legal Diffing (`pdf_compare_semantic`)                   │
│ • 5.9.66: Multi-Page Image Exporter (`pdf_to_images`)                       │
│ • 5.3.1:  Booklet Imposition (`pdf_booklet`)                                │
│ • 5.3.2:  Multi-Page N-Up Layout (`pdf_nup`)                                │
│ • 5.3.3:  Page Dimension Scaling (`pdf_scale_pages`)                        │
│ • 5.3.4:  Logo Watermark Stamping at Exact Coordinates (`pdf_stamp`)        │
│ • 5.3.8:  Overlay / Underlay Letterhead (`pdf_overlay_underlay`)            │
│ • 5.3.11: PDF to Single Continuous Canvas (`pdf_stitch_canvas`)              │
│ • 5.3.12: Embedded Portfolios & Attachments (`pdf_attachments`)             │
│ • 5.3.13: Strip Certificate Signatures (`pdf_remove_signatures`)            │
│ • 5.3.14: RFC 3161 TSA Cryptographic Timestamps (`pdf_timestamp`)           │
│ • 5.4.5:  PDF User/Owner Permission Flags (`pdf_change_permissions`)        │
│ • 5.4.7:  Scanned Dual-Page Book Center Spine Split                         │
│ • 5.4.8:  Comic Book Archive Conversion (`pdf_to_cbz` / `cbz_to_pdf`)       │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ WAVE 3: AI DOCUMENT PARSING & ZERO-PYTHON RAG ENGINE (Phase 5.8 & 5.2)       │
│ • 5.8.1 / 5.2.2: Layout-Aware Structured Markdown Extractor                 │
│ • 5.8.3 / 5.2.3: Layout-Aware Semantic Chunker (`pdf_chunk_rag`)            │
│ • 5.8.4: Heuristic Key-Value & Form Entity Extractor (`pdf_extract_kv`)     │
│ • 5.8.5 / 5.2.1: Local Embedded Vector Indexing (`candle`/`rten` nano)      │
│ • 5.8.6: Zero-Dependency Python Wheel (`paperpilot-py` via PyO3)            │
│ • 5.2.6: Single-Document Contextual Grounded Q&A                            │
│ • 5.2.7: Multi-Document Synthesis & Comparison                              │
│ • 5.2.8: Layout-Preserving Document Translation Block Replacer              │
│ • 5.2.9: Memory-Mapped Streaming (`memmap2`) for 1000+ Page Documents      │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ WAVE 4: OCR & SCAN INTELLIGENCE (Phase 5.1 & 5.4)                            │
│ • 5.1.3: Page-Level OCR Pipeline (Render ➔ Detect ➔ Embed Text Layer)       │
│ • 5.1.4: Per-Page OCR Progress Telemetry Events                             │
│ • 5.1.8: Multi-Language OCR Model Selection                                 │
│ • 5.4.1: Content-Based Automated Document Renaming (Invoices/Dates)          │
│ • 5.4.2: Emulated Scanner Skew & Grain Filter (Photocopy Effect)            │
│ • 5.4.6: High-Contrast Scan Cleanup & Thresholding                          │
│ • 5.4.10: Flatbed Scanner Multi-Photo Segmentation                          │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ WAVE 5: CLOUDFLARE EDGE & HYBRID CLOUD ORCHESTRATION (Phase 5.7 & 5.5)       │
│ • 5.7.4: Cloudflare Workers Edge Microservice                               │
│ • 5.5.3: Remote Streamable MCP Server over SSE (`/mcp/sse`)                 │
│ • 5.7.3: In-Browser Web Worker Threading (`wasm-bindgen-rayon`)             │
│ • 5.7.5: Ephemeral Kubernetes Sandbox Worker for Massive Batch Jobs         │
│ • 5.7.6: Smart Hybrid Dispatch Router (Edge WASM ↔ K8s)                     │
│ • 5.7.7: Zero-Knowledge Audit & In-Memory Cryptographic Purge Proof         │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ WAVE 6: RESILIENT WORKFLOWS & HEADLESS AUTOMATION (Phase 5.5 & 5.9)          │
│ • 5.9.64: Declarative Multi-Step Document Workflow Runner                   │
│ • 5.9.65: Resilient Batch Directory Processor with Retry & Error Reports    │
│ • 5.5.1:  CLI Headless Pipeline Runner (`paperpilot pipeline run`)          │
│ • 5.5.4:  Chained Pipeline MCP Tool (`pdf_run_pipeline`)                    │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ WAVE 7: ENTERPRISE B2B GOVERNANCE & SECURITY (Phase 6)                       │
│ • 5.9.76 / 6.3.1–6.3.4: SIEM Compliance & Tamper-Evident Audit Logging      │
│ • 5.9.77 / 6.5.2: Air-Gapped Ed25519 Cryptographic License Key Validator    │
│ • 6.1.1–6.1.3: Multi-Tenant Org Boundaries & Enterprise RBAC                │
│ • 6.1.4: SSO — SAML 2.0 (Okta, Azure AD, PingIdentity)                      │
│ • 6.1.5: SSO — OIDC (Google Workspace, Microsoft Entra)                     │
│ • 6.1.6: Automated SCIM User Provisioning & Deprovisioning                  │
│ • 6.2.1–6.2.5: Enterprise AI Policies, Retention, and Central Config       │
│ • 6.4.1–6.4.5: Production Docker, K8s Manifests, Zero-Downtime Migrations   │
│ • 6.6.1: Pure Offline Argon2id Memory-Hard Anti-Brute-Force Encryption      │
│ • 6.6.2–6.6.5: Decoy Honeypots, Progressive Lockout, and SIEM Alert Webhooks│
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ WAVE 8: ADOBE ACROBAT PRO INLINE TYPOGRAPHY EDITOR (Phase 5.6)               │
│ • 5.6.1: Text Block & Paragraph Boundary Detection                          │
│ • 5.6.2: In-Place Text Typo Editing & Content Stream Rewriting              │
│ • 5.6.3: Font Metric Matching & Kerning Synthesis                           │
│ • 5.6.4: Object-Level Image & Shape Direct Transformation                    │
│ • 5.6.5: Print Preflight & PDF/X Compliance Verifier                        │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ WAVE 9: ADVANCED DOCUMENT SDK PARITY (Apryse / PDFTron Gap - Phase 6.7)     │
│ • 6.7.1: Interactive AcroForms & XFA Dynamic Form Engine                     │
│ • 6.7.2: Collaborative SVG Freehand Annotation, Stylus Ink, & XFDF Sync     │
│ • 6.7.3: Certified Cryptographic Signatures (PAdES / PKCS#7 / LTV)          │
│ • 6.7.4: Guaranteed Zero-Leak Vector Glyph Redaction Engine                 │
│ • 6.7.6: 2D CAD & BIM Blueprint Vector Viewer (`.dxf` / `.dwg` via Skia)    │
└──────────────────────────────────────┬──────────────────────────────────────┘
                                       │
                                       ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ WAVE 10: UNIVERSAL DOCUMENT OPERATING SYSTEM (Phase 10)                      │
│ • 10.1: Universal Document Abstract Syntax Tree (`DocAST`)                  │
│ • 10.2: Any-to-Any Format Conversion Matrix (PDF ⇄ DOCX ⇄ XLSX ⇄ HTML ⇄ MD) │
│ • 10.3: Native Non-PDF Hygiene (`docx_strip_tracking`, `xlsx_deduplicate`)  │
│ • 10.4: Multi-Format Penta-Interface Parity                                  │
│ • 10.5: Universal AI Document Gateway                                       │
│ • 10.6: Enterprise Universal Document Studio UI                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 📋 Comprehensive Section-by-Section Task Index

### 1. In-Flight Tasks (Active Jules Sessions)
| Task # | Feature Name | Spec / Crate | Jules Session ID / Status |
|---|---|---|---|
| **5.9.95** | Open-WebUI / Tika-Compatible PDF Ingestion Adapter | Spec 126 / `paperpilot-gateway` | ✅ Implemented and verified locally (unmerged) on `feat/open-webui-tika-adapter`; 5 core + 21 gateway tests passed ([report](reports/TIKA_INGESTION_ADAPTER_REPORT.md), [integration guide](docs/integrations/open_webui.md)) |
| **5.9.61** | Digital Signature Verification Engine (`pdf_validate_signatures`) | Spec 095 / `pdf_validate_signatures.rs` | ✅ Merged to `main` (PR #238, commit `a6e68c6`) |
| **5.3.1**  | Booklet Imposition Engine (`pdf_booklet`) | Spec 096 / `pdf_booklet.rs` | ✅ Completed (10/10 Penta E2E tests passing) |
| **5.3.2**  | Multi-Page N-Up Imposition Engine (`pdf_nup`) | Spec 097 / `pdf_nup.rs` & `apps/desktop` | ✅ Merged to `main` (PR #241; see `PHASES.md`) |
| **5.9.80** | Penta-Scaffold UI Automation & Universal Audit Report Visualizer | Spec 100 / `generator.rs` & `apps/desktop` | ✅ Completed (PR #240) |
| **5.9.79** | Pure-Rust Tool Scaffolding Generator (`penta-scaffold`) | Spec 094 / `tools/penta-scaffold` | ✅ Merged to `main` (commit `5fd9155`) |

---

### 2. High-Priority Operations Sprint (Wave 2)
*Blocked only by `5.9.79` (`penta-scaffold` generates all boilerplate across all 5 surfaces).*

| Task # | Feature Name | Core Functionality | Impact / Market Need |
|---|---|---|---|
| **5.9.61** | `pdf_validate_signatures` | PKCS#7 / CMS cryptographic signature & cert chain check | ✅ Completed (PR #238) |
| **5.3.1**  | `pdf_booklet` | 2-sided booklet signature imposition | ✅ Completed (10/10 Penta E2E tests; see `PHASES.md`) |
| **5.3.2**  | `pdf_nup` | Multi-page layout (2, 4, 9, 16 pages per sheet) | ✅ Merged (PR #241) |
| **5.3.3**  | `pdf_scale_pages` | Dimensional scaling (A4 $\leftrightarrow$ Letter) with aspect preservation | ✅ Completed (PR #243) |
| **5.3.13** | `pdf_remove_signatures`| Strip `/ByteRange` signature dictionaries for editing | Spec 099 Ready |
| **5.3.4** | `pdf_stamp` | Coordinate-exact logo/image placement | Corporate Invoicing & Branding |
| **5.3.8** | `pdf_overlay_underlay` | Digital letterhead & background stamping | Letterhead & Stationary |
| **5.3.10** | `pdf_auto_rotate` | Heuristic font baseline + OCR automatic page uprighting | Scanned Document Intake |
| **5.3.11** | `pdf_stitch_canvas` | Continuous single-canvas stitch for receipts/blueprints | Architecture & Invoicing |
| **5.3.12** | `pdf_attachments` | Inspect, extract, or embed PDF Portfolio attachments | Legal & Case Files |
| **5.3.13** | `pdf_remove_signatures`| Strip `/ByteRange` signature dictionaries for editing | Document Re-authoring |
| **5.3.14** | `pdf_timestamp` | RFC 3161 TSA cryptographic timestamp stamping | Non-repudiation Auditing |
| **5.4.7** | `pdf_split_scanned_book`| Detect center spine and split dual-page scans to single pages | Book Archival & Libraries |
| **5.4.8** | `pdf_comic_archive` | Convert PDF $\leftrightarrow$ CBR/CBZ preserving sequence | Digital Media & Publishing |
| **5.3.9A** | `pdf_compare_redline` | Exportable Redline Audit Report (`.pdf` / `.json`) with change metrics | Legal Contract Revisions |
| **5.3.9B** | `doc_compare_cross` | Cross-Format Diff (`PDF ⇄ DOCX`) comparing PDF against Word directly | Publishing & Legal Drafting |
| **5.3.22** | `docx_to_pdf` | Pure-Rust Word `.docx` to styled paged PDF document converter | Office Document Ingestion |
| **5.3.23** | `epub_to_pdf` | Pure-Rust `.epub` eBook container unpacker & reflow PDF printer | Digital Reading & Archival |
| **5.3.24** | `pdf_merge_alternate` | Interleave alternating odd/even pages from dual documents | Scanner Batch Collation |
| **5.3.25** | `pdf_split_by_outline`| Traverse `/Outlines` and split PDF by chapter bookmarks | Document De-bundling |
| **5.3.26** | `pdf_posterize` | Tile large sheets (A0-A2) across grid of standard A4/Letter pages | Large-Format Print Tiling |

---

### 3. AI Document Parsing & LLM/RAG Extraction Engine (Phase 5.8 & 5.2)
*Captures the AI Engineering and RAG ingestion pipeline market with zero Python dependencies.*

| Task # | Feature Name | Core Functionality | Impact / Market Need |
|---|---|---|---|
| **5.8.1 / 5.2.2**| Structured Markdown Extractor | Preserves reading order, `# H1`, `## H2`, tables, and math (< 10ms/page) | Replaces Marker & Docling |
| **5.8.3 / 5.2.3**| Layout-Aware Semantic Chunker | Chunk by natural semantic boundaries with token counts | Pinecone, Qdrant, Chroma RAG |
| **5.8.4** | Key-Value & Form Extractor | Heuristic invoice, receipt, and tax form data extraction | Financial & ERP Automation |
| **5.8.5 / 5.2.1**| Local Embedded Vector Engine | Microsecond in-memory vector index via `candle`/`rten` nano | 100% Offline Semantic Search |
| **5.8.6** | Python SDK (`paperpilot-py`) | ✅ **Phase 1, 2 & 3 Complete** — Pure-Rust PyO3 wheel, `*_bytes` in-memory RAG/FastAPI API, `rotate`/`watermark`, `.pyi` stubs, `list_tools()`/`run_tool()`, `penta-scaffold` Python hooks, & PyPI CI/CD | Capture Python AI Engineers |
| **5.2.6** | Single-Document Grounded Q&A | In-memory Q&A with exact page/coordinate citations | Document Assistants |
| **5.2.7** | Multi-Document Synthesis | Compare terms across 2–50 documents simultaneously | Enterprise Legal Due Diligence |
| **5.2.8** | Layout-Preserving Translation | In-place text block translation preserving typography | Global Enterprise Publishing |
| **5.2.9** | Memory-Mapped Streaming (`memmap2`)| Instant opening and multi-core Rayon processing of 1,000+ pages | High-Volume Government Docs |

---

### 4. OCR & Scan Intelligence (Phase 5.1 & 5.4)
*Complete scanned paper document pipeline.*

| Task # | Feature Name | Core Functionality | Impact / Market Need |
|---|---|---|---|
| **5.1.3** | Page-Level OCR Pipeline | Render page $\to$ OCR text recognition $\to$ embed invisible text layer | Searchable Scans |
| **5.1.4** | OCR Progress Telemetry | Per-page progress events over SSE / Tauri channels | UI Loading Bars |
| **5.1.8** | Multi-Language Selection | Support for European, CJK, and Arabic model packs | International Users |
| **5.4.1** | Content Auto-Rename | Rename files based on extracted invoice numbers/dates | Accounting File Automation |
| **5.4.2** | Fake Scanner Effect | Subtle skew, grain, and contrast filter for digital PDFs | Bureaucracy Emulation |
| **5.4.6** | Clean Scanned Documents | Contrast enhancement, thresholding, and deskewing | Pre-OCR Optimization |
| **5.4.10** | Scanned Photo Segmentation | Flatbed CV segmentation to separate multiple photos into files | Archival Photo Digitization |

---

### 5. Cloudflare Edge & Hybrid Cloud Orchestration (Phase 5.7 & 5.5)
*Low-cost serverless execution at 300+ edge locations.*

| Task # | Feature Name | Core Functionality | Impact / Market Need |
|---|---|---|---|
| **5.7.4** | Cloudflare Workers Edge Microservice | Memory-only edge processing via `paperpilot-wasm` ($0.005/run) with Bearer token / Cloudflare Access auth guard | Infinite Serverless Scale |
| **5.5.3** | Streamable Remote MCP over SSE | Expose MCP tools over `/mcp/sse` for remote AI agents | Zero-Setup Agent Tools |
| **5.7.3** | In-Browser Web Worker Threading | Multi-threaded client WASM via `wasm-bindgen-rayon` | Fast Browser Operations |
| **5.7.5** | Ephemeral Kubernetes Sandbox Worker | On-demand K8s Pods with RAM-only disks for massive 1GB+ files | Heavy Enterprise Workloads |
| **5.7.6** | Smart Hybrid Dispatch Router | Auto-routes light tasks to Edge and heavy tasks to K8s | Cost & Performance Optimizer |
| **5.7.7** | Zero-Knowledge Cryptographic Proof | Verified assurance that zero bytes touch disk and RAM is purged | HIPAA & Defense Compliance |

---

### 6. Resilient Workflows & Headless Automation (Phase 5.5 & 5.9)
*Chain multi-step pipelines without disk overhead.*

| Task # | Feature Name | Core Functionality | Impact / Market Need |
|---|---|---|---|
| **5.9.64** | Multi-Step Declarative Workflow Runner | Chain tools in-memory (`deskew ➔ sanitize ➔ compress ➔ watermark`) | Zero Disk IO Overhead |
| **5.9.65** | Resilient Batch Directory Processor | Multi-worker directory engine with retries & `failure_report.json` | High-Volume Ingestion |
| **5.5.1** | CLI Headless Pipeline Runner | `paperpilot pipeline run recipe.json` | CI/CD & Cron Automation |
| **5.5.4** | Chained Pipeline MCP Tool | Trigger multi-step recipes from AI agents in a single RPC call | Autonomous AI Workflows |

---

### 7. Enterprise B2B Governance, Security & Deployment (Phase 6)
*Mandatory prerequisites for selling enterprise licenses and defense deployments.*

| Task # | Feature Name | Core Functionality | Impact / Market Need |
|---|---|---|---|
| **5.9.76 / 6.3.1–4**| SIEM Compliance & Audit Logging | Immutable JSON audit logs streaming to Splunk, Datadog, Syslog | SOC2, ISO27001, HIPAA |
| **5.9.77 / 6.5.2**| Air-Gapped Ed25519 License Validator | Offline cryptographically signed `license.key` validation | SCIF / Defense / Air-Gap |
| **6.1.1–6.1.3** | Multi-Tenant Org & RBAC | Data isolation boundaries and role-based permission checks | Enterprise Multi-Tenancy |
| **6.1.4** | SSO — SAML 2.0 | Okta, Azure AD, PingIdentity enterprise SAML login | Corporate IT Standard |
| **6.1.5** | SSO — OIDC | Google Workspace, Microsoft Entra OIDC login | Modern Cloud Identity |
| **6.1.6** | SCIM Automated User Provisioning | Real-time employee lifecycle sync from Okta / IdP | IT Automation |
| **6.2.1–6.2.5** | AI & Retention Policies | Local-only processing policies and automated deletion schedules | Corporate Compliance |
| **6.4.1–6.4.5** | Production Docker & K8s Manifests | Official Helm charts, zero-downtime database migrations | DevOps & Self-Hosting |
| **6.6.1** | Offline Argon2id Memory-Burn Encryption| 1–2 GB RAM + 2s compute per guess to defeat GPU brute-forcing | Military-Grade Document Security |
| **6.6.2–6.6.5** | Decoy Honeypots & Lockouts | Coercion decoy passcodes and progressive delay penalties | Physical Anti-Tamper Security |
| **6.6.6** | Steganographic PDF Fingerprinting (`pdf_fingerprint`) | Invisible zero-width unicode & micro-metadata watermarks to trace source of leaked confidential documents | Document Leak Forensics |
| **5.3.18** | Invert PDF Colors & Dark Mode (`pdf_invert_colors`) | Pure-Rust vector stream color inversion for night reading/e-readers preserving text selection | Accessibility & Reading Comfort |
| **6.8.1** *(Enterprise)* | Async Job Queue & HTTP Callbacks | Per-request `callback_url` with HMAC-SHA256 signatures for long-running batch OCR & conversions | Cloudflare/Nginx Timeout Prevention |
| **6.8.2** *(Enterprise)* | Outbound Webhook Event Dispatcher | Permanent webhook subscriptions (`diff.completed`, `ocr.finished`, `signature.verified`) with retry & exponential backoff | Slack, SIEM & CRM Integrations |
| **6.8.3** *(Enterprise)* | Turso / libSQL Embedded Database | Embedded local-first libSQL file in `get_app_data_root()` with optional edge cloud sync for audit trails and jobs | Enterprise Local & Hybrid Storage |

---

### 8. Inline Typography & In-Place Content Editor (Phase 5.6)
*Acrobat Pro inline document authoring parity.*

| Task # | Feature Name | Core Functionality | Impact / Market Need |
|---|---|---|---|
| **5.6.1** | Text Block & Paragraph Detection | Segment raw `BT...ET` operator streams into paragraphs | Inline Click-to-Edit |
| **5.6.2** | In-Place Text Editing & Stream Rewrite | Click existing text, edit typos, and rewrite content streams | Typo Fixes Without Re-export |
| **5.6.3** | Font Metric Matching & Synthesis | Analyze embedded font descriptors to match metrics and kerning | Seamless Font Replacement |
| **5.6.4** | Object-Level Image & Shape Transform | Move, resize, replace, or delete existing images on canvas | Visual Layout Corrections |
| **5.6.5** | Print Preflight & PDF/X Verification | Verify CMYK profiles, embedded fonts, image DPI (>300 DPI) | Commercial Print Prep |

---

### 9. Advanced Document SDK Parity (Phase 6.7 - Apryse / PDFTron Gap)
*Closes the competitive moat against heavy enterprise document SDKs.*

| Task # | Feature Name | Core Functionality | Impact / Market Need |
|---|---|---|---|
| **6.7.1** | Interactive AcroForms & XFA Engine | In-browser dynamic form rendering, calculation, and serialization | Government & Insurance Forms |
| **6.7.2** | Collaborative SVG & Stylus Annotations | Stylus pressure ink, sticky notes, and XFDF XML synchronization | Real-Time Contract Review |
| **6.7.3** | Certified Signatures (PAdES / LTV) | X.509 Adobe-compliant ByteRange digital signing with LTV | Legal Non-Repudiation |
| **6.7.4** | Vector Glyph Redaction Engine | Guaranteed complete removal of intersected glyphs from streams | Zero-Leak National Security |
| **6.7.6** | 2D CAD & BIM Blueprint Vector Viewer | Pure-Rust `.dxf` / `.dwg` layer rendering via `tiny-skia` | Architecture & Engineering |

---

### 10. Universal Document Operating System (Phase 10)
*Expands PaperPilot beyond PDF to a cross-format document manipulation platform.*

| Task # | Feature Name | Core Functionality | Impact / Market Need |
|---|---|---|---|
| **10.1** | Universal Document AST (`DocAST`) | Unified DOM for spans, layout, tables, vectors, and media | Single Cross-Format Kernel |
| **10.2** | Any-to-Any Format Conversion Matrix | Pure-Rust `DOCX ⇄ MD ⇄ HTML ⇄ PDF ⇄ EPUB ⇄ XLSX ⇄ CSV` | Universal Document Converter |
| **10.3** | Native Non-PDF Hygiene | `docx_strip_tracking`, `xlsx_deduplicate`, `markdown_lint` | Office File Sanitization |
| **10.4** | Multi-Format Penta-Interface Parity | Expose all document formats over CLI, MCP, REST, and Edge | Universal API & AI Gateway |
| **10.5** | Universal AI Document Gateway | Multimodal asset extraction & normalization for LLM agents | Default AI Document Engine |
| **10.6** | Enterprise Universal Studio UI | Side-by-side preview, edit, annotate, split, and merge any format | Next-Gen Office Workstation |

---

### 11. Browser Extensions & Web Integrations (Phase 11 - Spec 164)
*Brings PaperPilot's document engine directly into browser tabs with zero friction.*

| Task # | Feature Name | Core Functionality | Impact / Market Need | Status |
|---|---|---|---|:---:|
| **11.1** | PaperPilot Browser Extension (MV3) | Manifest V3 companion extension (Chrome/Edge/Firefox) with context menu & toolbar actions for in-tab PDFs (arXiv, invoices, web articles). Native Messaging / local REST bridge to PaperPilot daemon for instant sign, OCR, summarize, convert, and redact. | Zero-Friction User Acquisition & In-Tab Workflows | ✅ Complete & Packaged (AMO Submitted) |
| **11.2** | Web Clean-Article to PDF/A Exporter | One-click web page to sanitized PDF/A or clean Markdown export. Strips ads, generates table of contents, and embeds metadata. | Research & Archival Capture | ✅ Implemented |
| **11.3** | In-Browser Client WASM Toolkit | Lightweight pure-Rust WASM compilation for client-side merge, split, watermark, and form inspection without native backend required. | Privacy-Preserving Instant Tools | ✅ Implemented (`paperpilot-wasm`) |

---

### 12. Pre-Enterprise Adoption, Distribution & UX Polish (Phase 6.0 - Specs 165, 166)
*Frictionless onboarding, package managers, and community registry presence.*

| Task # | Feature Name | Core Functionality | Impact / Market Need | Status |
|---|---|---|---|:---:|
| **12.1** | `@usepaperpilot/mcp` NPM Package | Zero-install `npx -y @usepaperpilot/mcp` stdio runner with cross-platform release binary auto-downloader | 5-Second Agent Setup (Claude/Cursor) | ✅ Published (`v0.8.1`) |
| **12.2** | One-Click Sample PDFs in Web Studio | 3-page rich sample document with instant "✨ Try with Sample PDF" and "👁️ View Sample" links in drop zones | Instant Zero-File Evaluation | ✅ Live (`usepaperpilot.com`) |
| **12.3** | Model Context Protocol Registry Presence | Glama.ai MCP server listing with TDQS Grade A+ schema audit (Spec 171) & negative constraints | Community Discovery & Social Proof | ✅ Verified & Live |
| **12.4** | Awesome Registry PRs | Inclusion in `rust-unofficial/awesome-rust` (PR #3064 merged ✅) and `punkpeye/awesome-mcp-servers` (PR #19825) | Organic Stars & Developer Traffic | ✅ Merged in Awesome-Rust |
| **12.5** | Homebrew Tap & Crates.io | `brew install usepaperpilot/tap/paperpilot` formula and `cargo binstall paperpilot-cli` | Native Developer Package Management | 📋 Next Sprint |
| **12.6** | In-Memory Parser Self-Healing | Pre-flight repair of malformed XREF tables and truncated streams across all 92 tools | Resilient Corrupt PDF Intake | 📋 Next Sprint |
