---
title: "nup"
description: "Python SDK reference for nup."
sidebar:
  order: 47
---

**Category**: Manipulation & Pages

### What is this tool for
**Arrange multiple PDF pages onto a single sheet.**  
Combines `pages_per_sheet` pages onto each output page.

---

### Inputs & Outputs

```python
nup(pdf: bytes, pages_per_sheet: int = 2) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `pages_per_sheet` *(`int`, default: `2`)*: Number of input pages placed per output sheet.

#### Returns
- `bytes` — The N-up imposed PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

two_up = paperpilot.nup(pdf, pages_per_sheet=2)
with open("two_up.pdf", "wb") as f:
    f.write(two_up)
```
