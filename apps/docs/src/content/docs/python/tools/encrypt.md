---
title: "encrypt / encrypt_bytes"
description: "Python SDK reference for encrypt."
sidebar:
  order: 10
---

**Category**: Security & Redaction

### What is this tool for
**Encrypt a PDF with user and optional owner passwords.**  
Applies password protection to a PDF document.

---

### Inputs & Outputs

```python
encrypt(pdf: bytes, user_password: str, owner_password: str | None = None) -> bytes
encrypt_bytes(pdf: bytes, user_password: str, owner_password: str | None = None) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `user_password` *(`str`, required)*: Password required to open the PDF.
- `owner_password` *(`str | None`, default: `None`)*: Optional owner password for full permissions.

#### Returns
- `bytes` — The encrypted PDF document.

> **Note**: `encrypt_bytes` is an explicit `_bytes` alias for `encrypt` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

encrypted = paperpilot.encrypt(pdf, user_password="secret", owner_password="admin")
with open("encrypted.pdf", "wb") as f:
    f.write(encrypted)
```
