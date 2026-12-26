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

### Options

`PaperPilotConverter` supports:

- `include_bbox` (`bool`, default `False`): include bounding-box coordinates in Markdown output.
- `pages` (`list[int] | None`, default `None`): 1-indexed page numbers to extract.
- `split_pages` (`bool`, default `False`): return one `Document` per page with `meta["page"]` set.
- `extract_math` (`bool`, default `False`): extract equations as LaTeX math blocks.
- `extract_figures` (`bool`, default `False`): extract figure captions.
