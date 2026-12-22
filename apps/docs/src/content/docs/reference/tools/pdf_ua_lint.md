---
title: "pdf_ua_lint"
description: "Reference, CLI, MCP, and REST API commands for pdf_ua_lint (PDF/UA Accessibility Linter)."
sidebar:
  order: 90
---

**Status**: ✅ Verified  |  **Added in**: `v0.8.0+`  |  **Format**: PDF $\to$ .json

### What it does
**Audit a PDF against PDF/UA-1 (ISO 14289-1) accessibility requirements**

---

### CLI
`pdf_ua_lint` is invoked via `paperpilot ua-lint`:

```bash
paperpilot ua-lint \
  --input tests/e2e_fixtures/real/single_page.pdf \
  --output tests/e2e_fixtures/out/penta_e2e/pdf_ua_lint_out.json \
  --json
```

#### CLI Parameters
- `--input` *(string, required)*: Path to the input file.
- `--output` *(string, required)*: Path to the destination output file.
- `--json` *(flag, optional)*: Emit structured JSON execution result.

---

### MCP JSON-RPC
Invoke `pdf_ua_lint` via Model Context Protocol:

```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {
    "name": "pdf_ua_lint",
    "arguments": {
      "input": "tests/e2e_fixtures/real/single_page.pdf",
      "output": "tests/e2e_fixtures/out/penta_e2e/pdf_ua_lint_out.json"
    }
  },
  "id": 1
}
```

---

### REST API
Invoke the REST API endpoint `/api/v1/pdf/ua-lint`:

```bash
curl -s -X POST http://127.0.0.1:7823/api/v1/pdf/ua-lint \
  -H 'Content-Type: application/json' \
  -d '{
    "input": "tests/e2e_fixtures/real/single_page.pdf",
    "output": "tests/e2e_fixtures/out/penta_e2e/pdf_ua_lint_out.json"
  }'
```
