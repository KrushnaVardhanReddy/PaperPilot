---
title: "compare"
description: "Python SDK reference for compare."
sidebar:
  order: 22
---

**Category**: Conversion & Inspection

### What is this tool for
**Compare two PDFs and return differing page numbers.**  
Detects visual or content differences between two PDF documents and reports which pages differ.

---

### Inputs & Outputs

```python
compare(pdf_a: bytes, pdf_b: bytes) -> CompareResult
```

#### Parameters
- `pdf_a` *(`bytes`, required)*: First PDF document as raw `bytes`.
- `pdf_b` *(`bytes`, required)*: Second PDF document as raw `bytes`.

#### Returns
- `CompareResult` — Dictionary with `diff_detected` (`bool`) and `pages` (`list[int]`).

---

### How to use

```python
import paperpilot

with open("a.pdf", "rb") as f:
    pdf_a = f.read()
with open("b.pdf", "rb") as f:
    pdf_b = f.read()

diff = paperpilot.compare(pdf_a, pdf_b)
print(diff["diff_detected"], diff["pages"])
```
