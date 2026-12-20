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
| **07** | **Managed Cloud Gateway** | 📋 **Planned (Tier 4)** | Multi-tenant REST gateway, Cloudflare Edge workers, usage metering | [phase-07-managed-cloud.md](file:///home/krushna/Project/PaperPilot/phases/phase-07-managed-cloud.md) |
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
  - **Item 2: One-Click Sample PDFs in Web Studio**: Provide instant demo files (Invoice, NDA Contract, Academic Paper) on `usepaperpilot.com` for immediate 0-friction evaluation.
  - **Item 3: Interactive Pre-Download Preview**: Real-time before/after canvas preview for visual operations (Redact, Watermark, Bates Numbering, Rotate).
  - **Item 4: Package Manager Distribution**:
    - Publish core CLI to `crates.io` and enable `cargo binstall paperpilot-cli`.
    - Publish official Homebrew Tap (`brew install usepaperpilot/tap/paperpilot`) & Windows Winget manifest.
  - **Item 5: Automatic In-Memory PDF Healing**: Robust pre-flight self-repair on broken XREF tables and malformed streams across all 92 tools.
  - **Item 6: Community Launch & Social Proof**: Deliver GitHub README hero split-screen GIF and coordinated technical launch on `r/rust`, `r/selfhosted`, and Hacker News ("Show HN").

- **Phase 6.1 (Tier 1 Developer Onboarding & Distribution)**:
  - **Task 6.1.1 (Spec 161)**: Universal one-line install scripts (`install.sh`, `install.ps1`, Homebrew formula `paperpilot.rb`) — ✅ **MERGED (PR #339)**.
  - **Task 6.1.3 (Spec 162)**: AI framework integration recipes (LangChain `PaperPilotLoader`, LlamaIndex `PaperPilotReader`, Claude/Cursor MCP presets, n8n OCR workflow) — ✅ **MERGED (PR #338)**.
  - **Task 6.1.2 (Spec 160)**: System diagnostics engine (`paperpilot doctor`, `GET /health`, `GET /api/v1/doctor`, Settings UI modal) — ✅ **Merged & Verified**.

- **Phase 6.2 (`paperpilot-py` Python SDK — PyO3 / Maturin)**:
  - **Done (v1 — Ready to Ship):**
    - PyO3 + `maturin` (`abi3-py39`) crate (`paperpilot-py/`) with 12 core/RAG tools & 18 functions (`merge`, `split`, `compress`, `to_markdown`, `extract_text`, `chunk_rag`, `redact`, `encrypt`, `info`, `repair`, `rotate`, `watermark` + `*_bytes` variants).
    - `list_tools()`, `run_tool()`, `paperpilot.pyi` type stubs, `penta-scaffold` Python binding hook, `.github/workflows/pypi.yml`, 7 Rust unit tests (`cargo test --offline -p paperpilot-py -j 4` passing), and real Python `tmp_path` integration tests.
  - **Pending (v2 / Future):**
    - Full `run_tool()` dispatch & dedicated Python bindings for remaining ~88 tools (OCR, table extraction, signatures, PDF/A, office/image conversions).
    - Local `maturin build` + `pytest` wheel verification and TestPyPI / PyPI release.
    - ✅ LangChain / LlamaIndex / FastAPI example recipes & 7 Colab notebooks (`paperpilot-py/examples/`).

- **Phase 6.3 (`v0.11.0` — Mixed Rust/Python Wheel, Release Automation & Web SEO)**:
  - Bundled `paperpilot` (`_paperpilot` + `pipe` + `PaperPilotPDFLoader` / `PaperPilotPDFReader`) into a mixed Rust/Python wheel (`specs/182-v011-python-packaging-and-seo`).
  - Automated `release.yml` (`HOMEBREW_TAP_TOKEN`) and `pypi.yml` (`workflow_dispatch` + tag publish).
  - Added `/tools/<slug>` SEO routes + `apps/web/public/sitemap.xml`.

- **Phase 6.4 (`v0.12.0+` — Planned Competitive & Enterprise Enhancements)**:
  - **P0**: Bounding-box citations (`bbox` `(page, x, y, w, h)`) in `to_markdown`, `to_tree`, and `extract_tables` for verifiable AI/RAG source highlighting.
  - **P0**: ✅ Public side-by-side layout & complex-table benchmarks (`paperpilot-py/BENCHMARKS_COMPARISON.md`, `paperpilot-py/benchmarks/`).
  - **P1**: Cryptographic digital signatures (PAdES / X.509) & programmatic AcroForm read/write in `paperpilot-py` / CLI (core PAdES/X.509 done in `v0.12.0`).
  - **P1**: ✅ Pluggable `OcrBackend` trait in `paperpilot-pdf` (keeping `ocrs` + `rten` as the pure-Rust/WASM default) for `PaperPilot-Enterprise` `oar-ocr` / `oar-ocr-vl` tiers.
  - **P2**: Batch directory watch mode & pipeline presets with progress callbacks in CLI and `paperpilot-py`.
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

For session handoff, checklist, and developer guides, see [`HANDOFF.md`](file:///home/krushna/Project/PaperPilot/HANDOFF.md).

