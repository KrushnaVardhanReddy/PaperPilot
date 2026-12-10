---
title: "redact / redact_bytes"
description: "Python SDK reference for redact."
sidebar:
  order: 9
---

**Category**: Security & Redaction

### What is this tool for
**Redact matching text terms from a PDF.**  
Searches for and permanently redacts specified terms, optionally replacing them with overlay text.

---

### Inputs & Outputs

```python
redact(pdf: bytes, terms: list[str], overlay_text: str | None = None) -> bytes
redact_bytes(pdf: bytes, terms: list[str], overlay_text: str | None = None) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `terms` *(`list[str]`, required)*: List of text strings to redact.
- `overlay_text` *(`str | None`, default: `None`)*: Optional replacement text rendered over redacted regions.

#### Returns
- `bytes` — The redacted PDF document.

> **Note**: `redact_bytes` is an explicit `_bytes` alias for `redact` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

redacted = paperpilot.redact(pdf, terms=["SSN", "Confidential"], overlay_text="[REDACTED]")
with open("redacted.pdf", "wb") as f:
    f.write(redacted)
```
