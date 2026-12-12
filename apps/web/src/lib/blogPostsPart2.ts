import type { BlogPost } from './blogPosts';

export const BLOG_POSTS_PART_2: BlogPost[] = [
  {
    slug: 'pdf-to-markdown-and-rag-chunks',
    title: 'PDF to Clean Markdown & Token-Bounded RAG Chunks Locally',
    description:
      'Convert multi-column PDFs into structured Markdown and token-bounded RAG chunks locally—without leaking proprietary documents to cloud parsers.',
    date: '2026-12-09',
    readTime: '5 min read',
    tags: ['RAG', 'Markdown', 'Local-First'],
    realInput: {
      filename: 'q3_architecture_rfc.pdf',
      summary:
        '14-page engineering RFC with headings, code blocks, and architecture tables ready for vector indexing.',
      preview: `# Q3 Distributed Cache RFC
## 1. Motivation
Our current read-through cache hits p99 latency spikes during cold starts.
## 2. Proposed Sharding
| Region | Partitions | Replication |
| us-east | 64 | 3x |`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

# 1. Convert PDF to clean, heading-aware Markdown
md = paperpilot.to_markdown("q3_architecture_rfc.pdf")

# 2. Split into token-bounded RAG chunks with overlap
chunks = paperpilot.chunk_markdown(
    "q3_architecture_rfc.pdf",
    max_tokens=512,
    overlap=64,
)
print(f"Generated {len(chunks)} chunks")`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `# Export clean Markdown
paperpilot-cli to-markdown q3_architecture_rfc.pdf \\
  --output q3_architecture_rfc.md

# Generate 512-token JSONL chunks for your vector store
paperpilot-cli chunk q3_architecture_rfc.pdf \\
  --max-tokens 512 \\
  --overlap 64 \\
  --output chunks.jsonl`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/chunk \\
  -F "file=@q3_architecture_rfc.pdf" \\
  -F "max_tokens=512" \\
  -F "overlap=64"`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "chunk_markdown",
  "arguments": {
    "input_path": "q3_architecture_rfc.pdf",
    "max_tokens": 512,
    "overlap": 64
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Drop any PDF into the browser to extract clean Markdown and
inspect token-bounded RAG chunks locally—zero cloud uploads.`,
        note: 'Runs 100% client-side in WebAssembly.',
        ctaLabel: 'Open PDF to Markdown Tool',
        ctaHref: '/tools/pdf-to-markdown'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "q3_architecture_rfc.pdf",
  "pages": 14,
  "raw_characters": 42180,
  "tables_detected": 3
}`,
      afterScan: `{
  "file": "chunks.jsonl",
  "chunk_count": 19,
  "max_tokens": 512,
  "overlap": 64
}`,
      redactedMarkdown: `# Q3 Distributed Cache RFC

## 1. Motivation
Our current read-through cache hits p99 latency spikes during cold starts.

## 2. Proposed Sharding
| Region | Partitions | Replication |
| --- | --- | --- |
| us-east | 64 | 3x |`
    }
  },
  {
    slug: 'compress-pdfs-locally',
    title: 'Compress PDFs Without Uploading to the Cloud',
    description:
      'Shrink bloated PDFs by downsampling embedded images and deduplicating streams locally—using Python, CLI, REST API, MCP, or Browser WASM.',
    date: '2026-12-06',
    readTime: '3 min read',
    tags: ['Compression', 'PDF Optimization', 'Local-First'],
    realInput: {
      filename: 'board_deck_2026.pdf',
      summary:
        '28-page slide deck (18.4 MB) with high-DPI PNG charts and unoptimized font subsets.',
      preview: `File: board_deck_2026.pdf
Size: 18.4 MB (19,293,798 bytes)
Pages: 28
Embedded Images: 42 (300+ DPI)`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

stats = paperpilot.compress(
    "board_deck_2026.pdf",
    output="board_deck_2026.compressed.pdf",
    preset="balanced",
)
print(f"Saved {stats['reduction_percent']}%")`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `paperpilot-cli compress board_deck_2026.pdf \\
  --preset balanced \\
  --output board_deck_2026.compressed.pdf`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/compress \\
  -F "file=@board_deck_2026.pdf" \\
  -F "preset=balanced" \\
  --output board_deck_2026.compressed.pdf`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "compress",
  "arguments": {
    "input_path": "board_deck_2026.pdf",
    "output_path": "board_deck_2026.compressed.pdf",
    "preset": "balanced"
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Compress large PDFs directly in your browser or Desktop App
with screen, balanced, or lossless presets—no file size limits or uploads.`,
        note: 'All image re-encoding happens in local memory.',
        ctaLabel: 'Open Compress PDF Tool',
        ctaHref: '/tools/compress-pdf'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "board_deck_2026.pdf",
  "size_bytes": 19293798,
  "size_human": "18.4 MB"
}`,
      afterScan: `{
  "file": "board_deck_2026.compressed.pdf",
  "size_bytes": 2411724,
  "size_human": "2.3 MB",
  "reduction_percent": 87.5
}`,
      redactedMarkdown: `Compression complete: board_deck_2026.pdf (18.4 MB) -> board_deck_2026.compressed.pdf (2.3 MB, 87.5% smaller).`
    }
  },
  {
    slug: 'merge-and-split-pdfs-locally',
    title: 'Merge & Split PDFs Across Python, CLI, API, MCP & Browser',
    description:
      'Combine multiple PDFs or extract exact page ranges locally with deterministic page ordering across all five PaperPilot surfaces.',
    date: '2026-12-03',
    readTime: '4 min read',
    tags: ['Merge', 'Split', 'PDF Workflow'],
    realInput: {
      filename: 'contract_bundle.pdf',
      summary:
        'Three separate PDFs (cover.pdf, terms.pdf, signature.pdf) merged into one packet, then split to extract pages 2–5.',
      preview: `Inputs:
- cover.pdf (1 page)
- terms.pdf (6 pages)
- signature.pdf (1 page)`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

# Merge three PDFs in exact order
paperpilot.merge(
    ["cover.pdf", "terms.pdf", "signature.pdf"],
    output="contract_bundle.pdf",
)

# Extract pages 2 through 5 into a standalone PDF
paperpilot.split(
    "contract_bundle.pdf",
    pages="2-5",
    output="contract_terms_only.pdf",
)`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `# Merge PDFs
paperpilot-cli merge cover.pdf terms.pdf signature.pdf \\
  --output contract_bundle.pdf

# Split out pages 2-5
paperpilot-cli split contract_bundle.pdf \\
  --pages 2-5 \\
  --output contract_terms_only.pdf`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/merge \\
  -F "files=@cover.pdf" \\
  -F "files=@terms.pdf" \\
  -F "files=@signature.pdf" \\
  --output contract_bundle.pdf`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "merge",
  "arguments": {
    "input_paths": ["cover.pdf", "terms.pdf", "signature.pdf"],
    "output_path": "contract_bundle.pdf"
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Drag, reorder, merge, and split PDF pages right in your browser
with instant local download—no account or upload required.`,
        note: 'Page thumbnails render locally in your browser.',
        ctaLabel: 'Open Merge & Split Tool',
        ctaHref: '/tools/merge-pdf'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "inputs": ["cover.pdf", "terms.pdf", "signature.pdf"],
  "total_pages": 8
}`,
      afterScan: `{
  "merged_file": "contract_bundle.pdf",
  "merged_pages": 8,
  "split_file": "contract_terms_only.pdf",
  "split_pages": 4
}`,
      redactedMarkdown: `Merged 3 files (8 pages) into contract_bundle.pdf, then extracted pages 2-5 into contract_terms_only.pdf.`
    }
  },
  {
    slug: 'scrub-metadata-and-sanitize-pdfs',
    title: 'Scrub Hidden Metadata & Sanitize PDFs Before Sharing',
    description:
      'Strip author names, revision history, XMP metadata, embedded JavaScript, and hidden annotations from PDFs locally before external distribution.',
    date: '2026-11-30',
    readTime: '4 min read',
    tags: ['Sanitization', 'Metadata', 'Security'],
    realInput: {
      filename: 'vendor_proposal_draft.pdf',
      summary:
        '10-page proposal containing internal author metadata, software version, XMP history, and 2 hidden review comments.',
      preview: `Metadata:
Author: j.smith@internal.corp
Creator: Microsoft Word 16.82
Annotations: 2 hidden comments`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

report = paperpilot.sanitize(
    "vendor_proposal_draft.pdf",
    output="vendor_proposal_clean.pdf",
    strip_metadata=True,
    strip_annotations=True,
    strip_javascript=True,
)
print("Removed:", report["removed_items"])`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `paperpilot-cli sanitize vendor_proposal_draft.pdf \\
  --strip-metadata \\
  --strip-annotations \\
  --strip-javascript \\
  --output vendor_proposal_clean.pdf`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/sanitize \\
  -F "file=@vendor_proposal_draft.pdf" \\
  -F "strip_metadata=true" \\
  -F "strip_annotations=true" \\
  --output vendor_proposal_clean.pdf`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "sanitize",
  "arguments": {
    "input_path": "vendor_proposal_draft.pdf",
    "output_path": "vendor_proposal_clean.pdf",
    "strip_metadata": true,
    "strip_annotations": true,
    "strip_javascript": true
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Inspect and strip hidden PDF metadata, XMP streams, and
annotations in one click—100% locally in your browser.`,
        note: 'Zero server contact; safe for confidential proposals.',
        ctaLabel: 'Open Sanitize PDF Tool',
        ctaHref: '/tools/sanitize-pdf'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "vendor_proposal_draft.pdf",
  "author": "j.smith@internal.corp",
  "xmp_present": true,
  "annotations": 2
}`,
      afterScan: `{
  "file": "vendor_proposal_clean.pdf",
  "author": null,
  "xmp_present": false,
  "annotations": 0
}`,
      redactedMarkdown: `Sanitized vendor_proposal_draft.pdf -> vendor_proposal_clean.pdf: stripped author, XMP metadata, and 2 hidden annotations.`
    }
  },
  {
    slug: 'local-ocr-dark-mode-screenshots-and-pdfs',
    title: 'Local OCR on Dark-Mode Screenshots & Scanned PDFs',
    description:
      'Extract crisp text from dark-mode screenshots and scanned PDFs locally with automatic contrast inversion and deskewing.',
    date: '2026-11-27',
    readTime: '4 min read',
    tags: ['OCR', 'Dark Mode', 'Local-First'],
    realInput: {
      filename: 'terminal_error_dark.png',
      summary:
        'Dark-mode terminal screenshot (#0d1117 background, light gray monospace text) plus a 3-page scanned invoice PDF.',
      preview: `[Image: terminal_error_dark.png | 1440x900 | Dark background]
[PDF: scanned_invoice.pdf | 3 pages | Image-only]`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

# Auto-detect dark mode and invert contrast before OCR
text = paperpilot.ocr(
    "terminal_error_dark.png",
    auto_invert=True,
    lang="eng",
)
print(text)`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `# Run local OCR with dark-mode contrast inversion
paperpilot-cli ocr terminal_error_dark.png \\
  --auto-invert \\
  --lang eng`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/ocr \\
  -F "file=@terminal_error_dark.png" \\
  -F "auto_invert=true" \\
  -F "lang=eng"`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "ocr",
  "arguments": {
    "input_path": "terminal_error_dark.png",
    "auto_invert": true,
    "lang": "eng"
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Paste a dark-mode screenshot or drop a scanned PDF to run
local OCR with automatic contrast inversion in your browser.`,
        note: 'Powered by local WASM OCR—no images leave your device.',
        ctaLabel: 'Open Local OCR Tool',
        ctaHref: '/tools/ocr-pdf'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "terminal_error_dark.png",
  "dark_mode_detected": true,
  "contrast_inverted": true
}`,
      afterScan: `{
  "file": "terminal_error_dark.png",
  "confidence": 98.4,
  "characters_extracted": 142
}`,
      redactedMarkdown: `Error: ECONNREFUSED 127.0.0.1:8787
    at TCPConnectWrap.afterConnect [as oncomplete] (node:net:1595:16)`
    }
  }
];
