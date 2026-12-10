---
title: "bates"
description: "Python SDK reference for bates."
sidebar:
  order: 35
---

**Category**: Manipulation & Pages

### What is this tool for
**Apply Bates numbering to PDF pages.**  
Stamps sequential Bates numbers with configurable prefix, zero-padding, and position.

---

### Inputs & Outputs

```python
bates(pdf: bytes, start_number: int = 1, prefix: str = "", padding: int = 6, position: str = "bottom-right") -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `start_number` *(`int`, default: `1`)*: Starting Bates number.
- `prefix` *(`str`, default: `""`)*: Optional string prefix (e.g. `"EX-"`).
- `padding` *(`int`, default: `6`)*: Zero-padding width for the number.
- `position` *(`str`, default: `"bottom-right"`)*: Placement position on the page.

#### Returns
- `bytes` — The Bates-numbered PDF document.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

bates_pdf = paperpilot.bates(pdf, start_number=1, prefix="EX-", padding=6)
with open("bates.pdf", "wb") as f:
    f.write(bates_pdf)
```
