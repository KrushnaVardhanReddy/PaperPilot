---
title: "pdf_diff"
description: "Reference, CLI, MCP, and REST API commands for pdf_diff (Structural PDF Diff)."
sidebar:
  order: 90
---

**Status**: ✅ Verified  |  **Added in**: `v0.8.0+`  |  **Format**: PDF $\to$ .json

### What it does
**Compare two PDFs structurally at the page and line level**

---

### CLI
`pdf_diff` is invoked via `paperpilot diff`:

```bash
paperpilot diff \
  --input tests/e2e_fixtures/real/single_page.pdf \
  --output tests/e2e_fixtures/out/penta_e2e/pdf_diff_out.json \
  --json
```

#### CLI Parameters
- `--input` *(string, required)*: Path to the input file.
- `--output` *(string, required)*: Path to the destination output file.
- `--json` *(flag, optional)*: Emit structured JSON execution result.

---

### MCP JSON-RPC
Invoke `pdf_diff` via Model Context Protocol:

```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {
    "name": "pdf_diff",
    "arguments": {
      "input": "tests/e2e_fixtures/real/single_page.pdf",
      "output": "tests/e2e_fixtures/out/penta_e2e/pdf_diff_out.json"
    }
  },
  "id": 1
}
```

---

### REST API
Invoke the REST API endpoint `/api/v1/pdf/diff`:

```bash
curl -s -X POST http://127.0.0.1:7823/api/v1/pdf/diff \
  -H 'Content-Type: application/json' \
  -d '{
    "input": "tests/e2e_fixtures/real/single_page.pdf",
    "output": "tests/e2e_fixtures/out/penta_e2e/pdf_diff_out.json"
  }'
```
