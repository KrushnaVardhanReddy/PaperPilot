"""Tests for unified paperpilot package exports and backwards compatibility."""

from __future__ import annotations

import json


def _make_minimal_pdf_bytes(text: str = "Hello PaperPilot") -> bytes:
    """Create a minimal valid single-page PDF in memory."""
    stream = f"BT /F1 12 Tf 72 720 Td ({text}) Tj ET".encode("latin-1")
    objects = [
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
        b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n",
        (
            b"3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] "
            b"/Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>\nendobj\n"
        ),
        (
            f"4 0 obj\n<< /Length {len(stream)} >>\nstream\n".encode("latin-1")
            + stream
            + b"\nendstream\nendobj\n"
        ),
        b"5 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n",
    ]
    header = b"%PDF-1.4\n"
    offsets = []
    body = bytearray()
    for obj in objects:
        offsets.append(len(header) + len(body))
        body.extend(obj)
    xref_pos = len(header) + len(body)
    xref = [f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n".encode("latin-1")]
    for off in offsets:
        xref.append(f"{off:010d} 00000 n \n".encode("latin-1"))
    trailer = (
        f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\n"
        f"startxref\n{xref_pos}\n%%EOF\n"
    ).encode("latin-1")
    return header + bytes(body) + b"".join(xref) + trailer


def test_unified_package_exports():
    from paperpilot import (
        PaperPilotPDFLoader,
        PaperPilotPDFReader,
        Pipe,
        ocr_image,
        pipe,
        to_markdown,
    )

    assert callable(pipe)
    assert Pipe is not None
    assert callable(to_markdown)
    assert callable(ocr_image)
    assert PaperPilotPDFLoader is not None
    assert PaperPilotPDFReader is not None


def test_backwards_compat_paperpilot_pipe():
    from paperpilot_pipe import pipe

    assert callable(pipe)


def test_end_to_end_pipe_on_pdf_bytes():
    from paperpilot import pipe, to_markdown

    pdf_bytes = _make_minimal_pdf_bytes("Hello PaperPilot")
    out = pdf_bytes | pipe(to_markdown)
    assert isinstance(out, str)
    assert "Hello PaperPilot" in out or len(out) > 0


def test_pdf_loader_load_and_lazy_load(tmp_path, monkeypatch):
    import sys
    import types
    from collections.abc import Iterator

    from paperpilot import PaperPilotPDFLoader

    pdf_path = tmp_path / "sample.pdf"
    pdf_path.write_bytes(_make_minimal_pdf_bytes("Hello Loader"))

    try:
        import langchain_core.documents  # noqa: F401
    except ImportError:
        fake_lc = types.ModuleType("langchain_core")
        fake_docs = types.ModuleType("langchain_core.documents")

        class Document:
            def __init__(self, page_content: str, metadata: dict | None = None):
                self.page_content = page_content
                self.metadata = metadata or {}

        fake_docs.Document = Document
        fake_lc.documents = fake_docs
        monkeypatch.setitem(sys.modules, "langchain_core", fake_lc)
        monkeypatch.setitem(sys.modules, "langchain_core.documents", fake_docs)

    loader = PaperPilotPDFLoader(pdf_path, mode="markdown")
    lazy_iter = loader.lazy_load()
    assert isinstance(lazy_iter, Iterator)
    lazy_docs = list(lazy_iter)
    eager_docs = loader.load()

    assert len(lazy_docs) == 1
    assert len(eager_docs) == 1
    assert lazy_docs[0].page_content == eager_docs[0].page_content
    assert lazy_docs[0].metadata["source"] == str(pdf_path)

    chunks_loader = PaperPilotPDFLoader(pdf_path, mode="chunks")
    chunk_docs = list(chunks_loader.lazy_load())
    assert len(chunk_docs) == len(chunks_loader.load())
    assert len(chunk_docs) >= 1


def test_pdf_loader_langchain_baseloader_compat(tmp_path):
    import asyncio
    import pytest

    langchain_core_loaders = pytest.importorskip("langchain_core.document_loaders")
    from paperpilot import PaperPilotPDFLoader

    pdf_path = tmp_path / "sample_lc.pdf"
    pdf_path.write_bytes(_make_minimal_pdf_bytes("Hello BaseLoader"))

    loader = PaperPilotPDFLoader(pdf_path, mode="text")
    assert isinstance(loader, langchain_core_loaders.BaseLoader)

    async def _collect():
        alazy = [doc async for doc in loader.alazy_load()]
        aloaded = await loader.aload()
        return alazy, aloaded

    alazy_docs, aloaded_docs = asyncio.run(_collect())
    assert len(alazy_docs) == 1
    assert len(aloaded_docs) == 1
    assert alazy_docs[0].page_content == aloaded_docs[0].page_content
