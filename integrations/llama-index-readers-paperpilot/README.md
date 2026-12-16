# llama-index-readers-paperpilot

LlamaIndex reader integration for [PaperPilot](https://usepaperpilot.com) — a pure-Rust, local-first document-to-Markdown and RAG chunking engine.

## Installation

```bash
pip install llama-index-readers-paperpilot
```

## Usage

```python
from llama_index.readers.paperpilot import PaperPilotReader

reader = PaperPilotReader(mode="markdown")
documents = reader.load_data("paper.pdf")
```
