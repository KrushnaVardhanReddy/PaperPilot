# Spec-TDD-LocalAIReview Process

For every feature or bug fix in PaperPilot, follow this exact loop before pushing:

1. **Spec (`specs/NNN-<slug>/`)**
   - Author `spec.md` (goal, architecture, constraints) and `task.md` (checklist).
2. **TDD (Red → Green)**
   - **RED**: Write failing unit/integration tests using real fixtures where applicable.
   - **GREEN**: Implement the minimal pure-Rust fix (0 new dependencies unless approved).
   - **E2E**: Run real CLI/SDK/UI output checks on the target fixtures (not just unit tests).
3. **Local AI Review**
   - Spawn a read-only reviewer subagent on `git diff` + new files (CodeRabbit-style: bugs, panics, `is_finite()`, edge cases, regressions, performance).
   - Fix all valid critical/high-impact findings and re-run tests.
4. **Verify & Ship**
   - Always pass `-j 4` (`CARGO_BUILD_JOBS=4`) for local Cargo builds/tests (8 GB RAM constraint).
   - Run the affected crate's full `--lib` suite before pushing (enforced locally by `.git/hooks/pre-push`).
   - Update `task.md` checkboxes, commit cleanly, and push.

## Standard Local AI Review Prompt Template

Use this prompt when spawning the read-only reviewer subagent in Step 3:

```text
Perform a thorough, read-only local code review of all uncommitted changes in the workspace (`git status`, `git diff`, and any untracked files). Do NOT modify, write, or format any files.

Audit strictly for high-impact Rust and domain-specific issues:

1. **Panics & Arithmetic Safety**:
   - Unchecked slice indexing (`[i]`), `.unwrap()` / `.expect()` on untrusted PDF inputs, `as` numeric casts that can truncate or wrap, and `f32`/`f64` hazards (`NaN` comparisons via `partial_cmp().unwrap()`, division by zero, `INF` bounding boxes).
2. **PDF & Geometry Edge Cases**:
   - Empty PDFs, 0-span pages, rotated pages (`/Rotate` 90/180/270 or non-zero `MediaBox` origins), non-table pages, overlapping/degenerate spans, and very large pages (memory/quadratic blowup).
3. **Regressions & Contract Consistency**:
   - Verify exact behavioral parity across options (e.g., `include_bbox = false`, `pages` filtering, re-indexing, and `bbox_citation` coordinate spaces).
4. **Performance & Ownership**:
   - Redundant page passes (e.g., calling `extract_spans` more than once per page), unnecessary `.clone()`s inside hot loops, and avoidable heap allocations.
5. **Idiomatic Rust & Maintainability**:
   - Error propagation (`?` vs. silent swallowing), overly complex state machines, and unclear invariants (skip formatting or clippy-style nitpicks).
6. **Svelte / TypeScript / UI (when frontend files change)**:
   - Svelte 5 runes reactivity (`$state`, `$derived`, `$effect`), missing control-to-context wiring (e.g., `OperationsPanel.svelte` → `operationArgsBuilder.ts`), TypeScript type mismatches, null/empty/loading states, and keyboard/hover accessibility.

Output structured Markdown with exact `file:line` references:
- **Walkthrough & Summary** (concise architectural overview of the changes)
- **Critical Issues & Bugs** (`file:line`, failure mode / trigger, and concrete `Suggested Fix` diff)
- **Performance & Rust Suggestions** (`file:line`, impact, and `Suggested Fix` diff)
- **Looks Good** (solid patterns or edge cases already handled well)
```
