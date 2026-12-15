# Tasks: Spec 183 — Vectorless Tree-Traversal RAG (`to_tree`)

> **Methodology:** Spec-TDD (RED ➔ GREEN ➔ 5-Interface Parity ➔ E2E ➔ Review-Check)

## Phase 1: RED (Failing Tests First)
- [x] **Core Unit Tests (`paperpilot-pdf` / `paperpilot-core`)**:
  - [x] Write failing test for PDF with `/Outlines` bookmarks verifying `level`, `start_page`, `end_page`, and nested `children`.
  - [x] Write failing test for PDF without bookmarks falling back to heading-size heuristics.
  - [ ] Write failing test for multi-format `to_tree` (DOCX, Markdown, HTML) verifying native heading tree + deterministic node IDs (PDF-only in this release).
  - [x] Write failing test for `max_depth` and `include_content` options.

## Phase 2: GREEN (Core Implementation)
- [x] **Core Tree Engine**:
  - [x] Define `TreeNode` and `DocumentTree` structs (with `Serialize`, `Deserialize`, `JsonSchema`).
  - [x] Implement PDF outline/bookmark extractor with `start_page` / `end_page` range resolution.
  - [ ] Implement native heading extraction for DOCX/HTML/EPUB/MD (current release supports PDF only with heading-heuristic fallback).
  - [x] Implement `max_depth`, `preview_chars`, and `include_content` options.
  - [x] Verify all Phase 1 Core unit tests pass (`cargo test -p paperpilot-pdf -p paperpilot-core -j 4`).

## Phase 3: 5-Interface Parity
- [x] **CLI (`paperpilot-cli`)**:
  - [x] Add `to-tree` subcommand with `--max-depth`, `--include-content`, `--format json|md`.
- [x] **MCP Server (`paperpilot-mcp`)**:
  - [x] Register `to_tree` tool with `"additionalProperties": false` and 4-section Glama TDQS Grade A+ documentation.
- [x] **REST Gateway (`paperpilot-gateway`)**:
  - [x] Add `POST /api/v1/pdf/to-tree` (note: `/api/v1/document/to-tree` alias is not yet registered).
- [x] **Python SDK (`paperpilot-py`) & WASM (`paperpilot-wasm`)**:
  - [x] Expose `to_tree(path, ...)` and `to_tree_bytes(data, ...)` in PyO3 + `.pyi` stubs.
  - [x] Expose `to_tree` in `paperpilot-wasm`.

## Phase 4: E2E Verification
- [x] **Rust Integration Tests**: Unmocked CLI, MCP, and REST Gateway tests on real multi-page PDFs.
- [x] **Python SDK Tests**: Unmocked `pytest` tests for `to_tree` and `to_tree_bytes`.
- [x] **Desktop / Docs**: Wire `to_tree` into Desktop UI / Docs if applicable and verify `cargo check --workspace --all-targets -j 4`.

## Phase 5: Review-Check
- [x] Run `cargo clippy --workspace --all-targets -j 4` and `cargo test --workspace -j 4`.
- [x] Verify zero-LLM-token determinism and no `.so` or build artifacts staged.
- [x] Update `ROADMAP.md` and `HANDOFF.md` upon completion.
