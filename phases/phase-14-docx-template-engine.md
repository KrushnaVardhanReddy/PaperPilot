# Phase 14: Pure-Rust DOCX Template Engine

**Status:** Tentative / Exploring (pending team discussion)

## Overview
Add a pure-Rust DOCX template engine to `paperpilot-core` (and expose via `paperpilot-cli` / `paperpilot-mcp`) so users and AI agents can generate filled `.docx` documents from Word templates and JSON payloads.

## Motivation & Open Questions
- **Why:** Useful for legal/enterprise document automation (NDAs, engagement letters, intake forms, compliance reports) and gives `paperpilot-mcp` a local `fill_docx_template` tool without Python (`docxtpl`) or external services.
- **Open Question:** Do users/pilots need `.docx` generation right now, or should focus remain on core PDF/OCR/extraction?
- **Scope Note:** Pure-Rust `.docx` → `.pdf` rendering is out of scope for v1; if PDF export is needed, use an optional LibreOffice (`soffice`) adapter or keep output as `.docx`.

## Proposed Scope
1. **Input:** `.docx` template bytes (ZIP containing `word/document.xml`, `word/header*.xml`, `word/footer*.xml`) + `serde_json::Value` payload.
2. **Template Syntax:**
   - Variable substitution: `{{client_name}}`, nested paths `{{client.address.city}}`, `{{this}}`
   - Conditionals: `{{#if has_retainer}}...{{else}}...{{/if}}`, `{{#if jurisdiction == "CA"}}...{{/if}}`
   - Loops: `{{#each parties}}...{{/each}}` (supporting both paragraph/section blocks and `<w:tr>` table rows)
   - Paragraph-level `<w:r>` run coalescing so placeholders split across Word XML runs resolve cleanly.
3. **Output:** Filled `.docx` bytes (optional PDF conversion via external converter hook if available).
4. **Surface:** `paperpilot-core::docx_template`, `paperpilot-cli` (`docx-fill`), `paperpilot-mcp` (`fill_docx_template`).
