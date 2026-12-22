# Task Checklist — Spec 211

- [x] Author `specs/211-desktop-math-bbox-toggles/spec.md` and `task.md`
- [x] Add `includeBbox` and `extractMath` `$state(false)` variables to `OperationsPanel.svelte`
- [x] Pass `includeBbox` and `extractMath` into both batch and single-file `OperationContext` creation paths
- [x] Render `Include BBox Citations` and `Extract Math Equations (LaTeX)` checkboxes in `pdf_to_markdown` / `pdf_convert_markdown` options section with incompatibility hint/disable
- [ ] Run `cd apps/desktop && npm run check` (blocked in this environment: `svelte-kit: not found` — `node_modules` missing in `apps/desktop`)
