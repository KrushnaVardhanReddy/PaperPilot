---
title: "crop"
description: "Python SDK reference for crop."
sidebar:
  order: 21
---

**Category**: Manipulation & Pages

### What is this tool for
**Crop PDF page boxes by coordinates.**  
Sets the crop box on pages using `left`, `bottom`, `right`, and `top` coordinates in points.

---

### Inputs & Outputs

```python
crop(pdf: bytes, left: float, bottom: float, right: float, top: float) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `left` *(`float`, required)*: Left coordinate in points.
- `bottom` *(`float`, required)*: Bottom coordinate in points.
- `right` *(`float`, required)*: Right coordinate in points.
- `top` *(`float`, required)*: Top coordinate in points.

#### Returns
- `bytes` — The cropped PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

cropped = paperpilot.crop(pdf, left=36.0, bottom=36.0, right=576.0, top=756.0)
with open("cropped.pdf", "wb") as f:
    f.write(cropped)
```
