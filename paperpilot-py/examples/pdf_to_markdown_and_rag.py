"""PDF to clean Markdown and token-bounded RAG chunks using PaperPilot.

Demonstrates both normal function calls and ``|`` pipe chaining
(``paperpilot_pipe.pipe``) with zero LLM token cost.

Usage:
    python3 paperpilot-py/examples/pdf_to_markdown_and_rag.py [path/to/file.pdf]
"""

from __future__ import annotations

import sys
from pathlib import Path

import paperpilot
from paperpilot_pipe import pipe


def _build_sample_pdf() -> bytes:
    """Create a minimal, valid in-memory PDF for standalone execution."""
    lines = [
        "PaperPilot Architecture Overview",
        "1. Zero-Token Document Parsing",
        "PaperPilot converts PDFs into layout-aware Markdown locally in Rust.",
        "2. Token-Bounded RAG Chunking",
        "Chunks preserve page metadata and stay within your embedding token budget.",
        "3. Composable Pipelines",
        "Chain operations with the | operator via paperpilot_pipe.pipe.",
    ]
    ops = " ".join(f"({line}) Tj T*" for line in lines)
    content = f"BT /F1 12 Tf 50 750 Td 18 TL {ops} ET"
    objects = [
        "1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj",
        "2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj",
        (
            "3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] "
            "/Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >> endobj"
        ),
        f"4 0 obj << /Length {len(content)} >> stream\n{content}\nendstream endobj",
        "5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj",
    ]
    pdf = "%PDF-1.4\n"
    offsets: list[int] = []
    for obj in objects:
        offsets.append(len(pdf))
        pdf += obj + "\n"
    xref_pos = len(pdf)
    pdf += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n"
    for offset in offsets:
        pdf += f"{offset:010d} 00000 n \n"
    pdf += f"trailer << /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n"
    return pdf.encode("latin1")


def load_pdf_bytes(argv: list[str]) -> bytes:
    if len(argv) > 1:
        return Path(argv[1]).read_bytes()
    return _build_sample_pdf()


def main() -> None:
    pdf_bytes = load_pdf_bytes(sys.argv)

    # 1. Normal function calls
    markdown = paperpilot.to_markdown(pdf_bytes)
    chunks = paperpilot.chunk_rag(pdf_bytes, max_tokens=256)

    print("=== Normal Function Calls ===")
    print(f"Markdown length: {len(markdown)} chars")
    print(f"Markdown preview: {markdown[:160]!r}")
    print(f"RAG chunks: {len(chunks)}")
    for idx, chunk in enumerate(chunks[:3], start=1):
        text = chunk.get("text", "")
        print(f"  Chunk {idx} (tokens~{chunk.get('token_estimate', '?')}): {text[:80]!r}")

    # 2. Pipe chaining with `|` (paperpilot_pipe)
    piped_markdown = pdf_bytes | pipe(paperpilot.to_markdown)
    piped_chunks = pdf_bytes | pipe(paperpilot.chunk_rag, max_tokens=128)

    print("\n=== Pipe Chaining (|) ===")
    print(f"Piped Markdown matches normal call: {piped_markdown == markdown}")
    print(f"Piped RAG chunks (max_tokens=128): {len(piped_chunks)}")


if __name__ == "__main__":
    main()
