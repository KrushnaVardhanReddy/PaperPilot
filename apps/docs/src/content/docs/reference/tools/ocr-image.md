---
title: "ocr-image"
description: "Reference, CLI, MCP, and REST API commands for ocr-image (OCR Image)."
sidebar:
  order: 90
---

**Status**: ✅ Verified  |  **Added in**: `v0.8.0+`  |  **Format**: IMAGE $\to$ .text

### What it does
**Extract text directly from PNG/JPEG images using local OCR**

---

### CLI
`ocr-image` is invoked via `paperpilot ocr-image`:

```bash
paperpilot ocr-image \
  --input tests/e2e_fixtures/real/single_page.pdf \
  --output tests/e2e_fixtures/out/penta_e2e/ocr-image_out.text \
  --json
```

#### CLI Parameters
- `--input` *(string, required)*: Path to the input file.
- `--output` *(string, required)*: Path to the destination output file.
- `--json` *(flag, optional)*: Emit structured JSON execution result.

---

### MCP JSON-RPC
Invoke `ocr-image` via Model Context Protocol:

```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {
    "name": "ocr-image",
    "arguments": {
      "input": "tests/e2e_fixtures/real/single_page.pdf",
      "output": "tests/e2e_fixtures/out/penta_e2e/ocr-image_out.text"
    }
  },
  "id": 1
}
```

---

### REST API
Invoke the REST API endpoint `/api/v1/pdf/ocr-image`:

```bash
curl -s -X POST http://127.0.0.1:7823/api/v1/pdf/ocr-image \
  -H 'Content-Type: application/json' \
  -d '{
    "input": "tests/e2e_fixtures/real/single_page.pdf",
    "output": "tests/e2e_fixtures/out/penta_e2e/ocr-image_out.text"
  }'
```
