# Spec 180: `paperpilot-py` Phase 3 — Penta-Scaffold Integration & Generic Tool Dispatch

## Status
- **Status:** ✅ Completed
- **Branch:** `feature/roadmap-review`
- **Crate:** `paperpilot-py`, `tools/penta-scaffold`

## Goals
1. **Penta-Scaffold Python Binding & Stub Hooks:**
   - Wire `paperpilot-py` into `tools/penta-scaffold/src/generator.rs` so that scaffolding a new tool automatically reports/wires Python binding and `.pyi` stub hooks (e.g., generating or updating `paperpilot-py/paperpilot.pyi` and `paperpilot-py/src/lib.rs` or providing a clean scaffolded binding/stub hook).
2. **Generic Tool Discovery & Execution in `paperpilot-py`:**
   - Expose `list_tools() -> list[dict[str, str]]` (or `ToolInfo` TypedDict) returning all registered `paperpilot-core` tools (`id`, `name`, `description`, `category`).
   - Expose `run_tool(tool_id: str, params_json: str = "{}") -> str` (or `dict`) so Python users can invoke any `paperpilot-core` tool cleanly via `paperpilot_core::registry` / `paperpilot_core::dispatch` without waiting for dedicated per-tool PyO3 wrappers.
3. **Verification:**
   - Rust unit tests in `paperpilot-py/src/lib.rs` for `list_tools()` and `run_tool()`.
   - Real non-mocked Python integration tests in `paperpilot-py/tests/test_paperpilot.py`.
   - `cargo test --offline -p paperpilot-py -j 4` and `cargo check --offline -p penta-scaffold -j 4` pass with 0 errors.
   - `ROADMAP.md` updated and `graphify-rs build .` run.


## Batch 1: Missing `_bytes` Variants & 8 Typed Tools (`feature/python-sdk-all-tools`)
- **4 Missing `_bytes` Variants:** `split_bytes`, `redact_bytes`, `encrypt_bytes`, `repair_bytes`.
- **8 New Typed Tools:** `decrypt`, `sanitize`, `flatten`, `delete_pages`, `reorder_pages`, `extract_pages`, `crop`, `compare`.
- **Type Stubs & Tests:** Updated `paperpilot-py/paperpilot.pyi` and `paperpilot-py/tests/test_paperpilot.py`.

## Batch 2: AI/RAG & Python Automation Tools (`feature/python-sdk-all-tools`)
- **3 Missing `_bytes` Variants:** `decrypt_bytes`, `sanitize_bytes`, `extract_pages_bytes`.
- **9 New Typed Tools:** `extract_tables`, `search`, `scan_pii`, `bookmarks`, `to_html`, `to_json`, `set_metadata`, `page_numbers`, `scale_pages`.
- **Type Stubs & Tests:** Updated `paperpilot-py/paperpilot.pyi` and `paperpilot-py/tests/test_paperpilot.py`.

## Batch 3: Remaining Core PDF Operations (`feature/python-sdk-all-tools`)
- **22 New Typed Tools:** `validate`, `hash_pdf`, `burst`, `bates`, `header_footer`, `linearize`, `cleanup`, `classify`, `extract_images`, `auto_rotate`, `booklet`, `dedup_streams`, `extract_patterns`, `invert_colors`, `merge_alternate`, `nup`, `posterize`, `remove_signatures`, `split_by_outline`, `stamp`, `to_epub`, `to_pdfa`.
- **Type Stubs & Tests:** Updated `paperpilot-py/paperpilot.pyi` and `paperpilot-py/tests/test_real_pdfs.py` with unmocked real-PDF tests.

## Batch 4: LangChain & LlamaIndex Document Loaders (`feature/python-sdk-all-tools`)
- **Packaging (`paperpilot-py/pyproject.toml`):** Added `python-source = "python"` under `[tool.maturin]` and `[project.optional-dependencies]` (`langchain = ["langchain-core>=0.2"]`, `llamaindex = ["llama-index-core>=0.10"]`).
- **`PaperPilotPDFLoader` (`paperpilot_loaders.PaperPilotPDFLoader`):** Lazy-imports `langchain_core.documents.Document` (raising a helpful `ImportError` if `langchain-core` is not installed). Supports `mode="markdown" | "text" | "chunks"` via `paperpilot.to_markdown`, `paperpilot.extract_text`, and `paperpilot.chunk_rag`, plus `paperpilot.info` for document metadata.
- **`PaperPilotPDFReader` (`paperpilot_loaders.PaperPilotPDFReader`):** Lazy-imports `llama_index.core.schema.Document` (raising a helpful `ImportError` if `llama-index-core` is not installed). Supports `mode="markdown" | "text" | "chunks"` and `extra_info` metadata merging.
- **Docs & Tests:** Added LangChain & LlamaIndex usage section to `paperpilot-py/README.md` and real-PDF loader tests to `paperpilot-py/tests/test_real_pdfs.py`.

## Batch 5: Deep Per-Tool Tests, Per-Tool Docs & Pipe Chaining (`feature/dev`)
- **Deep Unmocked Per-Tool Tests (`paperpilot-py/tests/test_all_tools_deep.py`):** 66 unmocked tests covering all 68 `#[pyfunction]` exports and all 12 `list_tools()` entries with per-page PDF validation.
- **Per-Tool Docs (`apps/docs/src/content/docs/python/tools/*.md`):** 53 individual Starlight tool pages + updated `apps/docs/src/content/docs/python/tools.md` index.
- **Pure-Python Pipe Chaining (`paperpilot-py/python/paperpilot_pipe.py`):** `Pipe` / `pipe()` helper supporting `|` chaining and `.to_langchain()` (`RunnableLambda` bridge), with 5 unmocked tests in `paperpilot-py/tests/test_pipe.py` and docs in `apps/docs/src/content/docs/python/advanced.md` + `paperpilot-py/README.md`.
