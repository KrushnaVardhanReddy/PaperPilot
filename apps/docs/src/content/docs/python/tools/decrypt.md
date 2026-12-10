---
title: "decrypt / decrypt_bytes"
description: "Python SDK reference for decrypt."
sidebar:
  order: 15
---

**Category**: Security & Redaction

### What is this tool for
**Decrypt a password-protected PDF.**  
Removes encryption from a PDF using the provided password.

---

### Inputs & Outputs

```python
decrypt(pdf: bytes, password: str | None = None) -> bytes
decrypt_bytes(pdf: bytes, password: str | None = None) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Encrypted PDF document as raw `bytes`.
- `password` *(`str | None`, default: `None`)*: Password to unlock the PDF.

#### Returns
- `bytes` — The decrypted PDF document.

> **Note**: `decrypt_bytes` is an explicit `_bytes` alias for `decrypt` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("encrypted.pdf", "rb") as f:
    pdf = f.read()

decrypted = paperpilot.decrypt(pdf, password="secret")
with open("decrypted.pdf", "wb") as f:
    f.write(decrypted)
```
