---
title: "auto_rotate"
description: "Python SDK reference for auto_rotate."
sidebar:
  order: 41
---

**Category**: Manipulation & Pages

### What is this tool for
**Automatically detect and fix page orientation.**  
Analyzes text orientation on each page and rotates pages so they read upright.

---

### Inputs & Outputs

```python
auto_rotate(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — The orientation-corrected PDF document.

---

### How to use

```python
import paperpilot

with open("scanned.pdf", "rb") as f:
    pdf = f.read()

fixed = paperpilot.auto_rotate(pdf)
with open("fixed.pdf", "wb") as f:
    f.write(fixed)
```
