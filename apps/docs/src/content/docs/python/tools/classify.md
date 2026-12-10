---
title: "classify"
description: "Python SDK reference for classify."
sidebar:
  order: 39
---

**Category**: Extraction & RAG

### What is this tool for
**Classify a PDF's document type and structure.**  
Analyzes document layout and content to return a classification result.

---

### Inputs & Outputs

```python
classify(pdf: bytes) -> str
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `str` — Classification label or JSON summary.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

doc_class = paperpilot.classify(pdf)
print(doc_class)
```
