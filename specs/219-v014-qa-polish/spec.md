# Spec 219: v0.14.0 QA Polish

## Goal
Close the 4 remaining `v0.14.0` QA polish items in `paperpilot-pdf`:
1. **Noisy inline math tokens (`1706.03762.pdf`)**: `--extract-math` / `extract_equations_bytes` must not emit noisy single-glyph/punctuation-only inline tokens like `$∗$` or `${$`.
2. **Vector-drawn figure bounding boxes (`1706.03762.pdf`)**: `--extract-figures` / `extract_figure_captions_bytes` must not leave `figure_bbox` as `None` on vector-drawn figures; provide a valid non-null fallback bbox.
3. **Standalone numeric page numbers (`senales.pdf`, `deep-sky.pdf`)**: Standalone numeric page-number lines (e.g. `**23**`, `**25**`) at the topmost/bottommost page edge on multi-page documents must be stripped.
4. **Title & author spacing (`1810.04805.pdf`, `2201.09044.pdf`)**:
   - `1810.04805.pdf`: `pdf-to-markdown` must preserve `"Bidirectional Transformers for"` in the title.
   - `2201.09044.pdf`: `pdf-to-markdown` must preserve the space in `"Alexey Tikhonov"` (not `"AlexeyTikhonov"`).

## Constraints
- Pure Rust, 0 new dependencies.
- Build/test with `-j 4` (8 GB RAM).
- Follow Spec → TDD (Red → Green → Real E2E) → Local AI Review → Verify & Ship.
