---
title: "header_footer"
description: "Python SDK reference for header_footer."
sidebar:
  order: 36
---

**Category**: Manipulation & Pages

### What is this tool for
**Add header or footer text to PDF pages.**  
Stamps custom text at the specified header or footer position across all pages.

---

### Inputs & Outputs

```python
header_footer(pdf: bytes, text: str, position: str = "bottom-center") -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `text` *(`str`, required)*: Header or footer text to render.
- `position` *(`str`, default: `"bottom-center"`)*: Placement position (e.g. `"top-right"`, `"bottom-center"`).

#### Returns
- `bytes` — The PDF with header/footer text added.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

updated = paperpilot.header_footer(pdf, text="Confidential", position="top-right")
with open("with_header.pdf", "wb") as f:
    f.write(updated)
```
