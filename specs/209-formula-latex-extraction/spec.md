# Spec 209: Formula / Math Equation Extraction to LaTeX for Academic PDFs

## Problem Statement

Academic PDFs (e.g., NeurIPS papers such as `tests/fixtures/issue428/2201.09044.pdf` and `tests/fixtures/issue428/2109.15103.pdf`) contain rich mathematical notation: display equations with equation numbers like `(1)`, `(2)`, inline math with Greek letters and operators (`∑`, `∫`, `√`, `≤`, `≥`, `≠`, `≈`, `∈`, `∇`, `∂`, `∞`, `→`, `±`, `×`, `·`), and subscripts/superscripts encoded via baseline vertical shifts and smaller font sizes.

Currently, `paperpilot-pdf/src/operations/docast.rs` performs basic symbol-to-LaTeX replacement inside already-extracted paragraph strings (`reconstruct_latex_in_paragraph`), without using `pdf_oxide` text-span coordinates, font sizes, font names, or baseline shifts. There is no structured equation extractor returning clean LaTeX (`$...$` for inline, `$$...$$` for display), page numbers, and tight bounding boxes.

## Goals

1. **Pure-Rust, zero new dependencies**: No external ML, PyTorch, or ONNX dependencies. Reuse `pdf_oxide::api::Pdf::extract_spans` and `paperpilot_core::error::PdfError`.
2. **Structured equation extraction API** in `paperpilot-pdf/src/operations/math_latex.rs`:
   - `ExtractedEquation`:
     - `page: u32` (1-indexed)
     - `display: bool` (`true` for display equations wrapped in `$$...$$`, `false` for inline math wrapped in `$...$`)
     - `latex: String` (clean LaTeX with `$...$` or `$$...$$` delimiters)
     - `equation_number: Option<String>` (e.g., `Some("(1)")` when detected at the right edge of a display line)
     - `bbox: MathBBox` (`x0`, `y0`, `x1`, `y1` in PDF points, tight around the equation spans)
   - `extract_equations_from_spans(page: u32, spans: &[TextSpan]) -> Vec<ExtractedEquation>`
   - `extract_equations_bytes(pdf_bytes: &[u8], pages: Option<&[u32]>) -> Result<Vec<ExtractedEquation>, PdfError>`
3. **Detection cues**:
   - **Math symbols**: Greek letters (`α..ω`, `Α..Ω`), operators (`∑`, `∫`, `√`, `≤`, `≥`, `≠`, `≈`, `∈`, `∉`, `∇`, `∂`, `∞`, `→`, `←`, `↔`, `⇒`, `⇔`, `±`, `×`, `÷`, `·`, `∏`, `⊂`, `⊆`, `∪`, `∩`, `∀`, `∃`, `∝`, `≡`, `∼`, `⊗`, `⊕`).
   - **Math font cues**: Font names containing common TeX/math font markers (e.g., `CMMI`, `CMSY`, `CMEX`, `CMR` with math context, `MSAM`, `MSBM`, `Math`, `Symbol`, `MTMI`, `MTSY`, `NimbusRom` italic math vars).
   - **Subscript / superscript cues**: Spans with smaller font size (`<= 0.85 * base_font_size`) shifted vertically below (subscript `_{...}`) or above (superscript `^{...}`) the line baseline.
   - **Display equation cues**: Short standalone lines with equation markers (`=`, `∑`, `∫`, `∇`, `∂`, math font dominance) or trailing equation numbers like `(1)`, `(2)`, `(12)`.
   - **Inline math cues**: Runs of spans containing math symbols or sub/superscripts inside a longer prose line.
4. **Clean LaTeX normalization**:
   - Replace Unicode math symbols with standard LaTeX commands (`\alpha`, `\sum`, `\int`, `\sqrt{...}`, `\leq`, `\geq`, `\neq`, `\approx`, `\in`, `\nabla`, `\partial`, `\infty`, `\to`, `\pm`, `\times`, `\cdot`, etc.).
   - Attach reconstructed subscripts (`_{...}`) and superscripts (`^{...}`) directly to the preceding token without spurious whitespace.
   - Collapse repeated whitespace cleanly inside delimiters.

## Non-Goals

- Full LaTeX AST / optical formula recognition (OCR) for rasterized equation images.
- Adding any new crate dependencies.
- Modifying existing `docast.rs` behavior beyond leaving it green and compatible.

## Acceptance Criteria

- `cargo test -j 4 -p paperpilot-pdf --lib -- math_latex` passes (synthetic span tests + real NeurIPS fixture tests on `2201.09044.pdf` and `2109.15103.pdf`).
- `cargo test -j 4 -p paperpilot-pdf --lib -- docast` passes with no regressions.
- Real NeurIPS fixtures yield multiple valid extracted equations with tight `bbox`, 1-indexed `page`, and clean `$...$` / `$$...$$` LaTeX output.
