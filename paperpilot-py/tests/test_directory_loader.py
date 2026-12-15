"""Tests for PaperPilotLoader and PaperPilotDirectoryLoader."""

from __future__ import annotations

from collections.abc import Iterator
from pathlib import Path

import pytest

pytest.importorskip("langchain_core")
from langchain_core.document_loaders import BaseLoader
from langchain_core.documents import Document

import paperpilot
from paperpilot import (
    PaperPilotDirectoryLoader,
    PaperPilotLoader,
    PaperPilotPDFLoader,
)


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


def _populate_mixed_dir(root: Path) -> Path:
    (root / "doc.pdf").write_bytes(_make_minimal_pdf_bytes("PDF Content"))
    (root / "notes.txt").write_text("Plain text notes", encoding="utf-8")
    (root / "data.csv").write_text("name,score\nalice,10\n", encoding="utf-8")
    (root / "page.html").write_text("<h1>HTML Title</h1><p>Body</p>", encoding="utf-8")
    (root / "ignore.bin").write_bytes(b"\x00\x01\x02\x03")

    sub = root / "nested"
    sub.mkdir()
    (sub / "sub.txt").write_text("Nested text file", encoding="utf-8")
    return root


def test_exports_and_baseloader_isinstance(tmp_path: Path):
    assert "PaperPilotLoader" in paperpilot.__all__
    assert "PaperPilotDirectoryLoader" in paperpilot.__all__

    dir_loader = PaperPilotDirectoryLoader(tmp_path)
    file_loader = PaperPilotLoader(tmp_path / "a.txt")
    pdf_loader = PaperPilotPDFLoader(tmp_path / "a.pdf")

    assert isinstance(dir_loader, BaseLoader)
    assert isinstance(file_loader, BaseLoader)
    assert isinstance(pdf_loader, BaseLoader)


def test_directory_loader_mixed_formats_load_and_lazy_load(tmp_path: Path):
    _populate_mixed_dir(tmp_path)

    loader = PaperPilotDirectoryLoader(tmp_path, mode="markdown")
    lazy_iter = loader.lazy_load()
    assert isinstance(lazy_iter, Iterator)

    lazy_docs = list(lazy_iter)
    loaded_docs = loader.load()

    assert len(lazy_docs) == 5
    assert len(loaded_docs) == 5
    assert all(isinstance(d, Document) for d in loaded_docs)

    sources = {Path(d.metadata["source"]).name for d in loaded_docs}
    assert sources == {"doc.pdf", "notes.txt", "data.csv", "page.html", "sub.txt"}


def test_directory_loader_glob_filtering(tmp_path: Path):
    _populate_mixed_dir(tmp_path)

    pdf_only = PaperPilotDirectoryLoader(tmp_path, glob="*.pdf").load()
    assert len(pdf_only) == 1
    assert Path(pdf_only[0].metadata["source"]).name == "doc.pdf"

    txt_recursive = PaperPilotDirectoryLoader(tmp_path, glob="**/*.txt", recursive=True).load()
    assert len(txt_recursive) == 2
    assert {Path(d.metadata["source"]).name for d in txt_recursive} == {
        "notes.txt",
        "sub.txt",
    }

    txt_non_recursive = PaperPilotDirectoryLoader(
        tmp_path, glob="*.txt", recursive=False
    ).load()
    assert len(txt_non_recursive) == 1
    assert Path(txt_non_recursive[0].metadata["source"]).name == "notes.txt"


def test_single_loaders_accept_directory_path(tmp_path: Path):
    _populate_mixed_dir(tmp_path)

    multi_docs = PaperPilotLoader(tmp_path, glob="*.csv", recursive=False).load()
    assert len(multi_docs) == 1
    assert Path(multi_docs[0].metadata["source"]).name == "data.csv"

    pdf_dir_docs = PaperPilotPDFLoader(tmp_path).load()
    assert len(pdf_dir_docs) == 1
    assert Path(pdf_dir_docs[0].metadata["source"]).name == "doc.pdf"
