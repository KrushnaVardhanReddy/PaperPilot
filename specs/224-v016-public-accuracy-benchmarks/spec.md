# Spec 224: v0.16.0 Public Reproducible Accuracy & Speed Benchmarks

## Goal
Build and publish a reproducible benchmark suite comparing PaperPilot against Docling, Marker, PyMuPDF4LLM, and Unstructured across:
1. **Tables** (cell structure, merged cells, numeric fidelity).
2. **Multi-column layouts** (reading order, column separation).
3. **Math / equations** (inline and display LaTeX accuracy).
4. **Header/footer noise** (running header/footer and page-number stripping).
5. **Speed & memory** (wall-clock latency, peak RSS).

## Constraints
- All benchmark scripts, fixtures/manifest, and scoring logic must be reproducible with a single command.
- Do not include proprietary or unlicensed third-party datasets.
- Follow Spec → TDD (Red → Green → Real E2E) → Local AI Review → Verify & Ship.
