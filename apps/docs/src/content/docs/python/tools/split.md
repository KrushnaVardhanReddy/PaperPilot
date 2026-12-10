---
title: "split / split_bytes"
description: "Python SDK reference for split."
sidebar:
  order: 4
---

**Category**: Manipulation & Pages

### What is this tool for
**Split a PDF into multiple documents by 1-based page ranges.**  
Extracts one or more page ranges (such as `"1-3,4-6"`) into separate PDF byte buffers.

---

### Inputs & Outputs

```python
split(pdf: bytes, ranges: str) -> list[bytes]
split_bytes(pdf: bytes, ranges: str) -> list[bytes]
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `ranges` *(`str`, required)*: Comma-separated 1-based page ranges (e.g. `"1-2,3-4"`).

#### Returns
- `list[bytes]` — List of split PDF documents.

> **Note**: `split_bytes` is an explicit `_bytes` alias for `split` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

parts = paperpilot.split(pdf, "1-2,3-4")
for i, part in enumerate(parts, start=1):
    with open(f"part_{i}.pdf", "wb") as f:
        f.write(part)
```
