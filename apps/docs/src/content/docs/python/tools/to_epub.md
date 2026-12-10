---
title: "to_epub"
description: "Python SDK reference for to_epub."
sidebar:
  order: 52
---

**Category**: Conversion & Inspection

### What is this tool for
**Convert a PDF to EPUB format.**  
Extracts document content and packages it as an EPUB e-book.

---

### Inputs & Outputs

```python
to_epub(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — The generated EPUB file as `bytes`.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

epub_bytes = paperpilot.to_epub(pdf)
with open("document.epub", "wb") as f:
    f.write(epub_bytes)
```
