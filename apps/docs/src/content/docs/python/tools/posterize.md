---
title: "posterize"
description: "Python SDK reference for posterize."
sidebar:
  order: 48
---

**Category**: Manipulation & Pages

### What is this tool for
**Split large PDF pages across multiple smaller sheets.**  
Tiles oversized pages onto multiple sheets of `sheet_size` for poster printing.

---

### Inputs & Outputs

```python
posterize(pdf: bytes, sheet_size: str = "A4") -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `sheet_size` *(`str`, default: `"A4"`)*: Target sheet size (e.g. `"A4"`, `"Letter"`).

#### Returns
- `bytes` — The posterized PDF document.

---

### How to use

```python
import paperpilot

with open("blueprint.pdf", "rb") as f:
    pdf = f.read()

poster = paperpilot.posterize(pdf, sheet_size="A4")
with open("poster.pdf", "wb") as f:
    f.write(poster)
```
