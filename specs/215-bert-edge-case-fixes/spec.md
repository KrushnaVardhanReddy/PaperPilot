# Spec 215: BERT (`1810.04805`) Real-World Academic PDF Edge-Case Fixes

## Problem Statement

Running `paperpilot-cli pdf-to-markdown` and `paperpilot-cli to-tree` on the 16-page BERT paper (`tests/fixtures/bert/1810.04805.pdf`) surfaces four real-world academic PDF extraction issues:

1. **Left-margin `arXiv:` stamp injected into body text**:
   `arXiv:1810.04805v2 [cs.CL] 24 May 2019` appears on line 25 between Abstract and Section 1.
2. **Soft line-break hyphens preserved in body prose**:
   Mid-word line-break hyphens such as `representa-tion`, `Rad-ford`, `re-sult`, and `apply-ing` are emitted verbatim instead of being dehyphenated to `representation`, `Radford`, `result`, and `applying`.
3. **Page-1 title/author column interleaving**:
   The title block interleaves across columns as:
   `### BERT: Pre-training` → `#### Jacob Devlin` → `jacobdevlin,...` → `**of** **Deep**` → `### Language Understanding` → `#### Ming-Wei Chang`.
4. **Noisy `to_tree` headings and `"Untitled Document"` title**:
   - Footnote lines (`11 QANet is described in...`, `13 https://cloudplatform...`), multi-number table rows (`BERT BASE 81.6 - BERT LARGE 86.6 86.3`), and punctuation/number fragments (`1 ; 000`) are promoted to top-level headings.
   - When PDF `/Info/Title` is absent, `to_tree` outputs `"Untitled Document"` instead of the first clean heading on page 1.

## Requirements

1. **Strip `arXiv:` margin stamps** (`conversion.rs` / `xycut.rs`):
   - Standalone lines matching `^arXiv:\d{4}\.\d{4,5}(?:v\d+)?\s*(?:\[[^\]]+\].*)?$` (case-insensitive) are dropped during markdown post-processing / block filtering so they never appear inside body text.
   - Do **not** strip inline citations like `arXiv preprint arXiv:1808.04444` inside references.
2. **Dehyphenate soft line-break hyphens** (`conversion.rs`):
   - Merge mid-word line-break hyphens inside prose (e.g., `representa-tion` → `representation`, `Rad-ford` → `Radford`, `re-sult` → `result`, `apply-ing` → `applying`).
   - Do **not** touch fenced code blocks, inline code spans, URLs, or intentional compound words.
3. **Clean page-1 title/author reading order** (`xycut.rs` / `conversion.rs`):
   - Prevent title/heading blocks on page 1 from interleaving with author/affiliation blocks below them in XY-cut / column ordering.
4. **Clean `to_tree` headings & document title** (`to_tree.rs`):
   - Reject footnote lines (leading number + URL / footnote markers), multi-number table rows, and tiny numeric/punctuation fragments from heading promotion.
   - Use the first clean heading on page 1 as the document title when PDF `/Info/Title` is missing or empty.

## Non-Goals

- Adding new crate dependencies (pure Rust only).
- Changing public CLI flags or output JSON schema.
