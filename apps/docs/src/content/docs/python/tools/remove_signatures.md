---
title: "remove_signatures"
description: "Python SDK reference for remove_signatures."
sidebar:
  order: 49
---

**Category**: Security & Redaction

### What is this tool for
**Strip digital signatures from a PDF.**  
Removes digital signature fields and cryptographic signature dictionaries.

---

### Inputs & Outputs

```python
remove_signatures(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — The PDF without digital signatures.

---

### How to use

```python
import paperpilot

with open("signed.pdf", "rb") as f:
    pdf = f.read()

unsigned = paperpilot.remove_signatures(pdf)
with open("unsigned.pdf", "wb") as f:
    f.write(unsigned)
```
