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

---

### Redaction with Summary (`redact_with_summary`)

```python
redact_with_summary(pdf: bytes, terms: list[str], overlay_text: str | None = None) -> tuple[bytes, str]
```

Redacts the specified terms and returns `(redacted_pdf_bytes, summary_text)` with a plain-language **"what was found and removed"** summary and a reminder to do a quick visual check before sharing:

```python
import paperpilot

with open("certificate.pdf", "rb") as f:
    pdf = f.read()

redacted, summary_json = paperpilot.redact_with_summary(pdf, terms=["123-45-6789", "alice@example.com"], overlay_text="[REDACTED]")
print(summary_json)
# {"total_redacted":2,"categories":{"Matched terms":2},"note":"Note: Automated redaction may miss unusual or non-standard formats. Please do a quick visual check before sharing."}

with open("certificate_redacted.pdf", "wb") as f:
    f.write(redacted)
```
