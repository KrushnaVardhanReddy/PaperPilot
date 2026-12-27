"""LlamaIndex reader integration for PaperPilot."""

from __future__ import annotations

from pathlib import Path
from typing import Any, List, Optional, Union

import paperpilot
from llama_index.core.readers.base import BaseReader
from llama_index.core.schema import Document


def _expand_page_numbers(pages_arg: Optional[str], count: int) -> List[int]:
    if not pages_arg:
        return list(range(1, count + 1))
    expanded: List[int] = []
    for part in pages_arg.split(","):
        part = part.strip()
        if "-" in part:
            start_s, end_s = part.split("-", 1)
            if start_s.strip().isdigit() and end_s.strip().isdigit():
                expanded.extend(range(int(start_s.strip()), int(end_s.strip()) + 1))
        elif part.isdigit():
            expanded.append(int(part))
    expanded = sorted(set(expanded))
    return expanded if len(expanded) == count else list(range(1, count + 1))


class PaperPilotReader(BaseReader):
    """LlamaIndex reader powered by PaperPilot's pure-Rust document engine."""

    def __init__(
        self,
        mode: str = "markdown",
        format: Optional[str] = None,
        include_bbox: bool = False,
        pages: Optional[List[int]] = None,
        split_pages: bool = False,
        extract_math: bool = False,
        extract_figures: bool = False,
    ) -> None:
        if mode not in ("markdown", "chunks"):
            raise ValueError(f"Unsupported mode {mode!r}; expected 'markdown' or 'chunks'.")
        self.mode = mode
        self.format = format
        self.include_bbox = include_bbox
        self.pages = pages
        self.split_pages = split_pages
        self.extract_math = extract_math
        self.extract_figures = extract_figures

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
            pages_arg = (
                ",".join(str(p) for p in self.pages)
                if isinstance(self.pages, (list, tuple))
                else self.pages
            )
            result = paperpilot.document_to_markdown(
                data,
                format=self.format,
                include_bbox=self.include_bbox,
                pages=pages_arg,
                split_pages=self.split_pages,
                extract_math=self.extract_math,
                extract_figures=self.extract_figures,
            )
            if isinstance(result, list):
                is_pdf = (
                    self.format.lower() == "pdf"
                    if self.format is not None
                    else data[:5] == b"%PDF-"
                )
                source_pages = (
                    _expand_page_numbers(pages_arg, len(result))
                    if is_pdf
                    else list(range(1, len(result) + 1))
                )
                return [
                    Document(text=page_md, metadata={**base_meta, "page": page_num})
                    for page_num, page_md in zip(source_pages, result)
                ]
            return [Document(text=result, metadata=base_meta)]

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
