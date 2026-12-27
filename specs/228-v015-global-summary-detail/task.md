# Task 228: Global `summary` and `detail` Support

- [x] Create `spec.md` and `task.md`
- [ ] Add `--summary` and `--detail` to `paperpilot-cli/src/cli.rs` and `paperpilot-cli/src/lib.rs` with unit tests
- [ ] Add `summary` / `detail` handling in `paperpilot-mcp/src/server.rs`
- [ ] Add `summary?: boolean` and `detail?: boolean` to `OperationContext` in `apps/desktop/src/lib/services/operationArgsBuilder.ts`
- [ ] Document `--summary` and `--detail` in `apps/docs/src/content/docs/getting-started/cli-guide.md`
- [ ] Run `cargo test -p paperpilot-cli --lib -j 4` and `cargo check -p paperpilot-mcp -p paperpilot-py -j 4`
