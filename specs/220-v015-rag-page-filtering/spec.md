# Spec 220: v0.15.0 RAG Power-Ups — Page-Aware `extract_math` & `extract_figures` + Lightweight `to_tree` Counts

## Goal
Enable targeted, token-efficient RAG extraction on multi-page PDFs by:
1. **Page-Aware `extract_math` & `extract_figures`**:
   - Wire existing `math_latex::extract_equations_bytes(..., pages)` through `multiformat.rs`, CLI (`paperpilot-cli`), MCP (`paperpilot-mcp`), and Python (`paperpilot-py`).
   - Add `pages: Option<&[u32]>` to `figure_captions::extract_figure_captions_bytes` and wire it through `multiformat.rs`, CLI, MCP, and Python.
   - Lift the CLI and Python extraction-option guards that reject `extract_math` or `extract_figures` when combined with `pages` or `split_pages`, so callers can filter pages and split output by page with extraction enabled.
2. **Lightweight `to_tree` Counts**:
   - Add optional `equation_count`, `table_count`, and `figure_count` fields per tree node in `to_tree` output so agents can target rich pages without bloating token estimates.

## Constraints
- Pure Rust, 0 new dependencies.
- Maintain backward compatibility for existing `extract_math`, `extract_figures`, and `to_tree` callers when `pages` or count options are omitted.
- Build/test with `-j 4` (8 GB RAM).
- Follow Spec → TDD (Red → Green → Real E2E) → Local AI Review → Verify & Ship.
