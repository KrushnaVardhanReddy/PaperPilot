---
title: "burst"
description: "Python SDK reference for burst."
sidebar:
  order: 34
---

**Category**: Manipulation & Pages

### What is this tool for
**Burst a PDF into individual single-page files on disk.**  
Splits every page of the PDF into separate files inside `output_dir` and returns their paths.

---

### Inputs & Outputs

```python
burst(pdf: bytes, output_dir: str) -> list[str]
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `output_dir` *(`str`, required)*: Directory where single-page PDFs will be written.

#### Returns
- `list[str]` — List of generated file paths.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

files = paperpilot.burst(pdf, "./burst_pages")
print("Created:", files)
```
