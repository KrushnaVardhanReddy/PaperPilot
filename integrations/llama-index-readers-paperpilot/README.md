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

### Options

`PaperPilotReader` supports:

- `include_bbox` (`bool`, default `False`): include bounding-box coordinates in Markdown output.
- `pages` (`list[int] | None`, default `None`): 1-indexed page numbers to extract.
- `split_pages` (`bool`, default `False`): return one `Document` per page with `metadata["page"]` set.
- `extract_math` (`bool`, default `False`): extract equations as LaTeX math blocks.
- `extract_figures` (`bool`, default `False`): extract figure captions.
