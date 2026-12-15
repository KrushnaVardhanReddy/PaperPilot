"""Smoke tests for paperpilot-py native bindings."""

from __future__ import annotations

import pytest

import paperpilot


def _validate_pdf_pages(
    pdf_bytes: bytes,
    expected_pages: int | None = None,
    require_text_per_page: bool = False,
) -> dict:
    """Validate PDF structure and inspect every page individually."""
    assert pdf_bytes.startswith(b"%PDF-")
    assert b"%%EOF" in pdf_bytes[-1024:]
    meta = paperpilot.info(pdf_bytes)
    assert meta["page_count"] >= 1
    assert isinstance(meta["version"], str)
    if expected_pages is not None:
        assert meta["page_count"] == expected_pages
    for page_num in range(1, meta["page_count"] + 1):
        single = paperpilot.extract_pages(pdf_bytes, [page_num])
        assert paperpilot.info(single)["page_count"] == 1
        page_text = paperpilot.extract_text(single)
        assert isinstance(page_text, str)
        if require_text_per_page:
            assert page_text.strip() != "", f"Page {page_num} has empty text"
    return meta


def _make_minimal_pdf(text: str = "Hello PaperPilot") -> bytes:
    """Build a minimal valid 1-page PDF in memory without external deps."""
    stream = f"BT /F1 12 Tf 72 720 Td ({text}) Tj ET".encode("latin-1")
    objs = [
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
        b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n",
        (
            b"3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] "
            b"/Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>\nendobj\n"
        ),
        (
            f"4 0 obj\n<< /Length {len(stream)} >>\nstream\n".encode("latin-1")
            + stream
            + b"\nendstream\nendobj\n"
        ),
        b"5 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n",
    ]
    out = bytearray(b"%PDF-1.4\n")
    offsets = []
    for obj in objs:
        offsets.append(len(out))
        out.extend(obj)
    xref_pos = len(out)
    out.extend(f"xref\n0 {len(objs) + 1}\n0000000000 65535 f \n".encode("latin-1"))
    for off in offsets:
        out.extend(f"{off:010d} 00000 n \n".encode("latin-1"))
    out.extend(
        f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n".encode(
            "latin-1"
        )
    )
    return bytes(out)


def test_version_and_info():
    pdf = _make_minimal_pdf("Info test")
    meta = paperpilot.info(pdf)
    assert meta["page_count"] == 1
    assert isinstance(meta["version"], str)
    assert hasattr(paperpilot, "__version__")


def test_extract_text_and_to_markdown():
    pdf = _make_minimal_pdf("PaperPilot RAG Engine")
    text = paperpilot.extract_text(pdf)
    assert "PaperPilot" in text
    md = paperpilot.to_markdown(pdf)
    assert "PaperPilot" in md


def test_document_to_markdown_alias():
    pdf = _make_minimal_pdf("PaperPilot Document Alias")
    md_pdf = paperpilot.document_to_markdown(pdf)
    assert "PaperPilot Document Alias" in md_pdf
    md_pdf_bytes = paperpilot.document_to_markdown_bytes(pdf)
    assert md_pdf_bytes == md_pdf

    html = b"<html><body><h1>Hello World</h1><p>Non-PDF format</p></body></html>"
    md_html = paperpilot.document_to_markdown(html, format="html")
    assert "Hello World" in md_html
    assert "Non-PDF format" in md_html


def test_chunk_rag():
    pdf = _make_minimal_pdf("Chunking test sentence for PaperPilot.")
    chunks = paperpilot.chunk_rag(pdf, max_tokens=128, overlap=16)
    assert isinstance(chunks, list)
    assert len(chunks) >= 1
    assert "text" in chunks[0]
    assert "token_count" in chunks[0]


def test_merge_and_split():
    p1 = _make_minimal_pdf("Page One")
    p2 = _make_minimal_pdf("Page Two")
    merged = paperpilot.merge([p1, p2])
    _validate_pdf_pages(merged, expected_pages=2, require_text_per_page=True)
    assert "Page One" in paperpilot.extract_text(paperpilot.extract_pages(merged, [1]))
    assert "Page Two" in paperpilot.extract_text(paperpilot.extract_pages(merged, [2]))

    parts = paperpilot.split(merged, "1")
    assert len(parts) == 2
    _validate_pdf_pages(parts[0], expected_pages=1, require_text_per_page=True)
    _validate_pdf_pages(parts[1], expected_pages=1, require_text_per_page=True)


def test_compress_redact_encrypt_repair():
    pdf = _make_minimal_pdf("SecretToken123")
    compressed = paperpilot.compress(pdf, level="medium")
    _validate_pdf_pages(compressed, expected_pages=1, require_text_per_page=True)

    redacted = paperpilot.redact(pdf, ["SecretToken123"])
    _validate_pdf_pages(redacted, expected_pages=1)
    assert "SecretToken123" not in paperpilot.extract_text(redacted)

    encrypted = paperpilot.encrypt(pdf, user_password="pass")
    assert encrypted.startswith(b"%PDF-")

    repaired = paperpilot.repair(pdf)
    _validate_pdf_pages(repaired, expected_pages=1, require_text_per_page=True)


def test_rotate_and_watermark():
    pdf = _make_minimal_pdf("Rotate and Watermark")
    rotated = paperpilot.rotate(pdf, degrees=90)
    _validate_pdf_pages(rotated, expected_pages=1, require_text_per_page=True)

    watermarked = paperpilot.watermark(pdf, "CONFIDENTIAL", angle=45.0, opacity=0.25)
    _validate_pdf_pages(watermarked, expected_pages=1, require_text_per_page=True)


def test_bytes_aliases():
    p1 = _make_minimal_pdf("Bytes API One")
    p2 = _make_minimal_pdf("Bytes API Two")

    merged = paperpilot.merge_bytes([p1, p2])
    assert paperpilot.info_bytes(merged)["page_count"] == 2

    compressed = paperpilot.compress_bytes(p1, level="medium")
    assert compressed.startswith(b"%PDF-")

    assert "Bytes API One" in paperpilot.extract_text_bytes(p1)
    assert "Bytes API One" in paperpilot.to_markdown_bytes(p1)

    chunks = paperpilot.chunk_rag_bytes(p1, max_tokens=128, overlap=16)
    assert len(chunks) >= 1

    rotated = paperpilot.rotate_bytes(p1, degrees=180)
    assert rotated.startswith(b"%PDF-")

    watermarked = paperpilot.watermark_bytes(p1, "DRAFT")
    assert watermarked.startswith(b"%PDF-")


def test_file_roundtrip_with_tmp_path(tmp_path):
    """Real end-to-end integration test reading/writing actual PDF files on disk."""
    p1_path = tmp_path / "doc1.pdf"
    p2_path = tmp_path / "doc2.pdf"
    p1_path.write_bytes(_make_minimal_pdf("Disk Document One"))
    p2_path.write_bytes(_make_minimal_pdf("Disk Document Two"))

    b1 = p1_path.read_bytes()
    b2 = p2_path.read_bytes()

    merged_path = tmp_path / "merged.pdf"
    merged_path.write_bytes(paperpilot.merge([b1, b2]))
    assert paperpilot.info(merged_path.read_bytes())["page_count"] == 2

    parts = paperpilot.split(merged_path.read_bytes(), "1")
    assert len(parts) == 2

    rotated_path = tmp_path / "rotated.pdf"
    rotated_path.write_bytes(paperpilot.rotate(b1, degrees=90))
    assert paperpilot.info(rotated_path.read_bytes())["page_count"] == 1

    watermarked_path = tmp_path / "watermarked.pdf"
    watermarked_path.write_bytes(paperpilot.watermark(b1, "CONFIDENTIAL"))
    assert watermarked_path.read_bytes().startswith(b"%PDF-")

    assert "Disk Document One" in paperpilot.extract_text(b1)
    assert "Disk Document One" in paperpilot.to_markdown(b1)
    assert len(paperpilot.chunk_rag(b1, max_tokens=128, overlap=16)) >= 1


def test_list_tools_and_run_tool(tmp_path):
    tools = paperpilot.list_tools()
    assert isinstance(tools, list)
    tool_ids = {t["id"] for t in tools}
    assert {"merge", "split", "info", "extract_text", "chunk_rag"}.issubset(tool_ids)

    pdf_path = tmp_path / "run_tool.pdf"
    pdf_path.write_bytes(_make_minimal_pdf("RunTool Disk Test"))

    import json

    info_res = json.loads(
        paperpilot.run_tool("info", json.dumps({"input_path": str(pdf_path)}))
    )
    assert info_res["page_count"] == 1

    text_res = json.loads(
        paperpilot.run_tool("extract_text", json.dumps({"input_path": str(pdf_path)}))
    )
    assert "RunTool Disk Test" in "".join(text_res["text"])


def test_batch1_bytes_variants():
    p1 = _make_minimal_pdf("Page One Secret")
    p2 = _make_minimal_pdf("Page Two Public")
    merged = paperpilot.merge_bytes([p1, p2])

    parts = paperpilot.split_bytes(merged, "1")
    assert len(parts) == 2
    assert paperpilot.info(parts[0])["page_count"] == 1

    redacted = paperpilot.redact_bytes(p1, ["Secret"], overlay_text="[REDACTED]")
    assert redacted.startswith(b"%PDF-")

    encrypted = paperpilot.encrypt_bytes(p1, "user123", owner_password="owner456")
    assert encrypted.startswith(b"%PDF-")

    repaired = paperpilot.repair_bytes(p1)
    assert paperpilot.info(repaired)["page_count"] == 1


def test_batch1_new_tools():
    p1 = _make_minimal_pdf("Alpha Page")
    p2 = _make_minimal_pdf("Beta Page")
    merged = paperpilot.merge([p1, p2])

    # delete_pages
    deleted = paperpilot.delete_pages(merged, [1])
    assert paperpilot.info(deleted)["page_count"] == 1
    assert "Beta" in paperpilot.extract_text(deleted)

    # reorder_pages
    reordered = paperpilot.reorder_pages(merged, [2, 1])
    assert paperpilot.info(reordered)["page_count"] == 2

    # extract_pages
    extracted = paperpilot.extract_pages(merged, [2])
    assert paperpilot.info(extracted)["page_count"] == 1
    assert "Beta" in paperpilot.extract_text(extracted)

    # crop
    cropped = paperpilot.crop(p1, 10.0, 10.0, 300.0, 400.0)
    assert paperpilot.info(cropped)["page_count"] == 1

    # sanitize & flatten
    sanitized = paperpilot.sanitize(p1)
    assert sanitized.startswith(b"%PDF-")
    flattened = paperpilot.flatten(p1)
    assert flattened.startswith(b"%PDF-")

    # decrypt (encrypt -> decrypt roundtrip)
    encrypted = paperpilot.encrypt(p1, "secret123")
    decrypted = paperpilot.decrypt(encrypted, "secret123")
    assert paperpilot.info(decrypted)["page_count"] == 1

    # compare
    same = paperpilot.compare(p1, p1)
    assert same["diff_detected"] is False
    assert same["pages"] == []

    diff = paperpilot.compare(p1, p2)
    assert diff["diff_detected"] is True
    assert diff["pages"] == [1]


def test_batch2_bytes_variants():
    p1 = _make_minimal_pdf("Batch 2 Secret")
    p2 = _make_minimal_pdf("Batch 2 Public")
    merged = paperpilot.merge_bytes([p1, p2])

    encrypted = paperpilot.encrypt_bytes(p1, "pass123")
    decrypted = paperpilot.decrypt_bytes(encrypted, "pass123")
    assert paperpilot.info(decrypted)["page_count"] == 1

    sanitized = paperpilot.sanitize_bytes(p1)
    assert sanitized.startswith(b"%PDF-")

    extracted = paperpilot.extract_pages_bytes(merged, [2])
    assert paperpilot.info(extracted)["page_count"] == 1
    assert "Public" in paperpilot.extract_text(extracted)


def test_batch2_ai_rag_and_automation():
    import json
    p1 = _make_minimal_pdf("Contact alice@example.com for PaperPilot")
    p2 = _make_minimal_pdf("Second page without email")
    merged = paperpilot.merge([p1, p2])

    # search
    hits = paperpilot.search(merged, "PaperPilot")
    assert hits == [1]

    # scan_pii
    pii_report = json.loads(paperpilot.scan_pii(p1))
    assert pii_report["total_findings"] >= 1

    # extract_tables
    tables_res = json.loads(paperpilot.extract_tables(p1))
    assert "total_tables" in tables_res

    # bookmarks
    bm = json.loads(paperpilot.bookmarks(p1))
    assert isinstance(bm, list)

    # to_html & to_json
    html = paperpilot.to_html(p1)
    assert "<html" in html.lower() or "<div" in html.lower() or "PaperPilot" in html

    doc_json = json.loads(paperpilot.to_json(p1, "test.pdf"))
    assert isinstance(doc_json, dict)

    # set_metadata
    with_meta = paperpilot.set_metadata(p1, title="Test Title", author="Test Author")
    assert paperpilot.info(with_meta)["page_count"] == 1

    # page_numbers
    numbered = paperpilot.page_numbers(merged, position="bottom-center", format="{page}/{total}")
    assert paperpilot.info(numbered)["page_count"] == 2

    # scale_pages
    scaled = paperpilot.scale_pages(p1, target_size="A4", scale_factor=1.0)
    assert paperpilot.info(scaled)["page_count"] == 1
