"""Tests for llama-index-readers-paperpilot."""

from __future__ import annotations

import sys
import types
from pathlib import Path
from unittest.mock import patch

import pytest


def _ensure_fake_llama_index(monkeypatch: pytest.MonkeyPatch) -> type:
    """Provide a minimal llama_index.core stub if llama-index-core is not installed."""
    try:
        from llama_index.core.schema import Document  # type: ignore[import-not-found]

        return Document
    except ImportError:
        pass

    class _FakeDocument:
        def __init__(self, text: str = "", metadata: dict | None = None, **kwargs):
            self.text = text
            self.metadata = metadata or {}
            self.extra = kwargs

    class _FakeBaseReader:
        pass

    li_mod = types.ModuleType("llama_index")
    core_mod = types.ModuleType("llama_index.core")
    readers_mod = types.ModuleType("llama_index.core.readers")
    base_mod = types.ModuleType("llama_index.core.readers.base")
    schema_mod = types.ModuleType("llama_index.core.schema")

    base_mod.BaseReader = _FakeBaseReader
    schema_mod.Document = _FakeDocument
    core_mod.Document = _FakeDocument
    readers_mod.base = base_mod
    core_mod.readers = readers_mod
    core_mod.schema = schema_mod
    li_mod.core = core_mod

    monkeypatch.setitem(sys.modules, "llama_index", li_mod)
    monkeypatch.setitem(sys.modules, "llama_index.core", core_mod)
    monkeypatch.setitem(sys.modules, "llama_index.core.readers", readers_mod)
    monkeypatch.setitem(sys.modules, "llama_index.core.readers.base", base_mod)
    monkeypatch.setitem(sys.modules, "llama_index.core.schema", schema_mod)
    return _FakeDocument


def test_exports_and_aliases() -> None:
    from llama_index.readers.paperpilot import PaperPilotPDFReader, PaperPilotReader

    assert PaperPilotReader is PaperPilotPDFReader


def test_invalid_mode_raises() -> None:
    from llama_index.readers.paperpilot import PaperPilotReader

    with pytest.raises(ValueError, match="mode"):
        PaperPilotReader(mode="invalid")  # type: ignore[arg-type]


def test_load_data_markdown(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    _ensure_fake_llama_index(monkeypatch)
    from llama_index.readers.paperpilot import PaperPilotReader

    sample = tmp_path / "sample.pdf"
    sample.write_bytes(b"%PDF-1.4\n")

    reader = PaperPilotReader(mode="markdown")
    with (
        patch("paperpilot.info_bytes", return_value={"page_count": 1}),
        patch("paperpilot.to_markdown", return_value="# Hello\nWorld"),
    ):
        docs = reader.load_data(sample)

    assert len(docs) == 1
    assert docs[0].text == "# Hello\nWorld"
    assert docs[0].metadata["source"] == str(sample)


def test_load_data_rag(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    _ensure_fake_llama_index(monkeypatch)
    from llama_index.readers.paperpilot import PaperPilotPDFReader

    sample = tmp_path / "sample.pdf"
    sample.write_bytes(b"%PDF-1.4\n")

    reader = PaperPilotPDFReader(mode="chunks")
    with (
        patch("paperpilot.info_bytes", return_value={"page_count": 1}),
        patch(
            "paperpilot.chunk_rag",
            return_value=[
                {"text": "chunk 1", "index": 0},
                {"text": "chunk 2", "index": 1},
            ],
        ),
    ):
        docs = reader.load_data(sample)

    assert len(docs) == 2
    assert docs[0].text == "chunk 1"
    assert docs[1].text == "chunk 2"
    assert docs[0].metadata["chunk_index"] == 0
    assert docs[1].metadata["chunk_index"] == 1


def test_load_data_forwards_v015_options(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    _ensure_fake_llama_index(monkeypatch)
    from llama_index.readers.paperpilot import PaperPilotReader

    sample = tmp_path / "sample.pdf"
    sample.write_bytes(b"%PDF-1.4\n")

    reader = PaperPilotReader(
        mode="markdown",
        include_bbox=True,
        pages=[1],
        split_pages=False,
        extract_math=True,
        extract_figures=True,
    )
    with patch("paperpilot.document_to_markdown", return_value="# Math\n$$E=mc^2$$") as mock_md:
        docs = reader.load_data(sample)

    assert len(docs) == 1
    assert "$$E=mc^2$$" in docs[0].text
    mock_md.assert_called_once_with(
        b"%PDF-1.4\n",
        format=None,
        include_bbox=True,
        pages="1",
        split_pages=False,
        extract_math=True,
        extract_figures=True,
    )


def test_load_data_split_pages(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    _ensure_fake_llama_index(monkeypatch)
    from llama_index.readers.paperpilot import PaperPilotReader

    sample = tmp_path / "sample.pdf"
    sample.write_bytes(b"%PDF-1.4\n")

    reader = PaperPilotReader(mode="markdown", split_pages=True)
    with patch("paperpilot.document_to_markdown", return_value=["Page 1", "Page 2"]):
        docs = reader.load_data(sample)

    assert len(docs) == 2
    assert docs[0].text == "Page 1"
    assert docs[0].metadata["page"] == 1
    assert docs[1].text == "Page 2"
    assert docs[1].metadata["page"] == 2
