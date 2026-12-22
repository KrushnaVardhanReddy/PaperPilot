---
title: "pdf_fingerprint"
description: "Reference, CLI, MCP, and REST API commands for pdf_fingerprint (PDF Steganographic Fingerprint)."
sidebar:
  order: 90
---

**Status**: ✅ Verified  |  **Added in**: `v0.8.0+`  |  **Format**: PDF $\to$ .pdf

### What it does
**Embed or extract an invisible HMAC-SHA256 recipient fingerprint in a PDF**

---

### CLI
`pdf_fingerprint` is invoked via `paperpilot pdf-fingerprint`:

```bash
paperpilot pdf-fingerprint \
  --input tests/e2e_fixtures/real/single_page.pdf \
  --output tests/e2e_fixtures/out/penta_e2e/pdf_fingerprint_out.pdf \
  --json
```

> **Note**: The CLI currently embeds only the default recipient (`"default"`) without a secret (no HMAC tag) and does not support extraction. For recipient-specific embedding and extraction, use the MCP tool with `recipient_id`, `secret`, and `mode`.

#### CLI Parameters
- `--input` *(string, required)*: Path to the input file.
- `--output` *(string, required)*: Path to the destination output file.
- `--json` *(flag, optional)*: Emit structured JSON execution result.

---

### MCP JSON-RPC
Invoke `pdf_fingerprint` via Model Context Protocol:

```json
{
  "jsonrpc": "2.0",
  "method": "tools/call",
  "params": {
    "name": "pdf_fingerprint",
    "arguments": {
      "input": "tests/e2e_fixtures/real/single_page.pdf",
      "output": "tests/e2e_fixtures/out/penta_e2e/pdf_fingerprint_out.pdf"
    }
  },
  "id": 1
}
```

---

### REST API
Invoke the REST API endpoint `/api/v1/pdf/fingerprint`:

```bash
curl -s -X POST http://127.0.0.1:7823/api/v1/pdf/fingerprint \
  -H 'Content-Type: application/json' \
  -d '{
    "input": "tests/e2e_fixtures/real/single_page.pdf",
    "output": "tests/e2e_fixtures/out/penta_e2e/pdf_fingerprint_out.pdf"
  }'
```
