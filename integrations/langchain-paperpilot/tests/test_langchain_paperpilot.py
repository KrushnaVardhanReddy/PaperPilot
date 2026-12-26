"""Tests for the langchain-paperpilot integration package."""

from langchain_core.document_loaders import BaseLoader
from langchain_core.documents import Document

from langchain_paperpilot import (
    PaperPilotDirectoryLoader,
    PaperPilotLoader,
    PaperPilotPDFLoader,
    __version__,
)


def test_exports_and_version():
    assert __version__ == "0.1.0"
    assert issubclass(PaperPilotLoader, BaseLoader)
    assert issubclass(PaperPilotPDFLoader, BaseLoader)
    assert issubclass(PaperPilotDirectoryLoader, BaseLoader)


def test_load_sample_file(tmp_path):
    sample = tmp_path / "sample.md"
    sample.write_text("# Hello PaperPilot\n\nThis is a test document.\n", encoding="utf-8")

    loader = PaperPilotLoader(str(sample))
    docs = loader.load()

    assert len(docs) >= 1
    assert isinstance(docs[0], Document)
    assert "Hello PaperPilot" in docs[0].page_content
    assert "source" in docs[0].metadata


def test_loader_forwards_v015_options(tmp_path):
    from unittest.mock import patch

    sample = tmp_path / "sample.pdf"
    sample.write_bytes(b"%PDF-1.4\n")

    loader = PaperPilotLoader(
        str(sample),
        include_bbox=True,
        pages=[1, 2],
        split_pages=False,
        extract_math=True,
        extract_figures=True,
    )
    with (
        patch("paperpilot.info_bytes", return_value={"page_count": 2}),
        patch("paperpilot.to_markdown", return_value="# Page 1\n$$x^2$$") as mock_md,
    ):
        docs = loader.load()

    assert len(docs) == 1
    assert "$$x^2$$" in docs[0].page_content
    mock_md.assert_called_once_with(
        b"%PDF-1.4\n",
        format="pdf",
        include_bbox=True,
        pages=[1, 2],
        split_pages=False,
        extract_math=True,
        extract_figures=True,
    )


def test_loader_split_pages_produces_per_page_documents(tmp_path):
    from unittest.mock import patch

    sample = tmp_path / "sample.pdf"
    sample.write_bytes(b"%PDF-1.4\n")

    loader = PaperPilotLoader(str(sample), split_pages=True)
    with (
        patch("paperpilot.info_bytes", return_value={"page_count": 2}),
        patch("paperpilot.to_markdown", return_value=["# Page 1", "# Page 2"]),
    ):
        docs = loader.load()

    assert len(docs) == 2
    assert docs[0].page_content == "# Page 1"
    assert docs[0].metadata["page"] == 1
    assert docs[1].page_content == "# Page 2"
    assert docs[1].metadata["page"] == 2
