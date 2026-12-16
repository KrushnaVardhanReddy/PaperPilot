"""Production-style concurrent PDF ingestion with PaperPilot + optional local LLM endpoint.

Demonstrates GIL-released concurrent PDF parsing (`paperpilot.to_markdown`) and
RAG chunking (`paperpilot.chunk_rag`) using `concurrent.futures.ThreadPoolExecutor`,
plus an optional OpenAI-compatible local endpoint integration.

Usage:
    python3 realtime_prod_ingestion.py
    python3 realtime_prod_ingestion.py /path/to/pdf_dir --workers 8
"""

from __future__ import annotations

import argparse
import os
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

import paperpilot

DEFAULT_SAMPLE_PDF = (
    Path(__file__).resolve().parents[2] / "apps" / "web" / "public" / "samples" / "sample.pdf"
)


def ingest_document(doc_id: str, pdf_bytes: bytes, max_tokens: int = 512, overlap: int = 50) -> dict:
    """Parse a single PDF to Markdown and semantic RAG chunks (GIL-released in Rust)."""
    markdown = paperpilot.to_markdown(pdf_bytes)
    chunks = paperpilot.chunk_rag(pdf_bytes, max_tokens=max_tokens, overlap=overlap)
    return {
        "doc_id": doc_id,
        "markdown_chars": len(markdown),
        "chunks": chunks,
        "chunk_count": len(chunks),
    }


def load_batch(input_dir: Path | None, copies: int) -> list[tuple[str, bytes]]:
    """Load PDFs from a directory, or replicate sample.pdf `copies` times in memory."""
    if input_dir is not None:
        pdf_paths = sorted(input_dir.glob("*.pdf"))
        if not pdf_paths:
            raise FileNotFoundError(f"No .pdf files found in {input_dir}")
        return [(p.name, p.read_bytes()) for p in pdf_paths]

    if not DEFAULT_SAMPLE_PDF.exists():
        raise FileNotFoundError(f"Sample PDF not found at {DEFAULT_SAMPLE_PDF}")

    sample_bytes = DEFAULT_SAMPLE_PDF.read_bytes()
    return [(f"sample_{i + 1:02d}.pdf", sample_bytes) for i in range(copies)]


def run_concurrent_ingestion(
    batch: list[tuple[str, bytes]],
    workers: int,
    max_tokens: int = 512,
    overlap: int = 50,
) -> tuple[list[dict], dict]:
    """Process a batch of PDFs concurrently using ThreadPoolExecutor."""
    results: list[dict] = []
    t0 = time.perf_counter()

    with ThreadPoolExecutor(max_workers=workers) as executor:
        futures = [
            executor.submit(ingest_document, doc_id, data, max_tokens, overlap)
            for doc_id, data in batch
        ]
        for future in as_completed(futures):
            results.append(future.result())

    wall_time_s = time.perf_counter() - t0
    total_docs = len(results)
    total_chunks = sum(r["chunk_count"] for r in results)
    ms_per_doc = (wall_time_s * 1000.0) / total_docs if total_docs else 0.0
    docs_per_sec = total_docs / wall_time_s if wall_time_s > 0 else 0.0

    metrics = {
        "total_docs": total_docs,
        "total_chunks": total_chunks,
        "wall_time_s": wall_time_s,
        "ms_per_doc": ms_per_doc,
        "docs_per_sec": docs_per_sec,
    }
    return results, metrics


def send_chunks_to_local_endpoint(chunks: list[dict], question: str) -> str | None:
    """Optional: send retrieved chunks to an OpenAI-compatible local endpoint."""
    base_url = os.getenv("OPENAI_BASE_URL")
    if not base_url:
        return None

    from openai import OpenAI

    client = OpenAI(
        base_url=base_url,
        api_key=os.getenv("OPENAI_API_KEY", "local-dev-key"),
    )
    model = os.getenv("OPENAI_MODEL", "default")
    context = "\n\n---\n\n".join(c.get("text", str(c)) for c in chunks[:5])

    response = client.chat.completions.create(
        model=model,
        messages=[
            {
                "role": "system",
                "content": "Answer the user's question using only the provided document chunks.",
            },
            {
                "role": "user",
                "content": f"Context:\n{context}\n\nQuestion: {question}",
            },
        ],
        temperature=0.0,
    )
    return response.choices[0].message.content


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Concurrent production-style PDF ingestion with PaperPilot."
    )
    parser.add_argument(
        "input_dir",
        nargs="?",
        type=Path,
        default=None,
        help="Optional directory of .pdf files (defaults to 20 copies of sample.pdf).",
    )
    parser.add_argument(
        "--copies",
        type=int,
        default=20,
        help="Number of in-memory copies of sample.pdf when no directory is given (default: 20).",
    )
    parser.add_argument(
        "--workers",
        type=int,
        default=min(8, os.cpu_count() or 4),
        help="Number of ThreadPoolExecutor workers.",
    )
    args = parser.parse_args()

    batch = load_batch(args.input_dir, args.copies)
    results, metrics = run_concurrent_ingestion(batch, workers=args.workers)

    print(f"total_docs={metrics['total_docs']}")
    print(f"total_chunks={metrics['total_chunks']}")
    print(f"wall_time_s={metrics['wall_time_s']:.4f}")
    print(f"ms_per_doc={metrics['ms_per_doc']:.2f}")
    print(f"docs_per_sec={metrics['docs_per_sec']:.2f}")

    if os.getenv("OPENAI_BASE_URL") and results and results[0]["chunks"]:
        answer = send_chunks_to_local_endpoint(
            results[0]["chunks"],
            question="Summarize the key points from these document chunks.",
        )
        print(f"\nLocal endpoint response:\n{answer}")


if __name__ == "__main__":
    main()
