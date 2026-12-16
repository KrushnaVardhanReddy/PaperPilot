"""Vectorless Tree-Traversal RAG with PaperPilot (`to_tree`) + LangChain / LangGraph.

Demonstrates how to use `paperpilot.to_tree()` to build a hierarchical
document tree (sections, headings, page ranges, and summaries) locally in Rust
with zero tokens and no vector database, then traverse the tree with a
LangChain / LangGraph workflow to answer questions with exact page citations.

Run standalone (uses in-memory or fixture PDF):
    PYTHONPATH=paperpilot-py/python python3 paperpilot-py/examples/vectorless_tree_rag_langchain.py
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any

import paperpilot


def find_sample_pdf_path() -> Path:
    """Locate the bundled sample.pdf fixture."""
    candidates = [
        Path("paperpilot-pdf/tests/fixtures/sample.pdf"),
        Path(__file__).resolve().parents[2] / "paperpilot-pdf/tests/fixtures/sample.pdf",
    ]
    for path in candidates:
        if path.exists():
            return path
    raise FileNotFoundError("Could not locate paperpilot-pdf/tests/fixtures/sample.pdf")


def flatten_tree_index(node: dict[str, Any], depth: int = 0) -> list[dict[str, Any]]:
    """Build a compact table-of-contents index for LLM tree navigation."""
    entries: list[dict[str, Any]] = []
    title = node.get("title") or "Untitled"
    if depth > 0:
        entries.append(
            {
                "id": node.get("id"),
                "depth": depth,
                "title": title,
                "start_page": node.get("start_page"),
                "end_page": node.get("end_page"),
                "preview": node.get("preview") or "",
            }
        )
    for child in node.get("nodes", node.get("children", [])):
        entries.extend(flatten_tree_index(child, depth + 1))
    return entries


def find_node_by_id(node: dict[str, Any], target_id: str) -> dict[str, Any] | None:
    """Retrieve a specific node from the document tree by its ID."""
    if node.get("id") == target_id:
        return node
    for child in node.get("nodes", node.get("children", [])):
        found = find_node_by_id(child, target_id)
        if found is not None:
            return found
    return None


def retrieve_relevant_sections(tree: dict[str, Any], query: str, top_k: int = 2) -> list[dict[str, Any]]:
    """Score tree nodes against a query (simulating LLM tree-routing) and return matches."""
    query_terms = {w.lower() for w in query.split() if len(w) > 2}
    scored: list[tuple[int, dict[str, Any]]] = []

    for entry in flatten_tree_index(tree):
        haystack = f"{entry['title']} {entry['preview']}".lower()
        score = sum(1 for term in query_terms if term in haystack)
        if score > 0:
            scored.append((score, entry))

    scored.sort(key=lambda item: item[0], reverse=True)
    results: list[dict[str, Any]] = []
    for _, entry in scored[:top_k]:
        node = find_node_by_id(tree, entry["id"])
        if node is not None:
            results.append(node)
    return results


def run_langchain_demo(pdf_path: Path, query: str) -> None:
    """Run vectorless tree RAG, converting selected nodes into LangChain Documents."""
    tree = json.loads(paperpilot.to_tree(str(pdf_path), include_content=True))
    print(f"Document title : {tree.get('title')}")
    print(f"Total pages    : {tree.get('total_pages')}")

    index = flatten_tree_index(tree)
    print(f"Tree sections  : {len(index)}")

    matched_nodes = retrieve_relevant_sections(tree, query)
    print(f"\nQuery: {query!r}")
    print(f"Matched {len(matched_nodes)} section(s) without embeddings/vector DB:")

    try:
        from langchain_core.documents import Document  # type: ignore
    except ImportError:
        Document = None  # type: ignore

    for node in matched_nodes:
        text = node.get("content") or node.get("preview") or ""
        metadata = {
            "node_id": node.get("id"),
            "title": node.get("title"),
            "start_page": node.get("start_page"),
            "end_page": node.get("end_page"),
        }
        if Document is not None:
            doc = Document(page_content=text, metadata=metadata)
            print(f"  - LangChain Document: {doc.metadata} ({len(doc.page_content)} chars)")
        else:
            print(f"  - Section: {json.dumps(metadata)} ({len(text)} chars)")


if __name__ == "__main__":
    pdf_path = Path(sys.argv[1]) if len(sys.argv) > 1 else find_sample_pdf_path()
    run_langchain_demo(pdf_path, "Executive Summary Invoice Verification")
