---
title: "validate"
description: "Python SDK reference for validate."
sidebar:
  order: 32
---

**Category**: Conversion & Inspection

### What is this tool for
**Validate PDF structure and compliance.**  
Checks PDF structural integrity and returns a validation report dictionary.

---

### Inputs & Outputs

```python
validate(pdf: bytes) -> dict[str, Any]
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `dict[str, Any]` — Validation result dictionary.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

report = paperpilot.validate(pdf)
print(report)
```
