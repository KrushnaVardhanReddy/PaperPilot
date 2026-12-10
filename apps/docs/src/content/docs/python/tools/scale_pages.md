---
title: "scale_pages"
description: "Python SDK reference for scale_pages."
sidebar:
  order: 31
---

**Category**: Manipulation & Pages

### What is this tool for
**Resize and scale PDF pages to a target paper size.**  
Scales page content to standard paper sizes (such as A4 or Letter) with aspect-ratio and centering options.

---

### Inputs & Outputs

```python
scale_pages(pdf: bytes, target_size: str = "A4", scale_factor: float = 1.0, maintain_aspect_ratio: bool = True, center_content: bool = True) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `target_size` *(`str`, default: `"A4"`)*: Target paper size (e.g. `"A4"`, `"Letter"`).
- `scale_factor` *(`float`, default: `1.0`)*: Scaling multiplier.
- `maintain_aspect_ratio` *(`bool`, default: `True`)*: Preserve original aspect ratio.
- `center_content` *(`bool`, default: `True`)*: Center scaled content on the target page.

#### Returns
- `bytes` — The scaled PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

scaled = paperpilot.scale_pages(pdf, target_size="A4", scale_factor=1.0)
with open("scaled.pdf", "wb") as f:
    f.write(scaled)
```
