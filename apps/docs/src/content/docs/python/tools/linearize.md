---
title: "linearize"
description: "Python SDK reference for linearize."
sidebar:
  order: 37
---

**Category**: Optimization & Repair

### What is this tool for
**Linearize a PDF for fast web viewing.**  
Reorganizes PDF objects so the first page can be rendered before the entire file finishes downloading.

---

### Inputs & Outputs

```python
linearize(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — The linearized PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

web_ready = paperpilot.linearize(pdf)
with open("web_ready.pdf", "wb") as f:
    f.write(web_ready)
```
