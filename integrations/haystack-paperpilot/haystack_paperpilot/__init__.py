"""Haystack converter integration for PaperPilot."""

from __future__ import annotations

from pathlib import Path
from typing import Any, Dict, List, Optional, Union

import paperpilot
from haystack import Document, component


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


@component
class PaperPilotConverter:
    """Haystack converter powered by PaperPilot's pure-Rust document engine."""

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
                    for page_num, page_md in zip(source_pages, result):
                        documents.append(
                            Document(content=page_md, meta={**base_meta, "page": page_num})
                        )
                else:
                    documents.append(Document(content=result, meta=base_meta))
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
