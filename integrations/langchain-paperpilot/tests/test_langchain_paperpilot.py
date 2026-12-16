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
