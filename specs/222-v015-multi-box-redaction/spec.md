# Spec 222: v0.15.0 Multi-Box Redaction in `VisualPreviewCanvas.svelte`

## Goal
Extend `VisualPreviewCanvas.svelte` (Web/WASM Studio UI) to support drawing, selecting, and deleting multiple redaction boxes per image/page:
1. Users can draw multiple independent redaction rectangles on a single page/image.
2. Users can click to select an existing redaction box, inspect/adjust it, and delete it (e.g. via Delete/Backspace or UI button).
3. All active redaction boxes for the current page/image are passed to the WASM/Rust redaction pipeline.

## Constraints
- Preserve existing single-box and non-redaction canvas interactions (zoom, pan, bbox overlay).
- Keep UI responsive and accessible.
- Follow Spec → TDD (Red → Green → Real E2E) → Local AI Review → Verify & Ship.
