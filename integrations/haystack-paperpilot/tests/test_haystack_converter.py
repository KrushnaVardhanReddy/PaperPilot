"""Tests for haystack-paperpilot."""

from __future__ import annotations

from pathlib import Path
from unittest.mock import patch

import pytest


def test_exports() -> None:
    from haystack_paperpilot import PaperPilotConverter

    assert PaperPilotConverter is not None


def test_invalid_mode_raises() -> None:
    from haystack_paperpilot import PaperPilotConverter

    with pytest.raises(ValueError, match="mode"):
        PaperPilotConverter(mode="invalid")  # type: ignore[arg-type]


def test_run_markdown(tmp_path: Path) -> None:
    from haystack_paperpilot import PaperPilotConverter

    sample = tmp_path / "doc.pdf"
    sample.write_bytes(b"%PDF-1.4\n")

    converter = PaperPilotConverter(mode="markdown")
    with patch("haystack_paperpilot.document_to_markdown", return_value="# Title\nBody"):
        result = converter.run(sources=[sample])

    assert "documents" in result
    docs = result["documents"]
    assert len(docs) == 1
    assert docs[0].content == "# Title\nBody"
    assert docs[0].meta["source"] == str(sample)
    assert docs[0].meta["mode"] == "markdown"


def test_run_rag_override(tmp_path: Path) -> None:
    from haystack_paperpilot import PaperPilotConverter

    sample = tmp_path / "doc.pdf"
    sample.write_bytes(b"%PDF-1.4\n")

    converter = PaperPilotConverter(mode="markdown")
    with patch(
        "haystack_paperpilot.chunk_rag",
        return_value=[{"text": "c1", "index": 0}, {"text": "c2", "index": 1}],
    ):
        result = converter.run(sources=[str(sample)], mode="rag")

    docs = result["documents"]
    assert len(docs) == 2
    assert docs[0].content == "c1"
    assert docs[1].content == "c2"
    assert docs[0].meta["chunk_index"] == 0
    assert docs[1].meta["chunk_index"] == 1
    assert docs[0].meta["mode"] == "rag"


def test_run_forwards_v015_options(tmp_path: Path) -> None:
    from haystack_paperpilot import PaperPilotConverter

    sample = tmp_path / "doc.pdf"
    sample.write_bytes(b"%PDF-1.4\n")

    converter = PaperPilotConverter(
        mode="markdown",
        include_bbox=True,
        pages=[1],
        split_pages=False,
        extract_math=True,
        extract_figures=True,
    )
    with patch("paperpilot.document_to_markdown", return_value="# Fig 1") as mock_md:
        result = converter.run(sources=[sample])

    docs = result["documents"]
    assert len(docs) == 1
    assert docs[0].content == "# Fig 1"
    mock_md.assert_called_once_with(
        b"%PDF-1.4\n",
        format=None,
        include_bbox=True,
        pages="1",
        split_pages=False,
        extract_math=True,
        extract_figures=True,
    )


def test_run_split_pages(tmp_path: Path) -> None:
    from haystack_paperpilot import PaperPilotConverter

    sample = tmp_path / "doc.pdf"
    sample.write_bytes(b"%PDF-1.4\n")

    converter = PaperPilotConverter(mode="markdown", split_pages=True)
    with patch("paperpilot.document_to_markdown", return_value=["Page 1", "Page 2"]):
        result = converter.run(sources=[sample])

    docs = result["documents"]
    assert len(docs) == 2
    assert docs[0].content == "Page 1"
    assert docs[0].meta["page"] == 1
    assert docs[1].content == "Page 2"
    assert docs[1].meta["page"] == 2
