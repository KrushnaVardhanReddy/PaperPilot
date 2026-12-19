# Spec 198: PDF/UA Accessibility Linter (`pdf_ua_lint`)

## Overview
Implement a pure-Rust PDF/UA-1 (ISO 14289-1) accessibility linter in `paperpilot-pdf` (`paperpilot_pdf::operations::pdf_ua_lint`) that inspects a PDF document's structural and metadata conformance without external dependencies.

## Requirements

### 1. Checked PDF/UA-1 Rules
1. **MarkInfo (`/Marked true`)**: The document Catalog must contain `/MarkInfo` with `/Marked true` (Error if missing or false).
2. **StructTreeRoot**: The document Catalog must contain `/StructTreeRoot` (Error if missing).
3. **Document Language (`/Lang`)**: The document Catalog must contain a non-empty `/Lang` string (Error if missing or empty).
4. **Document Title**: The document must have a non-empty `Title` in the `/Info` dictionary or XMP metadata (Error if missing or empty).
5. **DisplayDocTitle**: The document Catalog `/ViewerPreferences` should contain `/DisplayDocTitle true` (Warning if missing or false).

### 2. Data Types
- `PdfUaSeverity`: `Error` | `Warning` (derives `Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize`)
- `PdfUaIssue`:
  - `code: String` (e.g., `"PDFUA-001"`)
  - `severity: PdfUaSeverity`
  - `message: String`
  - `clause: String` (e.g., `"ISO 14289-1 §7.1"`)
- `PdfUaLintResult`:
  - `compliant: bool` (true when there are 0 `Error`-severity issues)
  - `score: u8` (0..=100; starts at 100, deducts points per error/warning, clamped to 0)
  - `issues: Vec<PdfUaIssue>`
  - `passed_checks: Vec<String>`

### 3. Public API
- `pub fn pdf_ua_lint_bytes(bytes: &[u8]) -> Result<PdfUaLintResult, PdfError>`
- `pub fn pdf_ua_lint_path(path: &Path) -> Result<PdfUaLintResult, PdfError>`
- Exported from `paperpilot_pdf::operations::pdf_ua_lint`, `paperpilot_pdf::operations`, and `paperpilot_pdf`.

### 4. Testing
- Unit tests in `paperpilot-pdf/src/operations/pdf_ua_lint.rs`:
  - Compliant tagged PDF (`compliant == true`, `score == 100`, 0 errors).
  - Untagged PDF missing `/MarkInfo`, `/StructTreeRoot`, `/Lang`, `/Title` (`compliant == false`, issues reported).
- E2E tests in `paperpilot-pdf/tests/pdf_ua_lint_e2e.rs`:
  - Synthetic compliant PDF.
  - Real fixture PDF (`tests/fixtures/multicolumn_footnotes.pdf`).
