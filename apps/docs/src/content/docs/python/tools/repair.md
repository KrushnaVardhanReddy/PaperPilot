---
title: "repair / repair_bytes"
description: "Python SDK reference for repair."
sidebar:
  order: 12
---

**Category**: Optimization & Repair

### What is this tool for
**Repair a damaged or malformed PDF structure.**  
Rebuilds cross-reference tables and recovers readable objects from corrupted PDFs.

---

### Inputs & Outputs

```python
repair(pdf: bytes) -> bytes
repair_bytes(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — The repaired PDF document.

> **Note**: `repair_bytes` is an explicit `_bytes` alias for `repair` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("damaged.pdf", "rb") as f:
    pdf = f.read()

repaired = paperpilot.repair(pdf)
with open("repaired.pdf", "wb") as f:
    f.write(repaired)
```
