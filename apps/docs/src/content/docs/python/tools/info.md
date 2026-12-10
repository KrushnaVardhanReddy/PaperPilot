---
title: "info / info_bytes"
description: "Python SDK reference for info."
sidebar:
  order: 11
---

**Category**: Conversion & Inspection

### What is this tool for
**Inspect basic PDF metadata such as page count and PDF version.**  
Reads document-level structural information without modifying the PDF.

---

### Inputs & Outputs

```python
info(pdf: bytes) -> PdfInfo
info_bytes(pdf: bytes) -> PdfInfo
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `PdfInfo` — Dictionary with `page_count` (`int`) and `version` (`str`).

> **Note**: `info_bytes` is an explicit `_bytes` alias for `info` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

meta = paperpilot.info(pdf)
print(f"Pages: {meta['page_count']}, Version: {meta['version']}")
```
