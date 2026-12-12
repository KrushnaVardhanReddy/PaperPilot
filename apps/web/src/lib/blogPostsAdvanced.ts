import type { BlogPost } from './blogPosts';

export const BLOG_POSTS_ADVANCED: BlogPost[] = [
  {
    slug: 'advanced-multiformat-rag-langchain-langgraph',
    title: 'Multi-Format RAG Pipeline with LangChain & LangGraph',
    description:
      'Build a local-first RAG ingestion pipeline using PaperPilotPDFLoader in LangChain and a LangGraph StateGraph node calling paperpilot.to_markdown and chunk_rag.',
    date: '2026-12-12',
    readTime: '7 min read',
    tags: ['Advanced', 'AI & RAG', 'LangChain', 'LangGraph'],
    realInput: {
      filename: 'q4_earnings_pack.pdf',
      summary:
        '32-page financial & technical briefing with multi-column commentary, embedded tables, and section headers.',
      preview: `Q4 EARNINGS & INFRASTRUCTURE BRIEFING
1. Executive Summary
Revenue grew 24% YoY to $142.8M with gross margin at 71.2%.
2. Latency & Throughput Benchmarks
| Region    | p50 (ms) | p99 (ms) |
|-----------|----------|----------|
| us-east-1 | 18.4     | 42.1     |
| eu-west-1 | 21.0     | 48.7     |`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python (LangChain + LangGraph)',
        language: 'python',
        code: `from typing import TypedDict, List
from langgraph.graph import StateGraph, END
from langchain_paperpilot import PaperPilotPDFLoader
import paperpilot

# 1. LangChain Document Loader
loader = PaperPilotPDFLoader(
    "q4_earnings_pack.pdf",
    extract_tables=True,
    preserve_layout=True,
)
docs = loader.load()

# 2. LangGraph StateGraph Node
class RagState(TypedDict):
    pdf_path: str
    markdown: str
    chunks: List[dict]

def ingest_and_chunk(state: RagState) -> RagState:
    md = paperpilot.to_markdown(state["pdf_path"], table_format="markdown")
    chunks = paperpilot.chunk_rag(md, max_tokens=512, overlap=64)
    return {**state, "markdown": md, "chunks": chunks}

graph = StateGraph(RagState)
graph.add_node("ingest_and_chunk", ingest_and_chunk)
graph.set_entry_point("ingest_and_chunk")
graph.add_edge("ingest_and_chunk", END)

app = graph.compile()
result = app.invoke({"pdf_path": "q4_earnings_pack.pdf", "markdown": "", "chunks": []})
print(f"Loaded {len(docs)} LangChain docs, {len(result['chunks'])} RAG chunks")`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `paperpilot to-markdown q4_earnings_pack.pdf --table-format markdown -o q4.md
paperpilot chunk-rag q4.md --max-tokens 512 --overlap 64 -o chunks.json`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://127.0.0.1:8000/v1/to-markdown \\
  -F "file=@q4_earnings_pack.pdf" \\
  -F "table_format=markdown"`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "paperpilot_chunk_rag",
  "arguments": {
    "path": "q4_earnings_pack.pdf",
    "max_tokens": 512,
    "overlap": 64
  }
}`
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "langchain_docs": 32,
  "raw_pages": 32,
  "tables_detected": 6
}`,
      afterScan: `{
  "chunks_created": 48,
  "avg_tokens_per_chunk": 412,
  "metadata_preserved": ["source", "page", "section_heading"]
}`,
      redactedMarkdown: `## 2. Latency & Throughput Benchmarks

| Region | p50 (ms) | p99 (ms) |
| --- | --- | --- |
| us-east-1 | 18.4 | 42.1 |
| eu-west-1 | 21.0 | 48.7 |`
    }
  },
  {
    slug: 'advanced-enterprise-compliance-pipeline',
    title: 'Enterprise Compliance Pipeline: Scan, Redact, Sanitize, Sign & PDF/A',
    description:
      'Chain scan_pii, redact, sanitize, sign_pdf, and to_pdfa into a single deterministic local compliance pipeline for regulated archives.',
    date: '2026-12-12',
    readTime: '6 min read',
    tags: ['Advanced', 'Enterprise', 'Security & PII', 'Compliance'],
    realInput: {
      filename: 'vendor_msa_signed.pdf',
      summary:
        '14-page Master Services Agreement containing SSNs, bank routing numbers, hidden XMP metadata, and embedded comments.',
      preview: `MASTER SERVICES AGREEMENT
Vendor: Acme Cloud Corp
Tax ID / SSN: 123-45-6789
Wire Routing: 021000021
[Comment: Internal margin is 38% - strip before archiving]`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

src = "vendor_msa_signed.pdf"

# Step 1: Scan for PII
findings = paperpilot.scan_pii(src)
print(f"Found {len(findings)} PII items")

# Step 2: Permanently redact PII boxes
paperpilot.redact(src, "step2_redacted.pdf", findings=findings)

# Step 3: Scrub metadata, annotations, and hidden layers
paperpilot.sanitize("step2_redacted.pdf", "step3_sanitized.pdf", strip_all=True)

# Step 4: Cryptographically sign the sanitized document
paperpilot.sign_pdf(
    "step3_sanitized.pdf",
    "step4_signed.pdf",
    cert_path="corp_signing.p12",
    reason="Compliance Archive Approval",
)

# Step 5: Convert to ISO 19005 PDF/A-2b for long-term retention
paperpilot.to_pdfa("step4_signed.pdf", "vendor_msa_compliant_pdfa.pdf", level="2b")`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `paperpilot scan-pii vendor_msa_signed.pdf -o findings.json
paperpilot redact vendor_msa_signed.pdf step2_redacted.pdf --findings findings.json
paperpilot sanitize step2_redacted.pdf step3_sanitized.pdf --strip-all
paperpilot sign-pdf step3_sanitized.pdf step4_signed.pdf --cert corp_signing.p12
paperpilot to-pdfa step4_signed.pdf vendor_msa_compliant_pdfa.pdf --level 2b`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://127.0.0.1:8000/v1/compliance/pipeline \\
  -F "file=@vendor_msa_signed.pdf" \\
  -F "pdfa_level=2b" \\
  -F "strip_all=true"`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "paperpilot_to_pdfa",
  "arguments": {
    "input_path": "step4_signed.pdf",
    "output_path": "vendor_msa_compliant_pdfa.pdf",
    "level": "2b"
  }
}`
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "pii_findings": 4,
  "metadata_keys": ["Author", "Producer", "XMP:CreatorTool"],
  "annotations": 3,
  "pdfa_compliant": false
}`,
      afterScan: `{
  "pii_findings": 0,
  "metadata_keys": [],
  "annotations": 0,
  "signature_valid": true,
  "pdfa_compliant": "PDF/A-2b"
}`,
      redactedMarkdown: `MASTER SERVICES AGREEMENT
Vendor: Acme Cloud Corp
Tax ID / SSN: [REDACTED]
Wire Routing: [REDACTED]`
    }
  },
  {
    slug: 'advanced-streaming-large-pdfs-iter-pages',
    title: 'Streaming Large PDFs with page_chunks & iter_pages',
    description:
      'Process 1,000+ page technical manuals and filings with constant memory using to_markdown(..., page_chunks=True) and iter_pages(pdf).',
    date: '2026-12-12',
    readTime: '5 min read',
    tags: ['Advanced', 'Optimization', 'Streaming'],
    realInput: {
      filename: '10k_annual_filing_1200p.pdf',
      summary:
        '1,200-page SEC 10-K filing (84 MB) that would spike RAM if loaded into a single monolithic string.',
      preview: `FORM 10-K — ANNUAL REPORT (1,200 Pages)
Page 1: Cover & Table of Contents
Page 412: Consolidated Balance Sheets
Page 890: Note 14 — Commitments and Contingencies`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

# Option A: Page-chunked Markdown output
chunks = paperpilot.to_markdown(
    "10k_annual_filing_1200p.pdf",
    page_chunks=True,
)
for page_chunk in chunks:
    print(page_chunk["page"], len(page_chunk["markdown"]))

# Option B: True streaming generator with iter_pages(pdf)
for page in paperpilot.iter_pages("10k_annual_filing_1200p.pdf"):
    if "Commitments and Contingencies" in page.text:
        print(f"Matched on page {page.number}: {len(page.tables)} tables")`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `paperpilot to-markdown 10k_annual_filing_1200p.pdf --page-chunks --stream -o pages.jsonl`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -N -X POST http://127.0.0.1:8000/v1/iter-pages \\
  -F "file=@10k_annual_filing_1200p.pdf"`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "paperpilot_to_markdown",
  "arguments": {
    "path": "10k_annual_filing_1200p.pdf",
    "page_chunks": true
  }
}`
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "pages": 1200,
  "file_size_mb": 84.2,
  "monolithic_peak_ram_mb": 1420
}`,
      afterScan: `{
  "pages_streamed": 1200,
  "streaming_peak_ram_mb": 68,
  "throughput_pages_per_sec": 340
}`,
      redactedMarkdown: `{"page": 890, "markdown": "## Note 14 — Commitments and Contingencies\\n..."}`
    }
  },
  {
    slug: 'advanced-scientific-latex-and-complex-tables',
    title: 'Scientific & Financial PDFs: LaTeX Equations & Complex Tables',
    description:
      'Extract inline and display LaTeX equations alongside borderless and merged-cell financial tables with layout-aware parsing.',
    date: '2026-12-12',
    readTime: '6 min read',
    tags: ['Advanced', 'OCR', 'AI & RAG', 'Tables'],
    realInput: {
      filename: 'quant_paper_and_balance_sheet.pdf',
      summary:
        'ArXiv quantitative finance paper with display equations, multi-row merged headers, and borderless numeric columns.',
      preview: `3. Stochastic Volatility Calibration
The risk-neutral dynamics follow:
  dS_t = r S_t dt + sqrt(v_t) S_t dW_t^1
Table 2: Calibrated Parameters (Borderless, Merged Headers)
Model        |  Kappa   Theta    Sigma
Heston (1D)  |  2.14    0.041    0.38`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

md = paperpilot.to_markdown(
    "quant_paper_and_balance_sheet.pdf",
    extract_latex=True,
    table_strategy="layout_borderless",
    merge_cells=True,
)
print(md)`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `paperpilot to-markdown quant_paper_and_balance_sheet.pdf \\
  --extract-latex \\
  --table-strategy layout_borderless \\
  --merge-cells \\
  -o output.md`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://127.0.0.1:8000/v1/to-markdown \\
  -F "file=@quant_paper_and_balance_sheet.pdf" \\
  -F "extract_latex=true" \\
  -F "table_strategy=layout_borderless"`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "paperpilot_to_markdown",
  "arguments": {
    "path": "quant_paper_and_balance_sheet.pdf",
    "extract_latex": true,
    "table_strategy": "layout_borderless"
  }
}`
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "equations_detected": 14,
  "borderless_tables": 3,
  "merged_header_cells": 6
}`,
      afterScan: `{
  "latex_blocks_emitted": 14,
  "tables_parsed": 3,
  "cell_alignment_accuracy": "99.2%"
}`,
      redactedMarkdown: `$$dS_t = r S_t \\, dt + \\sqrt{v_t} S_t \\, dW_t^1$$

| Model | Kappa | Theta | Sigma |
| --- | --- | --- | --- |
| Heston (1D) | 2.14 | 0.041 | 0.38 |`
    }
  }
];
