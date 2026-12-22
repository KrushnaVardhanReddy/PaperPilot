# Tasks: Issue #428 Table Extraction Fixes

- [x] Reproduce baseline results on `2201.09044.pdf` (pages 9–10) and `2109.15103.pdf` (page 7)
- [x] Implement fixes in `paperpilot-pdf/src/operations/table.rs`:
  - Tight `bbox` computation (`populate_tight_bboxes` / `compute_table_bbox_from_spans`) and `bbox_citation`
  - Caption-row splitting (`is_caption_row`)
  - Unsquishing merged numeric cells (`unsquish_numeric_columns`)
  - Same-page consecutive table stitching (`stitch_multipage_tables` + `row_looks_like_data` guard)
- [x] Run `cargo test -p paperpilot-pdf --lib -j 4 -- table` (17/17 passed)
- [x] Rebuild Python extension with cached `maturin`
- [x] Run Python repro on both fixtures with `include_bbox=True` and record before/after
- [x] Run `.venv/bin/python paperpilot-py/benchmarks/run_accuracy_benchmarks.py` (all `1.0`)
- [x] Add permanent regression test `paperpilot-py/tests/test_issue428_tables.py`
