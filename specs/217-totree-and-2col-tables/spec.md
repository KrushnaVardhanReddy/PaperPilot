# Spec 217: `to-tree` Heading/Title Extraction & 2-Column Prose Table False-Positive Suppression

## Problem Statement
Two `v0.14.0` QA audit blockers remain across the 6 real arXiv PDF fixtures:

1. **`to-tree` (`paperpilot-pdf/src/operations/to_tree.rs`)**:
   - `1706.03762.pdf`, `2201.09044.pdf`, `2109.15103.pdf`, `1409.0473.pdf`: PDF outlines contain `"(Untitled)"` or empty bookmark titles, causing `to-tree` to return `title: "(Untitled)"` and every top-level node as `"(Untitled)"` (`[1-1]` stubs) instead of falling back to real headings.
   - `1810.04805.pdf`: Returns a single `"Untitled Document"` node and concatenates author names into `title`.
   - `1512.03385.pdf`: Promotes table rows/cells/footnotes (`"27.88 34 layers"`, `"VGG-16 [ 41 ]"`, `"layers"`, `"params"`, `"RPN"`) as top-level nodes, and concatenates authors/affiliations into `title`.

2. **Whole-doc `extract-tables` (`paperpilot-pdf/src/operations/table_coords.rs` / `table.rs`)**:
   - `1810.04805.pdf` (18 tables), `1512.03385.pdf` (21 tables), and `1409.0473.pdf` p13 capture 2-column body prose blocks as false-positive tables.
   - All targeted real tables (`2201.09044.pdf` p9–10, `2109.15103.pdf` p7, `1706.03762.pdf` p8) must continue to pass.

## Requirements
- **Pure-Rust, 0 new dependencies**.
- **`to_tree.rs`**:
  - Ignore PDF outlines when all (or effectively all) bookmark titles are empty or `"(Untitled)"`, falling back to heading heuristics.
  - Clean `extract_doc_title` so it does not return `"(Untitled)"` or concatenate author/affiliation lines into the document title.
  - Fix heading detection on `1810.04805.pdf` (BERT) so real section headings are extracted instead of a single `"Untitled Document"` node.
  - Tighten `classify_heading_line` so table rows, citations/model names (`VGG-16 [ 41 ]`), and short lowercase/unit fragments (`layers`, `params`, `RPN`) are not promoted as top-level nodes on `1512.03385.pdf`.
- **`table_coords.rs` / `table.rs`**:
  - Suppress 2-column body prose false positives in `table_coords.rs` (e.g., when a 2-column segment consists of long prose sentences/paragraphs without table captions, numeric data density, or short tabular cells).
  - Preserve all targeted tables (`2201.09044.pdf` p9–10, `2109.15103.pdf` p7, `1706.03762.pdf` p8).

## Acceptance Criteria
1. `to-tree` on all 6 arXiv PDFs produces meaningful document titles (not `"(Untitled)"` and without author/email concatenation) and real section nodes.
2. `extract-tables` on `1810.04805.pdf`, `1512.03385.pdf`, and `1409.0473.pdf` p13 eliminates 2-column prose false positives while keeping targeted tables passing.
3. `cargo test -j 4 -p paperpilot-pdf --lib` and `make test-corpus` pass.
