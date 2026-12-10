---
title: "extract_patterns"
description: "Python SDK reference for extract_patterns."
sidebar:
  order: 44
---

**Category**: Extraction & RAG

### What is this tool for
**Extract regex pattern matches from PDF text.**  
Runs a regular expression against the PDF text and returns matching results.

---

### Inputs & Outputs

```python
extract_patterns(pdf: bytes, pattern: str) -> str
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `pattern` *(`str`, required)*: Regular expression pattern to match.

#### Returns
- `str` — JSON-encoded string of pattern matches.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

emails = paperpilot.extract_patterns(
    pdf,
    r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}",
)
print(emails)
```
