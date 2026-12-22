# Task List — Spec 209: Formula / Math Equation Extraction to LaTeX

- [x] Inspect existing math/LaTeX support in `paperpilot-pdf/src/operations/docast.rs` and `extract_spans` usage in `table_coords.rs`
- [x] Author `specs/209-formula-latex-extraction/spec.md` and `specs/209-formula-latex-extraction/task.md`
- [x] RED: Create `paperpilot-pdf/src/operations/math_latex.rs` with stub API and comprehensive unit + real-fixture tests, register `pub mod math_latex;` in `paperpilot-pdf/src/operations/mod.rs`, confirm tests fail
- [x] GREEN: Implement span clustering, subscript/superscript baseline & font-size reconstruction, display vs. inline detection, equation number extraction, and LaTeX symbol normalization
- [x] VERIFY: Run `cargo test -j 4 -p paperpilot-pdf --lib -- math_latex` and `cargo test -j 4 -p paperpilot-pdf --lib -- docast`, inspect sample extracted equations from `2201.09044.pdf`, `2109.15103.pdf`, and `1706.03762.pdf`
- [x] Mark all tasks complete and report results to parent agent
