# Spec 215 Task List

- [x] Read `to_tree.rs`, `xycut.rs`, and relevant sections of `conversion.rs` and `multiformat.rs`.
- [x] Add unit tests + real-fixture tests on `tests/fixtures/bert/1810.04805.pdf`.
- [x] Implement `arXiv:` margin stamp stripping (`strip_arxiv_margin_stamps` / `is_standalone_arxiv_stamp`).
- [x] Implement soft line-break dehyphenation (`dehyphenate_markdown`, skipping code blocks, inline code, URLs, compound words).
- [x] Fix page-1 title/author reading order interleaving (`normalize_page1_title_block`).
- [x] Wire all three helpers into both `PdfToMarkdownOperation::execute` (`conversion.rs`) and `to_markdown_pages_with_pages` (`multiformat.rs`).
- [x] Fix `to_tree` heading rejection and fallback document title from page 1 (skipping `arXiv:` stamps).
- [x] Verify unit tests with `cargo test -j 4 -p paperpilot-pdf --lib -- conversion xycut to_tree` (`58 passed; 0 failed`).
- [x] Rebuild `paperpilot-cli` with `-j 4` and verify real E2E output on `tests/fixtures/bert/1810.04805.pdf`.
- [x] Report before/after results, test counts, and modified files.
