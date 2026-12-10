---
title: "stamp"
description: "Python SDK reference for stamp."
sidebar:
  order: 51
---

**Category**: Manipulation & Pages

### What is this tool for
**Stamp an image onto PDF pages.**  
Overlays a base64-encoded image onto the pages of a PDF.

---

### Inputs & Outputs

```python
stamp(pdf: bytes, image_data: str) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `image_data` *(`str`, required)*: Base64-encoded image data string.

#### Returns
- `bytes` — The stamped PDF document.

---

### How to use

```python
import base64
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()
with open("logo.png", "rb") as img:
    img_b64 = base64.b64encode(img.read()).decode("ascii")

stamped = paperpilot.stamp(pdf, img_b64)
with open("stamped.pdf", "wb") as f:
    f.write(stamped)
```
