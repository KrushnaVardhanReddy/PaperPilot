# Spec 227: PII Redaction Summary & Disclaimer (`v0.15.0`)

## Context
From GitHub Discussion #411:
> "One suggestion on the PII redaction example: for non-technical users, a short 'what was found and removed' summary matters as much as the redaction itself. People tend to either trust it blindly or not at all; seeing the categories detected (and a plain note that unusual formats can be missed, so a quick visual check is still worthwhile before sharing) makes it usable for things like ID cards and certificates."

## Goals
1. **Core (`paperpilot-pdf`)**:
   - Provide a structured `RedactionSummary` (or `PiiRedactionSummary`) with:
     - `total_redacted: usize`
     - `categories: BTreeMap<String, usize>` (or `Vec<RedactionCategoryCount>`)
     - `note: String` (plain-language disclaimer that unusual formats can be missed, so a quick visual check is still worthwhile before sharing)
     - `to_human_summary(&self) -> String` helper formatting "what was found and removed" cleanly.
   - Track redaction counts/categories when `RedactOperation` (or PII-driven redaction) executes.
2. **All Interfaces**:
   - **CLI (`paperpilot-cli`)**: Print the human-readable "what was found and removed" summary + disclaimer after redacting.
   - **MCP (`paperpilot-mcp`)**: Include `summary` (categories + counts + note) in the `pdf_redact` tool response.
   - **Python (`paperpilot-py`)**: Expose `redact_with_summary` / include summary metadata in `redact` / `scan_pii` workflow so Python users get the structured summary + note.
3. **Documentation (`apps/docs`)**:
   - Update `apps/docs/src/content/docs/python/tools/redact.md`, `scan_pii.md`, and `reference/tools/pdf_redact.md` with the "what was found and removed" summary example and the visual-check disclaimer.

## Non-Goals
- Changing the underlying PDF redaction geometry or `PiiCategory` regexes.
