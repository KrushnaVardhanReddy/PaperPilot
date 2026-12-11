---
title: "dedup_streams"
description: "Python SDK reference for dedup_streams."
sidebar:
  order: 43
---

**Category**: Optimization & Repair

### What is this tool for
**Deduplicate identical PDF content streams.**  
Identifies duplicate content streams and replaces them with shared references to shrink file size.

---

### Inputs & Outputs

```python
dedup_streams(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — The deduplicated PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

deduped = paperpilot.dedup_streams(pdf)
with open("deduped.pdf", "wb") as f:
    f.write(deduped)
```
