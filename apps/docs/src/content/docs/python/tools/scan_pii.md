---
title: "scan_pii"
description: "Python SDK reference for scan_pii."
sidebar:
  order: 25
---

**Category**: Security & Redaction

### What is this tool for
**Scan a PDF for personally identifiable information (PII).**  
Identifies potential PII such as emails, phone numbers, or SSNs and returns structured findings.

---

### Inputs & Outputs

```python
scan_pii(pdf: bytes) -> str
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `str` — JSON-encoded string of PII findings.

---

### How to use

```python
import json
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

findings = json.loads(paperpilot.scan_pii(pdf))
print(findings)
```
