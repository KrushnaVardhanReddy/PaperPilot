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

## License

Apache-2.0
