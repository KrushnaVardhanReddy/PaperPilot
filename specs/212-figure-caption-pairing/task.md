# Task Checklist — Spec 212: Figure / Chart / Diagram Caption Pairing

- [x] Author `specs/212-figure-caption-pairing/spec.md` and `task.md`
- [x] Write `paperpilot-pdf/src/operations/figure_captions.rs` with unit & real-fixture tests
- [x] Register `pub mod figure_captions;` in `paperpilot-pdf/src/operations/mod.rs`
- [x] Verify `cargo test -j 4 -p paperpilot-pdf --lib -- figure_captions --nocapture` passes
- [x] Confirm real extracted pairs on `1706.03762.pdf`, `2201.09044.pdf`, and `2109.15103.pdf`
- [x] Report back results to caller
