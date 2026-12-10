---
title: Advanced Usage & Integrations
description: Dynamic tool execution, FastAPI in-memory pipelines, LangChain PaperPilotPDFLoader, and LlamaIndex PaperPilotPDFReader.
---

## Pipe Chaining (`|`)

You can chain `paperpilot` operations either with standard nested/sequential function calls or with the pure-Python `paperpilot_pipe` helper:

**Normal function-call style:**

```python
import paperpilot

compressed = paperpilot.compress(pdf_bytes, level="medium")
redacted = paperpilot.redact(compressed, terms=["SSN"])
markdown = paperpilot.to_markdown(redacted)
```

**Pipe (`|`) style:**

```python
import paperpilot
from paperpilot_pipe import pipe

markdown = (
    pdf_bytes
    | pipe(paperpilot.compress, level="medium")
    | pipe(paperpilot.redact, terms=["SSN"])
    | pipe(paperpilot.to_markdown)
)
```

You can also compose reusable `Pipe` stages and bridge them into LangChain:

```python
pipeline = (
    pipe(paperpilot.compress, level="medium")
    | pipe(paperpilot.redact, terms=["SSN"])
    | pipe(paperpilot.to_markdown)
)

markdown = pdf_bytes | pipeline
runnable = pipeline.to_langchain()  # requires langchain-core
```

## Dynamic Tool Execution (`list_tools` & `run_tool`)

Beyond the typed functions, `paperpilot` exposes a dynamic registry for agentic workflows and plugin-style pipelines:

```python
import json
import paperpilot

# Discover all available tools
tools = paperpilot.list_tools()
for tool in tools:
    print(f"{tool['id']} ({tool['category']}): {tool['description']}")

# Execute any tool dynamically by ID with JSON parameters
result_json = paperpilot.run_tool(
    "pdf_info",
    json.dumps({"input_path": "document.pdf"}),
)
print(result_json)
```

## In-Memory FastAPI Pipeline

Because `paperpilot` operates directly on `bytes`, you can build zero-disk-I/O API endpoints with FastAPI:

```python
from fastapi import FastAPI, File, UploadFile
from fastapi.responses import Response
import paperpilot

app = FastAPI()

@app.post("/compress")
async def compress_pdf(file: UploadFile = File(...), level: str = "medium"):
    raw_bytes = await file.read()
    compressed = paperpilot.compress_bytes(raw_bytes, level=level)
    return Response(
        content=compressed,
        media_type="application/pdf",
        headers={"Content-Disposition": f'attachment; filename="compressed_{file.filename}"'},
    )
```

## LangChain Integration

Install with `pip install "usepaperpilot[langchain]"` to use `PaperPilotPDFLoader`:

```python
from paperpilot.langchain import PaperPilotPDFLoader

loader = PaperPilotPDFLoader("document.pdf")
documents = loader.load()

for doc in documents:
    print(doc.metadata, doc.page_content[:120])
```

## LlamaIndex Integration

Install with `pip install "usepaperpilot[llamaindex]"` to use `PaperPilotPDFReader`:

```python
from paperpilot.llamaindex import PaperPilotPDFReader

reader = PaperPilotPDFReader()
documents = reader.load_data("document.pdf")

for doc in documents:
    print(doc.metadata, doc.text[:120])
```
