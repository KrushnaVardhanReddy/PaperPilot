---
title: "set_metadata"
description: "Python SDK reference for set_metadata."
sidebar:
  order: 29
---

**Category**: Conversion & Inspection

### What is this tool for
**Update PDF document metadata fields.**  
Sets title, author, subject, and keywords in the PDF info dictionary.

---

### Inputs & Outputs

```python
set_metadata(pdf: bytes, title: str | None = None, author: str | None = None, subject: str | None = None, keywords: str | None = None) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `title` *(`str | None`, default: `None`)*: Document title.
- `author` *(`str | None`, default: `None`)*: Document author.
- `subject` *(`str | None`, default: `None`)*: Document subject.
- `keywords` *(`str | None`, default: `None`)*: Comma-separated keywords.

#### Returns
- `bytes` — The PDF with updated metadata.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

updated = paperpilot.set_metadata(
    pdf,
    title="Annual Report",
    author="Jane Doe",
    subject="Finance",
    keywords="2026, report",
)
with open("updated.pdf", "wb") as f:
    f.write(updated)
```
