---
title: "to_tree"
description: "Reference, CLI, MCP, and REST API commands for to_tree (Document to Tree)."
sidebar:
  order: 90
---

**Status**: ✅ Verified  |  **Added in**: `v0.8.0+`  |  **Format**: PDF $\to$ .json

### What it does
**Build a deterministic hierarchical bookmark and heading tree index with page ranges and token estimates for vectorless RAG.**

---

### CLI
`to_tree` is invoked via `paperpilot to-tree`:

```bash
paperpilot to-tree \
  --input tests/e2e_fixtures/real/single_page.pdf \
  --output tests/e2e_fixtures/out/penta_e2e/to_tree_out.json \
  --json
```

#### CLI Parameters
- `--input` *(string, required)*: Path to the input file.
- `--output` *(string, required)*: Path to the destination output file.
- `--include-bbox` *(flag, optional)*: *(v0.13.0+, Spec 200)* Include bounding-box citations (`bbox: { page, x, y, w, h }`) in the JSON tree output.
- `--json` *(flag, optional)*: Emit structured JSON execution result.

---

### MCP JSON-RPC
Invoke `to_tree` via Model Context Protocol:

```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {
    "name": "to_tree",
    "arguments": {
      "input": "tests/e2e_fixtures/real/single_page.pdf",
      "output": "tests/e2e_fixtures/out/penta_e2e/to_tree_out.json"
    }
  },
  "id": 1
}
```

---

### REST API
Invoke the REST API endpoint `/api/v1/pdf/to-tree`:

```bash
curl -s -X POST http://127.0.0.1:7823/api/v1/pdf/to-tree \
  -H 'Content-Type: application/json' \
  -d '{
    "input": "tests/e2e_fixtures/real/single_page.pdf",
    "output": "tests/e2e_fixtures/out/penta_e2e/to_tree_out.json"
  }'
```

---

### Options
- `include_counts` (`bool`, default: `false`): *(v0.15.0+, Spec 220)* When `true`, populates `equation_count`, `table_count`, and `figure_count` on each tree node for its page range.
