# Spec 211 — Desktop UI Toggles for `includeBbox` & `extractMath`

## Context & Goal
`operationArgsBuilder.ts` already accepts `includeBbox?: boolean` and `extractMath?: boolean` on `OperationContext` and forwards them as `include_bbox` / `extract_math` for `pdf_to_markdown` / `pdf_convert_markdown`. However, `OperationsPanel.svelte` does not expose state or UI controls for these flags.

## Requirements
1. Add reactive Svelte 5 state variables in `OperationsPanel.svelte`:
   - `let includeBbox = $state(false);`
   - `let extractMath = $state(false);`
2. Pass `includeBbox` and `extractMath` into both the batch and single-file `OperationContext` objects passed to `buildOperationArgs(...)`.
3. Render accessible checkboxes inside the `pdf_to_markdown` / `pdf_convert_markdown` options section:
   - `Include BBox Citations` (default `false`)
   - `Extract Math Equations (LaTeX)` (default `false`)
4. Show a clear hint and disable incompatible options when `markdownPages.trim() !== ""` or `splitPages` is enabled while either `includeBbox` or `extractMath` is enabled (since CLI/MCP/Python reject combining them).

## Verification
- Run `npm run check` in `apps/desktop` and confirm 0 new TypeScript/Svelte errors on `OperationsPanel.svelte`.
