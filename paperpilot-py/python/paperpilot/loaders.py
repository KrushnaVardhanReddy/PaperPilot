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


_EXT_TO_FORMAT: dict[str, str] = {
    ".pdf": "pdf",
    ".docx": "docx",
    ".pptx": "pptx",
    ".xlsx": "xlsx",
    ".html": "html",
    ".htm": "html",
    ".epub": "epub",
    ".csv": "csv",
    ".json": "json",
    ".md": "md",
    ".markdown": "md",
    ".txt": "txt",
    ".xml": "xml",
    ".png": "png",
    ".jpg": "jpg",
    ".jpeg": "jpeg",
}


def _validate_mode(mode: str) -> None:
    if mode not in ("markdown", "text", "chunks"):
        raise ValueError(
            f"Unsupported mode: {mode!r}. Expected 'markdown', 'text', or 'chunks'."
        )


def _import_langchain_document() -> Any:
    try:
        from langchain_core.documents import Document
    except ImportError as exc:
        raise ImportError(
            'langchain-core is required for PaperPilot loaders. Install with: pip install "usepaperpilot[langchain]"'
        ) from exc
    return Document


class PaperPilotLoader(_BaseLoader):
    """LangChain-compatible multi-format document loader using PaperPilot.

    Accepts either a single file path or a directory path (delegating to
    :class:`PaperPilotDirectoryLoader` when a directory is passed).
    """

    def __init__(
        self,
        file_path: str | Path,
        mode: str = "markdown",
        max_tokens: int = 512,
        overlap: int = 50,
        glob: str = "**/*",
        recursive: bool = True,
    ) -> None:
        _validate_mode(mode)
        self.file_path = str(file_path)
        self.mode = mode
        self.max_tokens = max_tokens
        self.overlap = overlap
        self.glob = glob
        self.recursive = recursive

    def lazy_load(self) -> Iterator[Any]:
        path = Path(self.file_path)
        if path.is_dir():
            yield from PaperPilotDirectoryLoader(
                path,
                glob=self.glob,
                recursive=self.recursive,
                mode=self.mode,
                max_tokens=self.max_tokens,
                overlap=self.overlap,
            ).lazy_load()
            return

        Document = _import_langchain_document()
        data = path.read_bytes()
        fmt = _EXT_TO_FORMAT.get(path.suffix.lower())
        base_meta: dict[str, Any] = {"source": self.file_path}
        if fmt == "pdf":
            info = paperpilot.info_bytes(data)
            base_meta["page_count"] = info.get("page_count", 0)
        elif fmt is not None:
            base_meta["format"] = fmt

        kwargs: dict[str, Any] = {"format": fmt} if fmt is not None else {}

        if self.mode == "markdown":
            text = paperpilot.to_markdown(data, **kwargs)
            yield Document(page_content=text, metadata=base_meta)
            return
        if self.mode == "text":
            if fmt == "pdf":
                text = paperpilot.extract_text(data)
            else:
                text = paperpilot.to_markdown(data, **kwargs)
            yield Document(page_content=text, metadata=base_meta)
            return
        if self.mode == "chunks":
            chunks = paperpilot.chunk_rag(
                data, max_tokens=self.max_tokens, overlap=self.overlap, **kwargs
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

    def load(self) -> list[Any]:
        return list(self.lazy_load())


class PaperPilotDirectoryLoader(_BaseLoader):
    """LangChain-compatible directory loader using PaperPilot."""

    def __init__(
        self,
        path: str | Path,
        glob: str = "**/*",
        recursive: bool = True,
        mode: str = "markdown",
        max_tokens: int = 512,
        overlap: int = 50,
    ) -> None:
        _validate_mode(mode)
        self.path = Path(path)
        self.glob = glob
        self.recursive = recursive
        self.mode = mode
        self.max_tokens = max_tokens
        self.overlap = overlap

    def _iter_files(self) -> list[Path]:
        if not self.path.exists():
            raise FileNotFoundError(f"Directory not found: {self.path}")
        if not self.path.is_dir():
            raise NotADirectoryError(f"Not a directory: {self.path}")

        if self.recursive and "**" not in self.glob:
            candidates = self.path.rglob(self.glob)
        elif not self.recursive:
            pattern = self.glob.replace("**/", "").lstrip("/") or "*"
            if pattern == "**":
                pattern = "*"
            candidates = (p for p in self.path.glob(pattern) if p.parent == self.path)
        else:
            candidates = self.path.glob(self.glob)

        return sorted(
            p
            for p in candidates
            if p.is_file() and p.suffix.lower() in _EXT_TO_FORMAT
        )

    def lazy_load(self) -> Iterator[Any]:
        _import_langchain_document()
        for file_path in self._iter_files():
            yield from PaperPilotLoader(
                file_path,
                mode=self.mode,
                max_tokens=self.max_tokens,
                overlap=self.overlap,
            ).lazy_load()

    def load(self) -> list[Any]:
        return list(self.lazy_load())


class PaperPilotPDFLoader(_BaseLoader):
    """LangChain-compatible PDF loader using PaperPilot."""

    def __init__(
        self,
        file_path: str | Path,
        mode: str = "markdown",
        max_tokens: int = 512,
        overlap: int = 50,
        glob: str = "**/*.pdf",
        recursive: bool = True,
    ) -> None:
        _validate_mode(mode)
        self.file_path = str(file_path)
        self.mode = mode
        self.max_tokens = max_tokens
        self.overlap = overlap
        self.glob = glob
        self.recursive = recursive

    def lazy_load(self) -> Iterator[Any]:
        path = Path(self.file_path)
        if path.is_dir():
            yield from PaperPilotDirectoryLoader(
                path,
                glob=self.glob,
                recursive=self.recursive,
                mode=self.mode,
                max_tokens=self.max_tokens,
                overlap=self.overlap,
            ).lazy_load()
            return

        Document = _import_langchain_document()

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
