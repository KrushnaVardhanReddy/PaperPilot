---
title: "page_numbers"
description: "Python SDK reference for page_numbers."
sidebar:
  order: 30
---

**Category**: Manipulation & Pages

### What is this tool for
**Add formatted page numbers to a PDF.**  
Stamps page numbers at the specified position using a format template.

---

### Inputs & Outputs

```python
page_numbers(pdf: bytes, position: str = "bottom-center", format: str = "{n}/{total}") -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `position` *(`str`, default: `"bottom-center"`)*: Placement position (e.g. `"bottom-center"`, `"top-right"`).
- `format` *(`str`, default: `"{n}/{total}"`)*: Format string supporting `{n}` and `{total}` placeholders.

#### Returns
- `bytes` — The PDF with page numbers added.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

numbered = paperpilot.page_numbers(pdf, position="bottom-center", format="{n}/{total}")
with open("numbered.pdf", "wb") as f:
    f.write(numbered)
```
