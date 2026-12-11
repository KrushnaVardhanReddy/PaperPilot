---
title: "invert_colors"
description: "Python SDK reference for invert_colors."
sidebar:
  order: 45
---

**Category**: Manipulation & Pages

### What is this tool for
**Invert PDF colors for dark-mode viewing.**  
Inverts page colors across the document.

---

### Inputs & Outputs

```python
invert_colors(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — The color-inverted PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

dark_mode = paperpilot.invert_colors(pdf)
with open("dark.pdf", "wb") as f:
    f.write(dark_mode)
```
