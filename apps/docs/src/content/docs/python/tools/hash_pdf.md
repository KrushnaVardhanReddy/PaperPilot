---
title: "hash_pdf"
description: "Python SDK reference for hash_pdf."
sidebar:
  order: 33
---

**Category**: Conversion & Inspection

### What is this tool for
**Compute the cryptographic hash of a PDF file on disk.**  
Reads a PDF file from `input_path` and returns its cryptographic digest string.

---

### Inputs & Outputs

```python
hash_pdf(input_path: str) -> str
```

#### Parameters
- `input_path` *(`str`, required)*: Filesystem path to the PDF file.

#### Returns
- `str` — Hexadecimal cryptographic hash string.

---

### How to use

```python
import paperpilot

digest = paperpilot.hash_pdf("document.pdf")
print("SHA-256:", digest)
```
