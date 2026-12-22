# Spec 203 — Interactive Pre-Download Visual Preview

## Overview
Add a lightweight, reusable, zero-dependency Svelte 5 component (`VisualPreviewCanvas.svelte`) that renders a live HTML `<canvas>` before/after preview for visual PDF and image operations inside the Web Studio before the user commits to downloading the output.

## Constraints
- **0 new dependencies** (pure Svelte 5 runes + native HTML `<canvas>` 2D API).
- Must not break any existing tool views or WASM handlers.
- Graceful fallback to a clean mock document/page wireframe when no image source is loaded.

## Supported Modes
1. **`rotate`**: Displays a page preview rotated by `0°`, `90°`, `180°`, or `270°`.
2. **`watermark`**: Displays a diagonal semi-transparent text watermark over the page preview with customizable text, opacity, font size, and color.
3. **`bates`**: Displays a corner stamp / Bates numbering label preview (supports `bottom-center`, `bottom-right`, `top-center`, `top-right`).
4. **`redact`**: Displays a highlighted opaque/semi-transparent redaction box overlay positioned using `(x, y, width, height)`.

## UX Requirements
- Includes a **Before / After** toggle so users can compare the original state vs. the transformed preview instantaneously.
- Reactively redraws whenever props change via Svelte 5 `$effect`.
- Clean, theme-aware styling matching existing CSS custom properties (`--bg-surface`, `--border-color`, `--text-primary`, `--text-secondary`).

## Integration Points
Wired into `apps/web/src/views/OperationsView.svelte` for:
- `rotate`
- `watermark`
- `page_numbers` (Bates / corner stamp preview)
- `img_redact`

## Verification
- `cd apps/web && npm run check && npm run build` passes with Node `v24.12.0`.
