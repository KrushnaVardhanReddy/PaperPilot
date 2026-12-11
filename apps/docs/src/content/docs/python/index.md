---
title: Python SDK (usepaperpilot)
description: Native Rust-powered PDF processing for Python with zero-copy in-memory operations, LangChain, and LlamaIndex integrations.
---

The `usepaperpilot` Python SDK brings PaperPilot's native Rust PDF engine directly into Python. It operates on in-memory `bytes` with zero-copy bindings, full type stubs (`paperpilot.pyi`), and optional integrations for LangChain and LlamaIndex.

## Installation

Install the core package from PyPI:

```bash
pip install usepaperpilot
```

### Optional Framework Extras

Install with LangChain or LlamaIndex support:

```bash
# LangChain document loader
pip install "usepaperpilot[langchain]"

# LlamaIndex reader
pip install "usepaperpilot[llamaindex]"

# Both extras
pip install "usepaperpilot[langchain,llamaindex]"
```

## Quickstart

Every core function accepts `bytes` and returns `bytes`, `str`, or typed dictionaries (`PdfInfo`, `RagChunk`, `ToolInfo`, `CompareResult`):

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf_bytes = f.read()

# Inspect PDF metadata
meta = paperpilot.info(pdf_bytes)
print(f"Pages: {meta['page_count']}, Version: {meta['version']}")

# Extract clean Markdown for LLMs
markdown = paperpilot.to_markdown(pdf_bytes)

# Chunk for RAG pipelines
chunks = paperpilot.chunk_rag(pdf_bytes, max_tokens=512, overlap=50)
for chunk in chunks:
    print(chunk["index"], chunk["token_count"], chunk["text"][:80])

# Compress and save
compressed = paperpilot.compress(pdf_bytes, level="medium")
with open("compressed.pdf", "wb") as f:
    f.write(compressed)
```

## Next Steps

- [Typed Tools Reference](/python/tools/) — Complete signatures and examples for all typed functions and `_bytes` variants.
- [Advanced Usage & Integrations](/python/advanced/) — Dynamic `list_tools()` / `run_tool()`, FastAPI in-memory pipelines, LangChain `PaperPilotPDFLoader`, and LlamaIndex `PaperPilotPDFReader`.
