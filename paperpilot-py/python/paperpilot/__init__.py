"""High-performance pure-Rust PDF & RAG engine for Python."""

from ._paperpilot import *  # noqa: F401, F403
from ._paperpilot import __version__  # noqa: F401
from .loaders import (
    PaperPilotDirectoryLoader,
    PaperPilotLoader,
    PaperPilotPDFLoader,
    PaperPilotPDFReader,
)
from .pipe import Pipe, pipe

__all__ = [
    "__version__",
    "Pipe",
    "pipe",
    "PaperPilotLoader",
    "PaperPilotDirectoryLoader",
    "PaperPilotPDFLoader",
    "PaperPilotPDFReader",
]
