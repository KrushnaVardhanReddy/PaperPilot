# Tasks: 185-v012-bbox-citations

- [x] Step 1: Create `specs/185-v012-bbox-citations/spec.md` and `specs/185-v012-bbox-citations/tasks.md`
- [ ] Step 2 (RED): Write failing unit/integration tests for `bbox` output in `paperpilot-pdf` and `paperpilot-py`
- [ ] Step 3 (GREEN): Implement `BBox` and `include_bbox` in `paperpilot-pdf` (`to_tree`, `table`, `multiformat`)
- [ ] Step 3b (GREEN): Wire `include_bbox` through `paperpilot-cli`, `paperpilot-mcp`, `paperpilot-py`, `paperpilot-wasm`
- [ ] Step 4: Rebuild `paperpilot-py` in `/tmp/pp-lc-venv`, run `pytest`, `cargo test --workspace -j 4`, `graphify-rs build .`, commit & push to `feature/v0.12.0`
