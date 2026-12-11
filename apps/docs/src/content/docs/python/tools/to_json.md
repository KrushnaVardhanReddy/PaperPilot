---
title: "to_json"
description: "Python SDK reference for to_json."
sidebar:
  order: 28
---

**Category**: Conversion & Inspection

### What is this tool for
**Export a structured JSON representation of a PDF.**  
Serializes document pages, text blocks, and metadata into JSON.

---

### Inputs & Outputs

```python
to_json(pdf: bytes, document_name: str = "document.pdf") -> str
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `document_name` *(`str`, default: `"document.pdf"`)*: Logical document name included in the JSON output.

#### Returns
- `str` — JSON-encoded representation of the PDF.

---

### How to use

```python
import json
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

data = json.loads(paperpilot.to_json(pdf, document_name="document.pdf"))
print(data.keys())
```
