# 201: Self-Healing `load_mem` Across Operations

## Goal
Complete Phase 6.0 Item 5: Automatic In-Memory PDF Healing across all `paperpilot-pdf` operations that still call `lopdf::Document::load_mem(...)` directly.

## Context
`RepairOperation::load_document_resilient(bytes: &[u8]) -> OperationResult<lopdf::Document>` already exists in `paperpilot-pdf/src/operations/repair.rs`. It:
1. Checks for object stream indirect `/Length` cycles.
2. Fast-paths valid PDFs via `lopdf::Document::load_mem(bytes)`.
3. Tier 1: Strips leading junk bytes before `%PDF-` and retries `lopdf::Document::load_mem`.
4. Tier 2: Reconstructs the XREF table and trailer in-memory via `RepairOperation::repair_bytes` and retries `lopdf::Document::load_mem`.

## Scope
- Replace remaining production `lopdf::Document::load_mem(...)` calls in `paperpilot-pdf/src/operations/` (excluding `repair.rs` itself and `#[cfg(test)]` blocks) with `RepairOperation::load_document_resilient(...)`.
- No new tools, no new CLI/MCP/Python/REST fields.
- Keep `decrypt.rs` encrypted check semantically intact (only swap if appropriate; `load_document_resilient` returns `OperationResult<lopdf::Document>`).

## Acceptance Criteria
1. Unit tests demonstrate corrupted PDF bytes (e.g., leading junk before `%PDF-`) fail before the swap and pass after the swap.
2. All targeted production `lopdf::Document::load_mem(...)` call sites in `paperpilot-pdf/src/operations/` use `RepairOperation::load_document_resilient(...)`.
3. `cargo test -p paperpilot-pdf --lib -j 4` passes without regressions.
4. Real PDF fixture test (mutated in-memory with junk prefix) passes.
5. `cargo check -p paperpilot-pdf -j 4` succeeds.
