---
title: "rotate / rotate_bytes"
description: "Python SDK reference for rotate."
sidebar:
  order: 13
---

**Category**: Manipulation & Pages

### What is this tool for
**Rotate all or selected pages in a PDF.**  
Applies a clockwise rotation in degrees to all pages or a specified list of 1-based pages.

---

### Inputs & Outputs

```python
rotate(pdf: bytes, degrees: int, pages: list[int] | None = None) -> bytes
rotate_bytes(pdf: bytes, degrees: int, pages: list[int] | None = None) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `degrees` *(`int`, required)*: Rotation angle in degrees (e.g. `90`, `180`, `270`).
- `pages` *(`list[int] | None`, default: `None`)*: Optional list of 1-based page numbers to rotate. Rotates all pages when `None`.

#### Returns
- `bytes` — The rotated PDF document.

> **Note**: `rotate_bytes` is an explicit `_bytes` alias for `rotate` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

rotated = paperpilot.rotate(pdf, 90, pages=[1])
with open("rotated.pdf", "wb") as f:
    f.write(rotated)
```
