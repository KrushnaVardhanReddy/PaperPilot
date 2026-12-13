# PaperPilot Python Examples

> *"Let the LLM be the brain. Let PaperPilot handle the documents."*

## Installation

```bash
pip install usepaperpilot
```

## Real-World LLM + PaperPilot Use Cases

| Use Case | PaperPilot Tools | Why It Matters |
| --- | --- | --- |
| **Zero-Token RAG Ingestion** | `to_markdown_bytes`, `chunk_rag_bytes` | Parse PDFs into clean Markdown and semantic chunks locally in Rust at 0 token cost before embedding or prompting. |
| **Privacy-Safe LLM Intake** | `redact` | Strip PII (names, emails, SSNs) locally before any document text leaves your machine for OpenAI, Claude, or external APIs. |
| **Agent Pre-Flight & Cost Control** | `info_bytes`, `split`, `compress_bytes` | Inspect page counts, slice relevant page ranges, and compress oversized PDFs before an AI agent touches them. |
| **Self-Healing Pipeline** | `repair` | Auto-fix malformed or corrupted user-uploaded PDFs before extraction so your ingestion pipeline never crashes. |

## Examples

- [`pdf_to_markdown_and_rag.py`](./pdf_to_markdown_and_rag.py) — Convert a PDF to clean Markdown (`to_markdown`) and token-bounded RAG chunks (`chunk_rag`), using both normal function calls and `|` pipe chaining (`paperpilot_pipe.pipe`).
- [`zero_leak_pii_redaction_before_llm.py`](./zero_leak_pii_redaction_before_llm.py) — Scan for PII (`scan_pii`), permanently redact sensitive terms (`redact`), strip metadata (`sanitize`), and convert to Markdown (`to_markdown`) before any LLM call.
- [`structured_extraction_zero_tokens.py`](./structured_extraction_zero_tokens.py) — Deterministic structured extraction (`extract_tables`, `extract_patterns`, `to_json`) locally at zero token cost.
- [`llm_rag_pipeline.py`](./llm_rag_pipeline.py) — Standalone end-to-end script demonstrating Zero-Token RAG Ingestion, Privacy-Safe LLM Intake, Agent Pre-Flight & Cost Control, and LLM client integration (OpenAI-compatible, Ollama, Anthropic).
- [`realtime_prod_ingestion.py`](./realtime_prod_ingestion.py) ([Open in Colab](https://colab.research.google.com/github/KrushnaVardhanReddy/PaperPilot/blob/feature/v0.11.0/paperpilot-py/examples/realtime_prod_ingestion.ipynb)) — Production-style concurrent PDF ingestion benchmark using `ThreadPoolExecutor` with GIL-released `to_markdown` and `chunk_rag`, plus an optional OpenAI-compatible local endpoint example.
- [`vectorless_tree_rag_langchain.py`](./vectorless_tree_rag_langchain.py) — Vectorless Tree-Traversal RAG using `paperpilot.to_tree()` and LangChain `Document` objects with zero embeddings or vector database.

## Running

Each script runs standalone with an in-memory sample PDF, or accepts an optional path to a local PDF:

```bash
PYTHONPATH=paperpilot-py:paperpilot-py/python python3 paperpilot-py/examples/pdf_to_markdown_and_rag.py
PYTHONPATH=paperpilot-py:paperpilot-py/python python3 paperpilot-py/examples/zero_leak_pii_redaction_before_llm.py
PYTHONPATH=paperpilot-py:paperpilot-py/python python3 paperpilot-py/examples/structured_extraction_zero_tokens.py
python3 paperpilot-py/examples/llm_rag_pipeline.py
PYTHONPATH=paperpilot-py/python python3 paperpilot-py/examples/realtime_prod_ingestion.py
PYTHONPATH=paperpilot-py/python python3 paperpilot-py/examples/vectorless_tree_rag_langchain.py
```
