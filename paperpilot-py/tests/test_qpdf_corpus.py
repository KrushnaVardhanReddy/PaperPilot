"""Comprehensive multi-tool regression suite against curated QPDF edge-case PDFs."""

from __future__ import annotations

import shutil
import subprocess
from pathlib import Path
import pytest
import paperpilot

FIXTURES_DIR = Path(__file__).resolve().parents[2] / "paperpilot-pdf" / "tests" / "fixtures" / "qpdf"
QPDF_FILES = sorted(FIXTURES_DIR.glob("*.pdf"))

# Intentionally malformed/corrupt, encrypted, or 0-page QPDF fixtures where a clean Python exception is expected/acceptable
EXPECTED_EXCEPTION_FIXTURES = {
    "20-pages.pdf",  # encrypted
    "bad1.pdf",
    "bad2.pdf",
    "bad-token-startxref.pdf",
    "empty.pdf",  # 0 pages
    "issue-141a.pdf",
    "issue-263.pdf",
    "no-space-in-xref.pdf",
    "object-stream-length-loop.pdf",
    "update-in-unresolved-objstm.pdf",
    "xref-errors.pdf",
}


def _call_tool(tool_name: str, pdf_path: Path, pdf_bytes: bytes, tmp_path: Path):
    """Invoke a paperpilot tool by name on the given PDF."""
    if tool_name == "info_bytes":
        return paperpilot.info_bytes(pdf_bytes)
    if tool_name == "to_markdown":
        return paperpilot.to_markdown(pdf_bytes)
    if tool_name == "document_to_markdown":
        return paperpilot.document_to_markdown(pdf_bytes)
    if tool_name == "chunk_rag":
        return paperpilot.chunk_rag(pdf_bytes)
    if tool_name == "to_tree":
        return paperpilot.to_tree(str(pdf_path))
    if tool_name == "to_json":
        return paperpilot.to_json(pdf_bytes)
    if tool_name == "to_html":
        return paperpilot.to_html(pdf_bytes)
    if tool_name == "extract_text":
        return paperpilot.extract_text(pdf_bytes)
    if tool_name == "extract_tables":
        return paperpilot.extract_tables(pdf_bytes)
    if tool_name == "extract_patterns":
        return paperpilot.extract_patterns(pdf_bytes, "email")
    if tool_name == "scan_pii":
        return paperpilot.scan_pii(pdf_bytes)
    if tool_name == "redact":
        return paperpilot.redact(pdf_bytes, ["secret"])
    if tool_name == "sanitize":
        return paperpilot.sanitize(pdf_bytes)
    if tool_name == "compress":
        return paperpilot.compress(pdf_bytes)
    if tool_name == "split":
        return paperpilot.split(pdf_bytes, "1")
    if tool_name == "merge":
        return paperpilot.merge([pdf_bytes, pdf_bytes])
    if tool_name == "rotate":
        return paperpilot.rotate(pdf_bytes, 90)
    if tool_name == "flatten":
        return paperpilot.flatten(pdf_bytes)
    if tool_name == "linearize":
        return paperpilot.linearize(pdf_bytes)
    if tool_name == "repair":
        return paperpilot.repair(pdf_bytes)
    if tool_name == "validate":
        return paperpilot.validate(pdf_bytes)
    if tool_name == "bookmarks":
        return paperpilot.bookmarks(pdf_bytes)
    if tool_name == "hash_pdf":
        return paperpilot.hash_pdf(str(pdf_path))
    if tool_name == "cleanup":
        return paperpilot.cleanup(pdf_bytes)
    if tool_name == "dedup_streams":
        return paperpilot.dedup_streams(pdf_bytes)
    raise ValueError(f"Unknown tool: {tool_name}")


TOOLS = [
    "info_bytes",
    "to_markdown",
    "document_to_markdown",
    "chunk_rag",
    "to_tree",
    "to_json",
    "to_html",
    "extract_text",
    "extract_tables",
    "extract_patterns",
    "scan_pii",
    "redact",
    "sanitize",
    "compress",
    "split",
    "merge",
    "rotate",
    "flatten",
    "linearize",
    "repair",
    "validate",
    "bookmarks",
    "hash_pdf",
    "cleanup",
    "dedup_streams",
]


def test_qpdf_fixtures_present():
    """Ensure the curated QPDF edge-case fixtures are present."""
    assert len(QPDF_FILES) >= 15, f"Expected >= 15 QPDF fixtures, found {len(QPDF_FILES)}"


@pytest.mark.parametrize("pdf_path", QPDF_FILES, ids=lambda p: p.name)
@pytest.mark.parametrize("tool_name", TOOLS)
def test_qpdf_corpus_no_panics(pdf_path: Path, tool_name: str, tmp_path: Path):
    """Run every major paperpilot tool on every QPDF fixture without Rust panics or segfaults."""
    pdf_bytes = pdf_path.read_bytes()
    is_corrupt = pdf_path.name in EXPECTED_EXCEPTION_FIXTURES

    try:
        _call_tool(tool_name, pdf_path, pdf_bytes, tmp_path)
    except Exception as exc:
        # Clean Python exceptions are acceptable for intentionally corrupt/malformed PDFs,
        # but never a Rust panic (pyo3_runtime.PanicException) or segfault.
        exc_type_name = type(exc).__name__
        assert "Panic" not in exc_type_name, f"Rust panic on {pdf_path.name} with {tool_name}: {exc}"
        if not is_corrupt:
            pytest.fail(f"Unexpected exception on valid fixture {pdf_path.name} with {tool_name}: {exc_type_name}: {exc}")


VALID_QPDF_FILES = [p for p in QPDF_FILES if p.name not in EXPECTED_EXCEPTION_FIXTURES]
HAS_QPDF = shutil.which("qpdf") is not None


@pytest.mark.skipif(not HAS_QPDF, reason="qpdf CLI not installed")
@pytest.mark.parametrize("pdf_path", VALID_QPDF_FILES, ids=lambda p: p.name)
def test_differential_page_count_vs_qpdf(pdf_path: Path):
    """Compare paperpilot.info_bytes()['page_count'] against qpdf --show-npages."""
    proc = subprocess.run(
        ["qpdf", "--show-npages", str(pdf_path)],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        pytest.skip(f"qpdf --show-npages exited with {proc.returncode}: {proc.stderr.strip()}")
    qpdf_pages = int(proc.stdout.strip())
    pp_info = paperpilot.info_bytes(pdf_path.read_bytes())
    assert pp_info["page_count"] == qpdf_pages, (
        f"Page count mismatch on {pdf_path.name}: paperpilot={pp_info['page_count']} vs qpdf={qpdf_pages}"
    )


@pytest.mark.skipif(not HAS_QPDF, reason="qpdf CLI not installed")
@pytest.mark.parametrize("pdf_path", VALID_QPDF_FILES, ids=lambda p: p.name)
def test_differential_validate_vs_qpdf_check(pdf_path: Path):
    """Compare paperpilot.validate() against qpdf --check on valid fixtures."""
    proc = subprocess.run(
        ["qpdf", "--check", str(pdf_path)],
        capture_output=True,
        text=True,
    )
    pp_val = paperpilot.validate(pdf_path.read_bytes())
    assert isinstance(pp_val, dict)
    # qpdf --check returns 0 for valid PDFs (or 3 for warnings)
    if proc.returncode == 0:
        assert pp_val.get("valid", True) is True, (
            f"paperpilot.validate() marked {pdf_path.name} invalid when qpdf --check passed: {pp_val}"
        )
