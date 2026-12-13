# Spec 183: Vectorless Tree-Traversal RAG (`to_tree`) — `v0.12.0`

## 1. Overview & Motivation

Modern long-document RAG and MCP agent workflows suffer from two major bottlenecks when relying solely on flat vector chunking:
1. **Loss of structural hierarchy**: Flat chunks sever section boundaries, parent-child relationships, and page-range context.
2. **LLM-token overhead**: Existing tree-indexing approaches (e.g. PageIndex) often burn LLM tokens during ingestion to summarize and build document trees.

**`to_tree`** solves both by providing a **deterministic, zero-LLM-token hierarchical tree index** in pure Rust. It extracts a structured JSON/Markdown tree of bookmarks (PDF outlines), heading hierarchy (`# H1`–`###### H6` via font-size/style heuristics or native markup), and exact `start_page` / `end_page` ranges (plus optional byte/char offsets and lightweight extractive summaries/snippets), enabling MCP agents and RAG pipelines to traverse and fetch exact sections on demand.

## 2. Goals & Non-Goals

### Goals
- **Zero-LLM-Token Deterministic Indexing**: 100% pure-Rust, offline, sub-10ms/page tree generation.
- **Multi-Source Hierarchy Extraction**:
  - Primary: PDF Outlines / Bookmarks (`/Outlines` dictionary) mapped to 1-indexed page numbers.
  - Fallback / Hybrid: Layout-aware heading detection (`DocAST` / font-size & bold heuristics) for PDFs without bookmarks, plus native heading extraction for DOCX, PPTX, HTML, EPUB, and Markdown.
- **Page-Range & Section Metadata**: Every tree node includes `id`, `title`, `level`, `start_page`, `end_page`, `children`, and optional `preview` (first N characters) or `content` (when `include_content=true`).
- **Penta-Interface Parity**:
  1. **Core Engine** (`paperpilot-core` / `paperpilot-pdf`)
  2. **CLI** (`paperpilot to-tree <file> [--max-depth N] [--include-content] [--format json|md]`)
  3. **MCP Server** (`paperpilot-mcp`: `to_tree` tool with strict `additionalProperties: false` schema & 4-section docs)
  4. **REST Gateway** (`paperpilot-gateway`: `POST /api/v1/document/to-tree` + `/api/v1/pdf/to-tree` alias)
  5. **Python SDK & WASM** (`paperpilot-py`: `to_tree()` / `to_tree_bytes()` + `.pyi` stubs; `paperpilot-wasm`: `to_tree`)

### Non-Goals
- LLM-generated abstractive summaries during `to_tree` (must remain 0-LLM-token).
- Replacing vector search; `to_tree` complements vector/keyword retrieval with structural tree traversal.

## 3. Data Model

```json
{
  "title": "Document Title",
  "total_pages": 42,
  "source_type": "pdf_outlines | heading_heuristics | native_headings",
  "nodes": [
    {
      "id": "1",
      "title": "1. Introduction",
      "level": 1,
      "start_page": 1,
      "end_page": 5,
      "preview": "This document...",
      "children": [
        {
          "id": "1.1",
          "title": "1.1 Background",
          "level": 2,
          "start_page": 2,
          "end_page": 4,
          "children": []
        }
      ]
    }
  ]
}
```

## 4. Acceptance Criteria
- Deterministic output: identical input bytes always produce identical JSON tree.
- Handles PDFs with bookmarks, PDFs without bookmarks (heading fallback), and non-PDF formats (DOCX, MD, HTML, EPUB).
- `end_page` is accurately bounded by the next sibling/parent node's `start_page` (or `total_pages` for the final node).
- All 5 interfaces (Core, CLI, MCP, REST, Python/WASM) pass unmocked integration tests.
