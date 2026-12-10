---
title: "to_pdfa"
description: "Python SDK reference for to_pdfa."
sidebar:
  order: 53
---

**Category**: Conversion & Inspection

### What is this tool for
**Convert a PDF to archival PDF/A format.**  
Normalizes a PDF for long-term archival compliance.

---

### Inputs & Outputs

```python
to_pdfa(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — The PDF/A-compliant PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

pdfa_bytes = paperpilot.to_pdfa(pdf)
with open("archive.pdf", "wb") as f:
    f.write(pdfa_bytes)
```
