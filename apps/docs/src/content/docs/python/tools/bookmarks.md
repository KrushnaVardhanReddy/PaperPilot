---
title: "bookmarks"
description: "Python SDK reference for bookmarks."
sidebar:
  order: 26
---

**Category**: Extraction & RAG

### What is this tool for
**Extract the bookmark outline from a PDF.**  
Reads the hierarchical table of contents / bookmarks from a PDF.

---

### Inputs & Outputs

```python
bookmarks(pdf: bytes) -> str
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `str` — JSON-encoded bookmark outline.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

outline = paperpilot.bookmarks(pdf)
print(outline)
```
