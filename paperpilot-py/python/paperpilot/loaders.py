"""Optional LangChain and LlamaIndex document loaders backed by paperpilot."""

from __future__ import annotations

from pathlib import Path
from typing import Any, Iterator

import paperpilot

try:
    from langchain_core.document_loaders import BaseLoader as _BaseLoader
except ImportError:
    _BaseLoader = object  # type: ignore[assignment,misc]


def _read_pdf_bytes(file_path: str | Path) -> bytes:
    return Path(file_path).read_bytes()


class PaperPilotPDFLoader(_BaseLoader):
    """LangChain-compatible PDF loader using PaperPilot."""

    def __init__(
        self,
        file_path: str | Path,
        mode: str = "markdown",
        max_tokens: int = 512,
        overlap: int = 50,
    ) -> None:
        if mode not in ("markdown", "text", "chunks"):
            raise ValueError(
                f"Unsupported mode: {mode!r}. Expected 'markdown', 'text', or 'chunks'."
            )
        self.file_path = str(file_path)
        if mode not in ("markdown", "text", "chunks"):
            raise ValueError(
                f"Unsupported mode: {mode!r}. Expected 'markdown', 'text', or 'chunks'."
            )
        self.mode = mode
        self.max_tokens = max_tokens
        self.overlap = overlap

    def lazy_load(self) -> Iterator[Any]:
        try:
            from langchain_core.documents import Document
        except ImportError as exc:
            raise ImportError(
                'langchain-core is required for PaperPilotPDFLoader. Install with: pip install "usepaperpilot[langchain]"'
            ) from exc

        pdf_bytes = _read_pdf_bytes(self.file_path)
        info = paperpilot.info_bytes(pdf_bytes)
        base_meta = {"source": self.file_path, "page_count": info.get("page_count", 0)}

        if self.mode == "markdown":
            text = paperpilot.to_markdown(pdf_bytes)
            yield Document(page_content=text, metadata=base_meta)
            return
        if self.mode == "text":
            text = paperpilot.extract_text(pdf_bytes)
            yield Document(page_content=text, metadata=base_meta)
            return
        if self.mode == "chunks":
            chunks = paperpilot.chunk_rag(
                pdf_bytes, max_tokens=self.max_tokens, overlap=self.overlap
            )
            for chunk in chunks:
                yield Document(
                    page_content=chunk["text"],
                    metadata={
                        **base_meta,
                        "chunk_index": chunk.get("index"),
                        "page_start": chunk.get("page_start"),
                        "page_end": chunk.get("page_end"),
                        "headings": chunk.get("headings", []),
                    },
                )
            return
        raise ValueError(
            f"Unsupported mode: {self.mode!r}. Expected 'markdown', 'text', or 'chunks'."
        )

    def load(self) -> list[Any]:
        return list(self.lazy_load())


class PaperPilotPDFReader:
    """LlamaIndex-compatible PDF reader using PaperPilot."""

    def __init__(
        self,
        mode: str = "markdown",
        max_tokens: int = 512,
        overlap: int = 50,
    ) -> None:
        if mode not in ("markdown", "text", "chunks"):
            raise ValueError(
                f"Unsupported mode: {mode!r}. Expected 'markdown', 'text', or 'chunks'."
            )
        self.mode = mode
        self.max_tokens = max_tokens
        self.overlap = overlap

    def load_data(
        self,
        file: str | Path,
        extra_info: dict[str, Any] | None = None,
    ) -> list[Any]:
        try:
            from llama_index.core.schema import Document
        except ImportError as exc:
            raise ImportError(
                'llama-index-core is required for PaperPilotPDFReader. Install with: pip install "usepaperpilot[llamaindex]"'
            ) from exc

        file_path = str(file)
        pdf_bytes = _read_pdf_bytes(file_path)
        info = paperpilot.info_bytes(pdf_bytes)
        base_meta = {
            "source": file_path,
            "page_count": info.get("page_count", 0),
            **(extra_info or {}),
        }

        if self.mode == "markdown":
            text = paperpilot.to_markdown(pdf_bytes)
            return [Document(text=text, metadata=base_meta)]
        if self.mode == "text":
            text = paperpilot.extract_text(pdf_bytes)
            return [Document(text=text, metadata=base_meta)]
        if self.mode == "chunks":
            chunks = paperpilot.chunk_rag(
                pdf_bytes, max_tokens=self.max_tokens, overlap=self.overlap
            )
            return [
                Document(
                    text=chunk["text"],
                    metadata={
                        **base_meta,
                        "chunk_index": chunk.get("index"),
                        "page_start": chunk.get("page_start"),
                        "page_end": chunk.get("page_end"),
                        "headings": chunk.get("headings", []),
                    },
                )
                for chunk in chunks
            ]
        raise ValueError(f"Unsupported mode: {self.mode!r}. Expected 'markdown', 'text', or 'chunks'.")


__all__ = ["PaperPilotPDFLoader", "PaperPilotPDFReader"]
