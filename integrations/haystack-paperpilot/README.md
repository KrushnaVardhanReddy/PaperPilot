# haystack-paperpilot

Haystack converter integration for [PaperPilot](https://usepaperpilot.com) — a pure-Rust, local-first document-to-Markdown and RAG chunking engine.

## Installation

```bash
pip install haystack-paperpilot
```

## Usage

```python
from haystack_paperpilot import PaperPilotConverter

converter = PaperPilotConverter(mode="markdown")
result = converter.run(sources=["paper.pdf"])
documents = result["documents"]
```
