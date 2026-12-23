# Spec 214 — Interactive Visual Redaction Box Drawing

## Goal
Allow users to interactively click and drag on the `VisualPreviewCanvas` when `mode === 'redact'` to draw a redaction box directly over the image preview, bidirectionally synced with the `X / Y / Width / Height` numeric inputs in `OperationsView.svelte`.

## Requirements
1. **`VisualPreviewCanvas.svelte`**:
   - Add optional callback prop:
     `onRedactChange?: (rect: { x: number; y: number; w: number; h: number }) => void`
   - When `mode === 'redact'` (and `showAfter` is active), enable pointer-based drawing via `onpointerdown`, `onpointermove`, `onpointerup`, and `onpointercancel` using `setPointerCapture`.
   - Apply `cursor: crosshair` and `touch-action: none` on the interactive canvas.
   - Support dragging in any direction by normalizing:
     - `x = min(startX, currX)`
     - `y = min(startY, currY)`
     - `w = abs(currX - startX)`
     - `h = abs(currY - startY)`
   - Clamp coordinates to image/canvas bounds and enforce a minimum box size (`>= 10px` in natural coordinates) before committing via `onRedactChange`.
   - Scale pointer coordinates from displayed CSS canvas dimensions to natural image coordinates (or wireframe fallback coordinates) so `x, y, w, h` match actual redacted image dimensions.
   - Render a subtle indigo dashed selection outline and corner handles while dragging/active on the "After" preview.
   - Display a brief hint: `"Drag on preview to draw redaction box"`.
2. **`OperationsView.svelte`**:
   - Pass `onRedactChange` to `<VisualPreviewCanvas mode="redact" ... />` to update `redactBoxX`, `redactBoxY`, `redactBoxW`, `redactBoxH` rounded to integers.
   - Keep existing `X / Y / Width / Height` inputs bidirectionally synced.
