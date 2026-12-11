---
title: "watermark / watermark_bytes"
description: "Python SDK reference for watermark."
sidebar:
  order: 14
---

**Category**: Manipulation & Pages

### What is this tool for
**Stamp a text watermark across PDF pages.**  
Renders a customizable diagonal or angled text watermark with configurable opacity, font size, color, and page selection.

---

### Inputs & Outputs

```python
watermark(pdf: bytes, text: str, angle: float = 45.0, opacity: float = 0.2, font_size: float | None = None, color: str | None = None, pages: list[int] | None = None) -> bytes
watermark_bytes(pdf: bytes, text: str, angle: float = 45.0, opacity: float = 0.2, font_size: float | None = None, color: str | None = None, pages: list[int] | None = None) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `text` *(`str`, required)*: Watermark text to render.
- `angle` *(`float`, default: `45.0`)*: Rotation angle in degrees.
- `opacity` *(`float`, default: `0.2`)*: Opacity between `0.0` and `1.0`.
- `font_size` *(`float | None`, default: `None`)*: Optional font size in points.
- `color` *(`str | None`, default: `None`)*: Optional hex color string (e.g. `"#FF0000"`).
- `pages` *(`list[int] | None`, default: `None`)*: Optional list of 1-based page numbers. Applies to all pages when `None`.

#### Returns
- `bytes` — The watermarked PDF document.

> **Note**: `watermark_bytes` is an explicit `_bytes` alias for `watermark` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

watermarked = paperpilot.watermark(
    pdf,
    "DRAFT",
    angle=45.0,
    opacity=0.2,
    font_size=48.0,
    color="#FF0000",
    pages=[1],
)
with open("watermarked.pdf", "wb") as f:
    f.write(watermarked)
```
