---
title: "compress / compress_bytes"
description: "Python SDK reference for compress."
sidebar:
  order: 5
---

**Category**: Optimization & Repair

### What is this tool for
**Compress a PDF to reduce file size.**  
Optimizes streams and embedded resources using the specified compression level.

---

### Inputs & Outputs

```python
compress(pdf: bytes, level: str = "medium") -> bytes
compress_bytes(pdf: bytes, level: str = "medium") -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `level` *(`str`, default: `"medium"`)*: Compression level: `"low"`, `"medium"`, or `"high"`.

#### Returns
- `bytes` — The compressed PDF document.

> **Note**: `compress_bytes` is an explicit `_bytes` alias for `compress` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

compressed = paperpilot.compress(pdf, level="high")
with open("compressed.pdf", "wb") as f:
    f.write(compressed)
```
