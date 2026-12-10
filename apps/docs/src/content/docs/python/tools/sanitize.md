---
title: "sanitize / sanitize_bytes"
description: "Python SDK reference for sanitize."
sidebar:
  order: 16
---

**Category**: Security & Redaction

### What is this tool for
**Strip sensitive metadata, scripts, attachments, thumbnails, and private data from a PDF.**  
Cleanses a PDF of potentially sensitive or active content before sharing.

---

### Inputs & Outputs

```python
sanitize(pdf: bytes, remove_metadata: bool = True, remove_attachments: bool = True, remove_scripts: bool = True, remove_thumbnails: bool = True, remove_private_data: bool = True) -> bytes
sanitize_bytes(pdf: bytes, remove_metadata: bool = True, remove_attachments: bool = True, remove_scripts: bool = True, remove_thumbnails: bool = True, remove_private_data: bool = True) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `remove_metadata` *(`bool`, default: `True`)*: Remove document metadata.
- `remove_attachments` *(`bool`, default: `True`)*: Remove embedded file attachments.
- `remove_scripts` *(`bool`, default: `True`)*: Remove JavaScript actions.
- `remove_thumbnails` *(`bool`, default: `True`)*: Remove embedded page thumbnails.
- `remove_private_data` *(`bool`, default: `True`)*: Remove private application data.

#### Returns
- `bytes` — The sanitized PDF document.

> **Note**: `sanitize_bytes` is an explicit `_bytes` alias for `sanitize` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

clean = paperpilot.sanitize(pdf, remove_metadata=True, remove_scripts=True)
with open("sanitized.pdf", "wb") as f:
    f.write(clean)
```
