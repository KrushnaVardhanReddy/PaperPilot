# langchain-paperpilot

LangChain document loader integration for [PaperPilot](https://usepaperpilot.com) — a pure-Rust, local-first document parser for PDF, Office (DOCX, PPTX, XLSX), Web (HTML, Markdown), Data (CSV, JSON), and Images.

## Installation

```bash
pip install langchain-paperpilot
```

## Quickstart

### Load a single document

```python
from langchain_paperpilot import PaperPilotLoader

loader = PaperPilotLoader("path/to/document.pdf")
docs = loader.load()
print(docs[0].page_content[:200])
print(docs[0].metadata)
```

### Lazy loading

```python
from langchain_paperpilot import PaperPilotLoader

loader = PaperPilotLoader("path/to/document.pdf", mode="chunks")
for doc in loader.lazy_load():
    print(doc.metadata.get("page_start"), doc.metadata.get("page_end"), len(doc.page_content))
```

### Load a directory of documents

```python
from langchain_paperpilot import PaperPilotDirectoryLoader

loader = PaperPilotDirectoryLoader("path/to/docs/", glob="**/*")
docs = loader.load()
```

### Markdown extraction options

`PaperPilotLoader` and `PaperPilotDirectoryLoader` support forwarding v0.15.0 extraction options:

- `include_bbox` (`bool`, default `False`): include bounding-box coordinates in Markdown output.
- `pages` (`list[int] | None`, default `None`): 1-indexed page numbers to extract.
- `split_pages` (`bool`, default `False`): return one `Document` per page with `metadata["page"]` set.
- `extract_math` (`bool`, default `False`): extract equations as LaTeX math blocks.
- `extract_figures` (`bool`, default `False`): extract figure captions.

```python
loader = PaperPilotLoader(
    "path/to/document.pdf",
    split_pages=True,
    extract_math=True,
    extract_figures=True,
)
docs = loader.load()
```

## License

Apache-2.0
