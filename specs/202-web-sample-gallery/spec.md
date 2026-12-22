# Spec 202: Rich Web Studio Sample Gallery

## Objective
Replace the single hardcoded sample PDF action in `apps/web/src/components/DropZone.svelte` with a sleek, zero-dependency sample gallery selector allowing users to pick between the three existing sample PDFs hosted under `apps/web/public/samples/` before clicking **Try with Sample PDF** or **View Sample**.

## Samples
| Label | File | URL |
|---|---|---|
| Document (default) | `sample_document.pdf` | `/samples/sample_document.pdf` |
| Invoice / Memo | `sample.pdf` | `/samples/sample.pdf` |
| Fillable Form | `sample_form.pdf` | `/samples/sample_form.pdf` |

## Requirements
- Zero new npm dependencies.
- Compact, accessible pill/dropdown selector (`role="group"` / `aria-label` or native `<select>` + styled pill row) in `DropZone.svelte` matching existing CSS custom properties and light/dark theme variables.
- Keep `Try with Sample PDF` and `View Sample` wired dynamically to the selected sample's `path` and `fileName`.
- Default selection remains `Document` (`sample_document.pdf`) to preserve existing behavior.
- Passes `npm run check` and `npm run build` in `apps/web`.
- Do not modify `PHASES.md`, `paperpilot-cli/`, or git history.

## Verification
1. `cd apps/web && npm run check`
2. `cd apps/web && npm run build`
