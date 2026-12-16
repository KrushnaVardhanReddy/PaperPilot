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
