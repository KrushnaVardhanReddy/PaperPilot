# Spec 221: v0.15.0 Integration Wrapper Parity

## Goal
Bring the three Python RAG integration wrappers (`langchain-paperpilot`, `llama-index-readers-paperpilot`, and `haystack-paperpilot`) to full feature parity with `paperpilot-py`:
- Forward `include_bbox`, `pages`, `split_pages`, `extract_math`, and `extract_figures` options across all three wrappers.
- Ensure metadata and document chunking preserve bounding boxes, page numbers, equations, and figure captions consistently.

## Constraints
- Maintain backward compatibility with existing wrapper signatures and defaults.
- Test against `paperpilot-py` wheel/bindings on real PDF fixtures.
- Follow Spec → TDD (Red → Green → Real E2E) → Local AI Review → Verify & Ship.
