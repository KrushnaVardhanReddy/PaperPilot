# Task Checklist: Spec 227 — PII Redaction Summary & Disclaimer

- [x] **TDD Red**: Add failing unit tests in `paperpilot-pdf` for `RedactionSummary` (`to_human_summary`, category counts, disclaimer note).
- [x] **Core (`paperpilot-pdf`)**: Implement `RedactionSummary` in `paperpilot-pdf/src/operations/redact.rs` and track applied redactions.
- [x] **CLI (`paperpilot-cli`)**: Output the "what was found and removed" summary + disclaimer in `paperpilot-cli/src/commands/group_b.rs`.
- [x] **MCP (`paperpilot-mcp`)**: Include `summary` in `pdf_redact` response in `paperpilot-mcp/src/server.rs`.
- [x] **Python (`paperpilot-py`)**: Expose summary in `paperpilot-py/src/lib.rs` (`redact_with_summary`).
- [x] **Docs (`apps/docs`)**: Update `redact.md`.
- [x] **Verify**: Run `cargo test -p paperpilot-pdf --lib -j 4`, `cargo check --workspace -j 4`, `graphify-rs build .`.
