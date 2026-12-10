---
title: "merge_alternate"
description: "Python SDK reference for merge_alternate."
sidebar:
  order: 46
---

**Category**: Manipulation & Pages

### What is this tool for
**Interleave pages from two PDFs.**  
Alternates pages from `pdf_a` and `pdf_b` (useful for combining front and back scans).

---

### Inputs & Outputs

```python
merge_alternate(pdf_a: bytes, pdf_b: bytes) -> bytes
```

#### Parameters
- `pdf_a` *(`bytes`, required)*: First PDF document as raw `bytes`.
- `pdf_b` *(`bytes`, required)*: Second PDF document as raw `bytes`.

#### Returns
- `bytes` — The interleaved PDF document.

---

### How to use

```python
import paperpilot

with open("fronts.pdf", "rb") as f:
    fronts = f.read()
with open("backs.pdf", "rb") as f:
    backs = f.read()

interleaved = paperpilot.merge_alternate(fronts, backs)
with open("interleaved.pdf", "wb") as f:
    f.write(interleaved)
```
