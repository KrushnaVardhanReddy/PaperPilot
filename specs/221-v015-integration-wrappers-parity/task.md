# Task 221: v0.15.0 Integration Wrapper Parity

- [ ] **Phase 1: Spec** — Author `spec.md` and `task.md`
- [ ] **Phase 2: TDD (Red)** — Add failing tests in `langchain-paperpilot`, `llama-index-readers-paperpilot`, and `haystack-paperpilot` for `include_bbox`, `pages`, `split_pages`, `extract_math`, and `extract_figures`
- [ ] **Phase 3: TDD (Green)** — Forward all options and map returned metadata/content in each wrapper
- [ ] **Phase 4: Real E2E & Unit Tests** — Run pytest suites for all three integration packages against real PDFs
- [ ] **Phase 5: Local AI Review** — Run read-only `research` subagent on `git diff` + new files; fix valid critical/high-impact findings
- [ ] **Phase 6: Verify & Ship** — Re-run tests after final edit, update `task.md`, commit, and push
