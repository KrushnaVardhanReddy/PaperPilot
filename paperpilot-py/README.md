# PaperPilot Python SDK

[![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)](https://colab.research.google.com/github/KrushnaVardhanReddy/PaperPilot/blob/feature/v0.11.0/paperpilot-py/examples/paperpilot_quickstart.ipynb)

> **Let the LLM be the brain. Let PaperPilot handle the documents.**  
> *Save your tokens for reasoning — parse, chunk, redact, and transform PDFs locally in pure Rust at zero token cost.*

Native Python bindings for PaperPilot's pure-Rust PDF engine. Zero cloud calls, zero C++ runtime dependencies.

## Installation

```bash
pip install usepaperpilot
```

## Quick Examples

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

# Convert PDF to clean Markdown for LLM context
markdown = paperpilot.to_markdown(pdf)

# Chunk into token-bounded RAG segments
chunks = paperpilot.chunk_rag(pdf, max_tokens=512, overlap=50)
for chunk in chunks:
    print(chunk["index"], chunk["token_count"], chunk["headings"])

# Permanently redact sensitive terms
redacted = paperpilot.redact(pdf, terms=["123-45-6789", "CONFIDENTIAL"])
with open("redacted.pdf", "wb") as f:
    f.write(redacted)

# Merge, compress, or watermark PDFs
merged = paperpilot.merge([pdf, redacted])
compressed = paperpilot.compress(merged, level="medium")
watermarked = paperpilot.watermark(compressed, text="INTERNAL", opacity=0.2)
```

## Pipe Chaining (`|`)

Chain operations with either standard function calls or `paperpilot_pipe`:

```python
import paperpilot
from paperpilot_pipe import pipe

# Normal function-call style
compressed = paperpilot.compress(pdf, level="medium")
redacted = paperpilot.redact(compressed, terms=["SSN"])
markdown = paperpilot.to_markdown(redacted)

# Pipe (|) style
markdown = (
    pdf
    | pipe(paperpilot.compress, level="medium")
    | pipe(paperpilot.redact, terms=["SSN"])
    | pipe(paperpilot.to_markdown)
)

# Reusable pipeline + LangChain Runnable bridge
pipeline = pipe(paperpilot.compress, level="medium") | pipe(paperpilot.to_markdown)
runnable = pipeline.to_langchain()  # requires usepaperpilot[langchain]
```

## Available Functions

- **Extract & Chunk:** `to_markdown`, `extract_text`, `chunk_rag`, `info`
- **Redact & Secure:** `redact`, `encrypt`
- **Transform:** `merge`, `split`, `compress`, `rotate`, `watermark`, `repair`
- **Tool Registry:** `list_tools`, `run_tool`

## LangChain & LlamaIndex Loaders

Install the optional integration extras:

```bash
pip install "usepaperpilot[langchain]"
pip install "usepaperpilot[llamaindex]"
```

```python
from paperpilot_loaders import PaperPilotPDFLoader, PaperPilotPDFReader

# LangChain (mode: "markdown" | "text" | "chunks")
loader = PaperPilotPDFLoader("document.pdf", mode="chunks", max_tokens=512, overlap=50)
lc_docs = loader.load()

# LlamaIndex (mode: "markdown" | "text" | "chunks")
reader = PaperPilotPDFReader(mode="markdown")
li_docs = reader.load_data("document.pdf", extra_info={"corpus": "papers"})
```
