---
title: "extract_images"
description: "Python SDK reference for extract_images."
sidebar:
  order: 40
---

**Category**: Extraction & RAG

### What is this tool for
**Extract embedded images from a PDF to a directory.**  
Writes all embedded images found in the PDF into `output_dir` and returns their file paths.

---

### Inputs & Outputs

```python
extract_images(pdf: bytes, output_dir: str) -> list[str]
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `output_dir` *(`str`, required)*: Directory where extracted images will be saved.

#### Returns
- `list[str]` — List of extracted image file paths.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

image_paths = paperpilot.extract_images(pdf, "./extracted_images")
print("Extracted:", image_paths)
```
