# Spec 204 — Tasks

- [x] Inspect `paperpilot-pdf/src/operations/table.rs` and `paperpilot-py/benchmarks/run_accuracy_benchmarks.py`
- [x] Create `specs/204-complex-table-reconstruction/spec.md` and `task.md`
- [x] **Red**: Add failing unit tests in `table.rs` for:
  - [x] `colspan` / `rowspan` merged cell expansion in HTML table parsing (edge cases)
  - [x] Normalizing ragged rows to uniform column counts
  - [x] Deduplicating repeated header rows when stitching multi-page tables
- [x] **Green**: Implement row normalization and multi-page header deduplication/stitching in `paperpilot-pdf/src/operations/table.rs`
- [x] **Verify**:
  - [x] `cargo test -p paperpilot-pdf --lib -j 4 -- table` (17 passed; 0 failed)
  - [x] `cargo check -p paperpilot-pdf -j 4` (succeeded, 0 warnings in `table.rs`)
  - [x] Check accuracy benchmark script / python env (`paperpilot` module not installed in system python3, no venv found)
- [x] Report back changed files, before/after accuracy, and test results (no commit/push)
