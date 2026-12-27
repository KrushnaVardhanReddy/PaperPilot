# Spec 228: Global `summary` and `detail` Support Across All Interfaces

## Overview
Add global `--summary` and `--detail` flags/options across PaperPilot's CLI, MCP server, Desktop UI operation args builder, and documentation so users and agents can request concise summaries and/or detailed step-by-step breakdowns of operations consistently.

## Requirements
1. **CLI (`paperpilot-cli`)**:
   - Add global `#[arg(long, global = true, default_value_t = false)] pub summary: bool` and `#[arg(long, global = true, default_value_t = false)] pub detail: bool` to `Cli` in `paperpilot-cli/src/cli.rs` (next to `json`).
   - In `paperpilot-cli/src/lib.rs` (`CommandResult` / `CliOutputPayload`), add optional `summary: Option<String>` and `details: Option<Vec<String>>` (`#[serde(skip_serializing_if = "Option::is_none")]`), populated when `cli.summary` or `cli.detail` is set, and printed in both `--json` and text modes.
2. **MCP (`paperpilot-mcp`)**:
   - In `paperpilot-mcp/src/server.rs`, handle optional `summary: true` and `detail: true` arguments in `execute_call_tool` / `OperationResult` so that when `summary: true` or `detail: true` is passed, the returned result includes `summary` / `details` metadata.
3. **Desktop UI (`apps/desktop`)**:
   - In `apps/desktop/src/lib/services/operationArgsBuilder.ts`, add `summary?: boolean` and `detail?: boolean` to `OperationContext` and forward them in `buildOperationArgs` when enabled.
4. **Docs (`apps/docs`)**:
   - Document `--summary` and `--detail` in `apps/docs/src/content/docs/getting-started/cli-guide.md`.

## Verification
- `cargo test -p paperpilot-cli --lib -j 4`
- `cargo check -p paperpilot-mcp -p paperpilot-py -j 4`
