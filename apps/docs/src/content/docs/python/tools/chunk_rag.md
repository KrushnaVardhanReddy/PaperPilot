---
title: "chunk_rag / chunk_rag_bytes"
description: "Python SDK reference for chunk_rag."
sidebar:
  order: 8
---

**Category**: Extraction & RAG

### What is this tool for
**Split a PDF into token-bounded chunks for RAG pipelines.**  
Segments document text into overlapping chunks with token counts, page ranges, and heading metadata.

---

### Inputs & Outputs

```python
chunk_rag(pdf: bytes, max_tokens: int = 512, overlap: int = 50) -> list[RagChunk]
chunk_rag_bytes(pdf: bytes, max_tokens: int = 512, overlap: int = 50) -> list[RagChunk]
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `max_tokens` *(`int`, default: `512`)*: Maximum number of tokens per chunk.
- `overlap` *(`int`, default: `50`)*: Number of overlapping tokens between consecutive chunks.

#### Returns
- `list[RagChunk]` — List of `RagChunk` dictionaries (`index`, `text`, `token_count`, `page_start`, `page_end`, `headings`).

> **Note**: `chunk_rag_bytes` is an explicit `_bytes` alias for `chunk_rag` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

chunks = paperpilot.chunk_rag(pdf, max_tokens=512, overlap=50)
for chunk in chunks[:3]:
    print(chunk["index"], chunk["token_count"], chunk["text"][:80])
```
