---
title: "cleanup"
description: "Python SDK reference for cleanup."
sidebar:
  order: 38
---

**Category**: Optimization & Repair

### What is this tool for
**Clean up unused objects and streams in a PDF.**  
Removes unreferenced objects and redundant structures according to the sensitivity level.

---

### Inputs & Outputs

```python
cleanup(pdf: bytes, sensitivity: int = 1) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `sensitivity` *(`int`, default: `1`)*: Cleanup aggressiveness level.

#### Returns
- `bytes` — The cleaned PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

cleaned = paperpilot.cleanup(pdf, sensitivity=2)
with open("cleaned.pdf", "wb") as f:
    f.write(cleaned)
```
