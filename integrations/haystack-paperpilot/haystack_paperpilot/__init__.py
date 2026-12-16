"""Haystack converter integration for PaperPilot."""

from __future__ import annotations

from pathlib import Path
from typing import Any, Dict, List, Optional, Union

import paperpilot
from haystack import Document, component


@component
class PaperPilotConverter:
    """Haystack converter powered by PaperPilot's pure-Rust document engine."""

    def __init__(self, mode: str = "markdown", format: Optional[str] = None) -> None:
        if mode not in ("markdown", "chunks"):
            raise ValueError(f"Unsupported mode {mode!r}; expected 'markdown' or 'chunks'.")
        self.mode = mode
        self.format = format

    @component.output_types(documents=List[Document])
    def run(
        self,
        sources: List[Union[str, Path]],
        meta: Optional[Union[Dict[str, Any], List[Dict[str, Any]]]] = None,
    ) -> Dict[str, List[Document]]:
        """Convert ``sources`` into Haystack ``Document`` objects."""
        documents: List[Document] = []
        for idx, source in enumerate(sources):
            path = str(source)
            data = Path(source).read_bytes()
            if isinstance(meta, list):
                base_meta = dict(meta[idx]) if idx < len(meta) else {}
            elif isinstance(meta, dict):
                base_meta = dict(meta)
            else:
                base_meta = {}
            base_meta.setdefault("file_path", path)

            if self.mode == "markdown":
                text = paperpilot.document_to_markdown(data, format=self.format)
                documents.append(Document(content=text, meta=base_meta))
            else:
                chunks = paperpilot.chunk_rag(data)
                for chunk in chunks:
                    chunk_meta = {
                        **base_meta,
                        "page_start": chunk.get("page_start"),
                        "page_end": chunk.get("page_end"),
                        "token_count": chunk.get("token_count"),
                    }
                    documents.append(Document(content=chunk.get("text", ""), meta=chunk_meta))

        return {"documents": documents}


__all__ = ["PaperPilotConverter"]
