---
title: "flatten"
description: "Python SDK reference for flatten."
sidebar:
  order: 17
---

**Category**: Manipulation & Pages

### What is this tool for
**Flatten form fields and annotations into static page content.**  
Bakes interactive AcroForm fields and annotations directly into the PDF page appearance.

---

### Inputs & Outputs

```python
flatten(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — The flattened PDF document.

---

### How to use

```python
import paperpilot

with open("form.pdf", "rb") as f:
    pdf = f.read()

flattened = paperpilot.flatten(pdf)
with open("flattened.pdf", "wb") as f:
    f.write(flattened)
```
