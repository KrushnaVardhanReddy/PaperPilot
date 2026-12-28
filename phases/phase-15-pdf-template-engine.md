# Phase 15: Pure-Rust PDF Template Engine (Typst / Declarative)

**Status:** Tentative / Exploring (pending team discussion)

## Overview
Add a pure-Rust PDF template engine to `paperpilot-pdf` / `paperpilot-core` (and expose via `paperpilot-cli` / `paperpilot-mcp`) so users and AI agents can generate dynamic, multi-page PDFs (invoices, reports, contracts) from templates and JSON payloads.

## Motivation & Open Questions
- **Why:** Complements PaperPilot's core PDF focus without requiring Chromium or LibreOffice. Supports dynamic loops (`{{#each}}`), conditionals (`{{#if}}`), tables, and automatic pagination.
- **Approach Options:**
  1. **Embed `typst` (Apache-2.0 Rust crate):** Fast, publication-quality layout, native loops/conditionals, true multi-page pagination.
  2. **Lightweight Declarative Layer on `paperpilot-pdf`:** Drive `paperpilot-pdf`'s existing text/table primitives from Markdown/JSON templates for simpler layouts.
- **Complementary:** AcroForm field-filling for existing fixed-layout PDFs (W-9s, court forms, intake packets).
- **Open Question:** Which approach (embedded `typst` vs. lightweight `paperpilot-pdf` declarative layer) best fits our binary size, licensing, and user needs?

## Proposed Scope
1. **Input:** Template (`.typ` or declarative Markdown/JSON) + `serde_json::Value` payload.
2. **Capabilities:** Variable substitution, conditionals, loops over lists (table rows & repeating sections), automatic page breaks.
3. **Output:** Rendered `.pdf` bytes.
4. **Surface:** `paperpilot-pdf`, `paperpilot-cli`, `paperpilot-mcp`.
