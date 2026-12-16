"""LlamaIndex reader integration for PaperPilot."""

from __future__ import annotations

from pathlib import Path
from typing import Any, List, Optional, Union

import paperpilot
from llama_index.core.readers.base import BaseReader
from llama_index.core.schema import Document


class PaperPilotReader(BaseReader):
    """LlamaIndex reader powered by PaperPilot's pure-Rust document engine."""

    def __init__(self, mode: str = "markdown", format: Optional[str] = None) -> None:
        if mode not in ("markdown", "chunks"):
            raise ValueError(f"Unsupported mode {mode!r}; expected 'markdown' or 'chunks'.")
        self.mode = mode
        self.format = format

    def load_data(
        self,
        file: Union[str, Path],
        extra_info: Optional[dict[str, Any]] = None,
    ) -> List[Document]:
        """Load a document from ``file`` into LlamaIndex ``Document`` objects."""
        path = str(file)
        data = Path(file).read_bytes()
        base_meta: dict[str, Any] = {"source": path, **(extra_info or {})}

        if self.mode == "markdown":
            text = paperpilot.document_to_markdown(data, format=self.format)
            return [Document(text=text, metadata=base_meta)]

        chunks = paperpilot.chunk_rag(data)
        docs: List[Document] = []
        for chunk in chunks:
            meta = {
                **base_meta,
                "page_start": chunk.get("page_start"),
                "page_end": chunk.get("page_end"),
                "token_count": chunk.get("token_count"),
            }
            docs.append(Document(text=chunk.get("text", ""), metadata=meta))
        return docs


__all__ = ["PaperPilotReader"]
