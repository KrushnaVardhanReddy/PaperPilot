# Spec 212 — Figure / Chart / Diagram Caption Pairing

## Goal
Detect figure, chart, and diagram captions (`Figure N:`, `Fig. N:`, etc.) in PDF documents and pair them with nearby embedded image/XObject or diagram regions when available, returning tight, finite bounding boxes in PDF points.

## Requirements
1. Pure Rust, zero new dependencies, reusing `pdf_oxide::api::Pdf::extract_spans` and `lopdf` for image XObject bounding boxes where present.
2. Return `FigureCaptionPair` with:
   - `page`: 1-indexed page number (`u32`)
   - `label`: normalized label (e.g., `"Figure 1"`, `"Fig. 2"`)
   - `caption`: full caption text (multi-line captions joined cleanly)
   - `caption_bbox`: tight, finite, non-degenerate `FigureBBox` (`x0, y0, x1, y1`)
   - `figure_bbox`: `Option<FigureBBox>` from nearby embedded image XObject or diagram region if available
   - `combined_bbox`: union of `caption_bbox` and `figure_bbox` (or equal to `caption_bbox` if `figure_bbox` is `None`)
3. Filter out false positives from inline prose mentions (e.g., `"as shown in Figure 1, ..."`).
4. Guard all float coordinates with `is_finite()`, never use `partial_cmp().unwrap()`, and handle empty PDFs / 0-span pages cleanly.

## Real PDF Fixtures
- `tests/fixtures/math/1706.03762.pdf` (*Attention Is All You Need*):
  - Detect **Figure 1** (page 3, *"The Transformer - model architecture."*)
  - Detect **Figure 2** (page 4, *"Scaled Dot-Product Attention"* / *"Multi-Head Attention"*)
- `tests/fixtures/issue428/2201.09044.pdf` and `tests/fixtures/issue428/2109.15103.pdf`:
  - Extract `Figure N:` / `Fig. N:` captions cleanly without false positives from inline prose mentions.
