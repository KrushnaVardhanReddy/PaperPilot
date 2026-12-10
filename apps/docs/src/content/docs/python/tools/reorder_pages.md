---
title: "reorder_pages"
description: "Python SDK reference for reorder_pages."
sidebar:
  order: 19
---

**Category**: Manipulation & Pages

### What is this tool for
**Reorder pages in a PDF according to a 1-based index list.**  
Rearranges the pages of a PDF into the exact sequence specified by `order`.

---

### Inputs & Outputs

```python
reorder_pages(pdf: bytes, order: list[int]) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `order` *(`list[int]`, required)*: New 1-based page order (e.g. `[3, 1, 2]`).

#### Returns
- `bytes` — The reordered PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

reordered = paperpilot.reorder_pages(pdf, [3, 1, 2])
with open("reordered.pdf", "wb") as f:
    f.write(reordered)
```
