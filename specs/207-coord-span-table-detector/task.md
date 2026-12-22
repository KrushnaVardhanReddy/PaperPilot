# Task List — Spec 207 (`table_coords.rs`)

- [x] Author `spec.md` and `task.md`
- [x] **RED**: Add failing unit/integration tests for:
  - Borderless Table 4 on `tests/fixtures/issue428/2201.09044.pdf` p9
  - Model-names header row & `AvgRank` row on `tests/fixtures/issue428/2109.15103.pdf` p7
  - Distinct per-table `bbox` separation for stacked Tables 5 & 6 on `tests/fixtures/issue428/2201.09044.pdf` p10
- [x] **GREEN**: Implement `paperpilot-pdf/src/operations/table_coords.rs`
  - Row clustering by `y` baseline
  - Column band detection by `x` intervals
  - Caption/gap splitting for stacked tables
  - Header & summary row inclusion (`AvgRank`, etc.)
  - Tight `bbox` & `bbox_citation` calculation
- [x] **Wire**: Integrate `table_coords.rs` into `paperpilot-pdf/src/operations/mod.rs` and `table.rs`
- [x] **VERIFY**:
  - `cargo test -j 4 -p paperpilot-pdf --lib -- table`
  - No regression in existing table extraction tests
  - Update `HANDOFF.md` / `PHASES.md` once verified
