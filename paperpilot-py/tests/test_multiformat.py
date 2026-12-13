"""Tests for v0.12.0 Task 1: unified multi-format to_markdown & chunk_rag."""

import io
import zipfile

import pytest

import paperpilot


def _make_zip(entries: dict[str, bytes]) -> bytes:
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as zf:
        for name, content in entries.items():
            zf.writestr(name, content)
    return buf.getvalue()


def test_html_auto_detect_and_explicit_format():
    html = b"<!DOCTYPE html><html><body><h1>Hello</h1><p>World from HTML.</p></body></html>"
    md = paperpilot.to_markdown(html)
    assert "# Hello" in md
    assert "World from HTML." in md

    md_explicit = paperpilot.to_markdown(html, format="html")
    assert md == md_explicit

    chunks = paperpilot.chunk_rag(html, max_tokens=100, overlap=10)
    assert len(chunks) >= 1
    assert "World from HTML." in chunks[0]["text"]
    assert chunks[0]["headings"] == ["Hello"]


def test_docx_pptx_xlsx_epub_to_markdown_and_chunk_rag():
    docx = _make_zip(
        {
            "word/document.xml": (
                b'<w:document><w:body><w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr>'
                b"<w:r><w:t>Docx Heading</w:t></w:r></w:p>"
                b"<w:p><w:r><w:t>Docx paragraph content.</w:t></w:r></w:p></w:body></w:document>"
            )
        }
    )
    assert "# Docx Heading" in paperpilot.to_markdown(docx)
    docx_chunks = paperpilot.chunk_rag(docx, format="docx")
    assert len(docx_chunks) == 1
    assert "Docx paragraph content." in docx_chunks[0]["text"]

    pptx = _make_zip(
        {
            "ppt/slides/slide1.xml": (
                b"<p:sld><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Slide Title</a:t>"
                b"</a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>"
            )
        }
    )
    pptx_md = paperpilot.to_markdown(pptx)
    assert "## Slide 1" in pptx_md
    assert "Slide Title" in pptx_md

    xlsx = _make_zip(
        {
            "xl/workbook.xml": b'<workbook><sheets><sheet name="Data" sheetId="1"/></sheets></workbook>',
            "xl/sharedStrings.xml": b"<sst><si><t>ColA</t></si><si><t>Val1</t></si></sst>",
            "xl/worksheets/sheet1.xml": (
                b'<worksheet><sheetData><row><c t="s"><v>0</v></c></row>'
                b'<row><c t="s"><v>1</v></c></row></sheetData></worksheet>'
            ),
        }
    )
    xlsx_md = paperpilot.to_markdown(xlsx)
    assert "## Data" in xlsx_md
    assert "| ColA |" in xlsx_md
    assert "| Val1 |" in xlsx_md

    epub = _make_zip(
        {
            "META-INF/container.xml": b'<container><rootfiles><rootfile full-path="OEBPS/content.opf"/></rootfiles></container>',
            "OEBPS/content.opf": b'<package><manifest><item id="c1" href="c1.xhtml"/></manifest><spine><itemref idref="c1"/></spine></package>',
            "OEBPS/c1.xhtml": b"<html><body><h1>Chapter One</h1><p>EPUB body.</p></body></html>",
        }
    )
    epub_md = paperpilot.to_markdown(epub)
    assert "# Chapter One" in epub_md
    assert "EPUB body." in epub_md


def test_invalid_format_raises_value_error():
    with pytest.raises(ValueError):
        paperpilot.to_markdown(b"random bytes", format="unknown_fmt")


def test_text_and_structured_formats():
    csv_md = paperpilot.to_markdown(b'name,score\n"Alice, B",95\nBob,88', format="csv")
    assert "| name | score |" in csv_md
    assert "| Alice, B | 95 |" in csv_md

    json_md = paperpilot.to_markdown(b'{"hello": "world"}', format="json")
    assert json_md.startswith("```json\n")
    assert '"hello": "world"' in json_md

    md_out = paperpilot.to_markdown(b"# Title\nBody", format="md")
    assert md_out == "# Title\nBody"

    txt_out = paperpilot.to_markdown(b"Plain text", format="txt")
    assert txt_out == "Plain text"

    xml_md = paperpilot.to_markdown(b'<?xml version="1.0"?><root><a/></root>')
    assert xml_md.startswith("```xml\n")
    assert "<root><a/></root>" in xml_md


def test_sample_pdf_and_png():
    from pathlib import Path

    sample_pdf = Path(__file__).resolve().parents[2] / "apps" / "web" / "public" / "samples" / "sample.pdf"
    if sample_pdf.exists():
        pdf_bytes = sample_pdf.read_bytes()
        md = paperpilot.to_markdown(pdf_bytes)
        assert len(md.strip()) > 0
        chunks = paperpilot.chunk_rag(pdf_bytes, max_tokens=200, overlap=20)
        assert len(chunks) >= 1

    # Minimal 1x1 PNG magic bytes: should be detected as PNG (either OCRs or raises ValueError if OCR disabled/no model)
    png_bytes = (
        b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01"
        b"\x08\x02\x00\x00\x00\x90wS\xde\x00\x00\x00\x0cIDATx\x9cc`\x00\x00"
        b"\x00\x02\x00\x01H\xaf\xa4q\x00\x00\x00\x00IEND\xaeB`\x82"
    )
    try:
        res = paperpilot.to_markdown(png_bytes)
        assert isinstance(res, str)
    except ValueError as exc:
        assert "ocr" in str(exc).lower() or "model" in str(exc).lower() or "image" in str(exc).lower()
