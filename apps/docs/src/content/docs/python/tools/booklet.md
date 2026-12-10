---
title: "booklet"
description: "Python SDK reference for booklet."
sidebar:
  order: 42
---

**Category**: Manipulation & Pages

### What is this tool for
**Impose PDF pages into a printable booklet layout.**  
Reorders and pairs pages for double-sided booklet printing.

---

### Inputs & Outputs

```python
booklet(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — The booklet-imposed PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

booklet_pdf = paperpilot.booklet(pdf)
with open("booklet.pdf", "wb") as f:
    f.write(booklet_pdf)
```
