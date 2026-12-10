---
title: "merge / merge_bytes"
description: "Python SDK reference for merge."
sidebar:
  order: 3
---

**Category**: Manipulation & Pages

### What is this tool for
**Merge multiple PDF documents into a single PDF.**  
Combines a sequence of PDF byte buffers in order, preserving pages, structure, and content.

---

### Inputs & Outputs

```python
merge(pdfs: list[bytes]) -> bytes
merge_bytes(pdfs: list[bytes]) -> bytes
```

#### Parameters
- `pdfs` *(`list[bytes]`, required)*: List of PDF documents as raw `bytes` to merge in order.

#### Returns
- `bytes` — The merged PDF document.

> **Note**: `merge_bytes` is an explicit `_bytes` alias for `merge` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("a.pdf", "rb") as f:
    pdf_a = f.read()
with open("b.pdf", "rb") as f:
    pdf_b = f.read()

merged = paperpilot.merge([pdf_a, pdf_b])
with open("merged.pdf", "wb") as f:
    f.write(merged)
```
