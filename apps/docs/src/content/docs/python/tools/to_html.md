---
title: "to_html"
description: "Python SDK reference for to_html."
sidebar:
  order: 27
---

**Category**: Conversion & Inspection

### What is this tool for
**Render PDF content to HTML.**  
Converts a PDF into HTML with optional styling presets or custom CSS.

---

### Inputs & Outputs

```python
to_html(pdf: bytes, preset: str | None = None, custom_css: str | None = None) -> str
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `preset` *(`str | None`, default: `None`)*: Optional styling preset name (e.g. `"clean"`).
- `custom_css` *(`str | None`, default: `None`)*: Optional custom CSS string to inject.

#### Returns
- `str` — Rendered HTML string.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

html = paperpilot.to_html(pdf, preset="clean", custom_css="body { font-family: sans-serif; }")
with open("document.html", "w", encoding="utf-8") as f:
    f.write(html)
```
