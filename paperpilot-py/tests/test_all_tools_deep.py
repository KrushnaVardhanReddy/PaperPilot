"""Deep, unmocked integration tests for all 68 exported functions and 13 list_tools() entries in paperpilot."""

from __future__ import annotations

import io
import json
import zipfile
from pathlib import Path

import pytest
import paperpilot


# ---------------------------------------------------------------------------
# Minimal, valid multi-page PDF builder (pure Python, no external deps)
# ---------------------------------------------------------------------------

def _build_pdf(page_texts: list[str], title: str = "Test Doc", author: str = "PaperPilot") -> bytes:
    """Build a valid PDF 1.4 with one page per entry in page_texts."""
    objects: list[bytes] = []

    # 1: Catalog
    objects.append(b"<< /Type /Catalog /Pages 2 0 R >>")
    # 2: Pages (placeholder, filled after page objects are known)
    objects.append(b"")
    # 3: Font
    objects.append(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>")

    page_obj_nums: list[int] = []
    for text in page_texts:
        # Escape parentheses and backslashes in PDF string literal
        escaped = text.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")
        stream_data = f"BT /F1 12 Tf 72 720 Td ({escaped}) Tj ET".encode("latin-1")
        content_obj = (
            f"<< /Length {len(stream_data)} >>\nstream\n".encode("ascii")
            + stream_data
            + b"\nendstream"
        )
        content_num = len(objects) + 1
        objects.append(content_obj)

        page_num = len(objects) + 1
        page_obj = (
            f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] "
            f"/Resources << /Font << /F1 3 0 R >> >> /Contents {content_num} 0 R >>"
        ).encode("ascii")
        objects.append(page_obj)
        page_obj_nums.append(page_num)

    kids = " ".join(f"{n} 0 R" for n in page_obj_nums)
    objects[1] = f"<< /Type /Pages /Kids [{kids}] /Count {len(page_obj_nums)} >>".encode("ascii")

    # Info dict
    info_num = len(objects) + 1
    objects.append(
        f"<< /Title ({title}) /Author ({author}) >>".encode("latin-1")
    )

    out = bytearray(b"%PDF-1.4\n")
    offsets: list[int] = [0]
    for idx, obj in enumerate(objects, start=1):
        offsets.append(len(out))
        out.extend(f"{idx} 0 obj\n".encode("ascii"))
        out.extend(obj)
        out.extend(b"\nendobj\n")

    xref_offset = len(out)
    out.extend(f"xref\n0 {len(objects) + 1}\n".encode("ascii"))
    out.extend(b"0000000000 65535 f \n")
    for off in offsets[1:]:
        out.extend(f"{off:010d} 00000 n \n".encode("ascii"))

    out.extend(
        f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R /Info {info_num} 0 R >>\n"
        f"startxref\n{xref_offset}\n%%EOF\n".encode("ascii")
    )
    return bytes(out)


def assert_valid_pdf_pages(
    pdf_bytes: bytes,
    expected_pages: int,
    expected_page_substrings: list[str] | None = None,
) -> None:
    """Validate PDF header/trailer, page_count, and every individual page via extract_pages + extract_text."""
    assert isinstance(pdf_bytes, (bytes, bytearray))
    assert pdf_bytes.startswith(b"%PDF-"), "Missing %PDF- header"
    assert b"%%EOF" in pdf_bytes, "Missing %%EOF trailer"

    meta = paperpilot.info(pdf_bytes)
    assert meta["page_count"] == expected_pages, (
        f"Expected {expected_pages} pages, got {meta['page_count']}"
    )

    for page_num in range(1, expected_pages + 1):
        single = paperpilot.extract_pages(pdf_bytes, [page_num])
        assert single.startswith(b"%PDF-")
        assert b"%%EOF" in single
        assert paperpilot.info(single)["page_count"] == 1

        page_text = paperpilot.extract_text(pdf_bytes, pages=[page_num])
        assert isinstance(page_text, str)
        if expected_page_substrings is not None:
            expected_sub = expected_page_substrings[page_num - 1]
            assert expected_sub in page_text, (
                f"Page {page_num} text {page_text!r} missing {expected_sub!r}"
            )


@pytest.fixture(scope="module")
def sample_pdf_3p() -> bytes:
    return _build_pdf(
        [
            "Page 1 Alpha INV-2026-001",
            "Page 2 Beta alice@example.com 555-123-4567",
            "Page 3 Gamma SecretToken",
        ],
        title="Sample 3P",
        author="Tester",
    )


@pytest.fixture(scope="module")
def sample_pdf_2p() -> bytes:
    return _build_pdf(
        [
            "Second Doc Page 1 Delta",
            "Second Doc Page 2 Epsilon",
        ],
        title="Sample 2P",
        author="Tester2",
    )


# ---------------------------------------------------------------------------
# 1. Tool Discovery & run_tool (12 tools in list_tools)
# ---------------------------------------------------------------------------

def test_list_tools():
    tools = paperpilot.list_tools()
    assert isinstance(tools, list)
    assert len(tools) == 14
    ids = {t["id"] for t in tools}
    assert ids == {
        "merge", "split", "compress", "to_markdown", "extract_text",
        "chunk_rag", "redact", "encrypt", "info", "repair", "rotate", "watermark",
        "ocr-image",
        "to_tree",
    }
    for t in tools:
        assert t["name"]
        assert t["description"]
        assert t["category"]


def test_run_tool_all_12_tools(sample_pdf_3p: bytes, tmp_path: Path):
    pdf_path = tmp_path / "sample.pdf"
    pdf_path.write_bytes(sample_pdf_3p)

    # list_tools via run_tool
    lt_res = json.loads(paperpilot.run_tool("list_tools", "{}"))
    assert len(lt_res) == 14

    # info via run_tool
    info_res = json.loads(paperpilot.run_tool("info", json.dumps({"input_path": str(pdf_path)})))
    assert info_res["page_count"] == 3
    assert "version" in info_res

    # extract_text via run_tool
    text_res = json.loads(
        paperpilot.run_tool("extract_text", json.dumps({"input_path": str(pdf_path), "pages": [2]}))
    )
    assert any("Page 2 Beta" in page_t for page_t in text_res["text"])

    # Remaining 10 registered tools direct caller to dedicated Python function
    for tool_id in [
        "merge", "split", "compress", "to_markdown", "chunk_rag",
        "redact", "encrypt", "repair", "rotate", "watermark",
    ]:
        with pytest.raises(Exception, match="dedicated Python function"):
            paperpilot.run_tool(tool_id, "{}")


# ---------------------------------------------------------------------------
# 2. Core PDF Functions & *_bytes Variants
# ---------------------------------------------------------------------------

def test_merge(sample_pdf_3p: bytes, sample_pdf_2p: bytes):
    merged = paperpilot.merge([sample_pdf_3p, sample_pdf_2p])
    assert_valid_pdf_pages(
        merged, 5,
        ["Page 1 Alpha", "Page 2 Beta", "Page 3 Gamma", "Second Doc Page 1", "Second Doc Page 2"],
    )


def test_merge_bytes(sample_pdf_3p: bytes, sample_pdf_2p: bytes):
    merged = paperpilot.merge_bytes([sample_pdf_3p, sample_pdf_2p])
    assert_valid_pdf_pages(merged, 5)


def test_split(sample_pdf_3p: bytes):
    parts = paperpilot.split(sample_pdf_3p, "1,2")
    assert len(parts) == 3
    assert_valid_pdf_pages(parts[0], 1, ["Page 1 Alpha"])
    assert_valid_pdf_pages(parts[1], 1, ["Page 2 Beta"])
    assert_valid_pdf_pages(parts[2], 1, ["Page 3 Gamma"])


def test_split_bytes(sample_pdf_3p: bytes):
    parts = paperpilot.split_bytes(sample_pdf_3p, "2")
    assert len(parts) == 2
    assert_valid_pdf_pages(parts[0], 2, ["Page 1 Alpha", "Page 2 Beta"])
    assert_valid_pdf_pages(parts[1], 1, ["Page 3 Gamma"])


def test_compress(sample_pdf_3p: bytes):
    out = paperpilot.compress(sample_pdf_3p, level="medium")
    assert_valid_pdf_pages(out, 3, ["Page 1 Alpha", "Page 2 Beta", "Page 3 Gamma"])


def test_compress_bytes(sample_pdf_3p: bytes):
    out = paperpilot.compress_bytes(sample_pdf_3p, level="high")
    assert_valid_pdf_pages(out, 3)


def test_to_markdown(sample_pdf_3p: bytes):
    md = paperpilot.to_markdown(sample_pdf_3p)
    assert isinstance(md, str)
    assert "Page 1 Alpha" in md
    assert "Page 3 Gamma" in md


def test_to_markdown_bytes(sample_pdf_3p: bytes):
    md = paperpilot.to_markdown_bytes(sample_pdf_3p)
    assert "Page 2 Beta" in md


def test_extract_text(sample_pdf_3p: bytes):
    full = paperpilot.extract_text(sample_pdf_3p)
    assert "Page 1 Alpha" in full and "Page 3 Gamma" in full
    p2 = paperpilot.extract_text(sample_pdf_3p, pages=[2])
    assert "Page 2 Beta" in p2
    assert "Page 1 Alpha" not in p2


def test_extract_text_bytes(sample_pdf_3p: bytes):
    p1 = paperpilot.extract_text_bytes(sample_pdf_3p, pages=[1])
    assert "Page 1 Alpha" in p1


def test_chunk_rag(sample_pdf_3p: bytes):
    chunks = paperpilot.chunk_rag(sample_pdf_3p, max_tokens=128, overlap=16)
    assert isinstance(chunks, list)
    assert len(chunks) >= 1
    assert any("Page 1 Alpha" in c["text"] for c in chunks)


def test_chunk_rag_bytes(sample_pdf_3p: bytes):
    chunks = paperpilot.chunk_rag_bytes(sample_pdf_3p, max_tokens=128, overlap=16)
    assert len(chunks) >= 1


def test_redact(sample_pdf_3p: bytes):
    redacted = paperpilot.redact(sample_pdf_3p, ["SecretToken"], overlay_text="[REDACTED]")
    assert_valid_pdf_pages(redacted, 3)
    p3_text = paperpilot.extract_text(redacted, pages=[3])
    assert "SecretToken" not in p3_text


def test_redact_bytes(sample_pdf_3p: bytes):
    redacted = paperpilot.redact_bytes(sample_pdf_3p, ["SecretToken"])
    assert_valid_pdf_pages(redacted, 3)


def test_encrypt_and_decrypt(sample_pdf_3p: bytes):
    enc = paperpilot.encrypt(sample_pdf_3p, user_password="user123", owner_password="owner123")
    assert enc.startswith(b"%PDF-")
    assert b"%%EOF" in enc
    dec = paperpilot.decrypt(enc, password="user123")
    assert_valid_pdf_pages(dec, 3, ["Page 1 Alpha", "Page 2 Beta", "Page 3 Gamma"])


def test_encrypt_bytes_and_decrypt_bytes(sample_pdf_3p: bytes):
    enc = paperpilot.encrypt_bytes(sample_pdf_3p, user_password="pw1", owner_password="pw2")
    assert enc.startswith(b"%PDF-")
    dec = paperpilot.decrypt_bytes(enc, password="pw1")
    assert_valid_pdf_pages(dec, 3)


def test_info(sample_pdf_3p: bytes):
    meta = paperpilot.info(sample_pdf_3p)
    assert meta["page_count"] == 3
    assert isinstance(meta["version"], str)


def test_info_bytes(sample_pdf_3p: bytes):
    meta = paperpilot.info_bytes(sample_pdf_3p)
    assert meta["page_count"] == 3


def test_repair(sample_pdf_3p: bytes):
    repaired = paperpilot.repair(sample_pdf_3p)
    assert_valid_pdf_pages(repaired, 3, ["Page 1 Alpha", "Page 2 Beta", "Page 3 Gamma"])


def test_repair_bytes(sample_pdf_3p: bytes):
    repaired = paperpilot.repair_bytes(sample_pdf_3p)
    assert_valid_pdf_pages(repaired, 3)


def test_rotate(sample_pdf_3p: bytes):
    rotated = paperpilot.rotate(sample_pdf_3p, 90, pages=[1, 3])
    assert_valid_pdf_pages(rotated, 3, ["Page 1 Alpha", "Page 2 Beta", "Page 3 Gamma"])


def test_rotate_bytes(sample_pdf_3p: bytes):
    rotated = paperpilot.rotate_bytes(sample_pdf_3p, 180)
    assert_valid_pdf_pages(rotated, 3)


def test_watermark(sample_pdf_3p: bytes):
    wm = paperpilot.watermark(sample_pdf_3p, "CONFIDENTIAL", angle=45.0, opacity=0.3, pages=[1, 2])
    assert_valid_pdf_pages(wm, 3)


def test_watermark_bytes(sample_pdf_3p: bytes):
    wm = paperpilot.watermark_bytes(sample_pdf_3p, "DRAFT", font_size=36.0, color="#FF0000")
    assert_valid_pdf_pages(wm, 3)


# ---------------------------------------------------------------------------
# 3. Page & Document Manipulation
# ---------------------------------------------------------------------------

def test_sanitize(sample_pdf_3p: bytes):
    out = paperpilot.sanitize(sample_pdf_3p, remove_metadata=True)
    assert_valid_pdf_pages(out, 3)


def test_sanitize_bytes(sample_pdf_3p: bytes):
    out = paperpilot.sanitize_bytes(sample_pdf_3p)
    assert_valid_pdf_pages(out, 3)


def test_flatten(sample_pdf_3p: bytes):
    out = paperpilot.flatten(sample_pdf_3p)
    assert_valid_pdf_pages(out, 3)


def test_delete_pages(sample_pdf_3p: bytes):
    out = paperpilot.delete_pages(sample_pdf_3p, [2])
    assert_valid_pdf_pages(out, 2, ["Page 1 Alpha", "Page 3 Gamma"])


def test_reorder_pages(sample_pdf_3p: bytes):
    out = paperpilot.reorder_pages(sample_pdf_3p, [3, 1, 2])
    assert_valid_pdf_pages(out, 3, ["Page 3 Gamma", "Page 1 Alpha", "Page 2 Beta"])


def test_extract_pages(sample_pdf_3p: bytes):
    out = paperpilot.extract_pages(sample_pdf_3p, [2, 3])
    assert_valid_pdf_pages(out, 2, ["Page 2 Beta", "Page 3 Gamma"])


def test_extract_pages_bytes(sample_pdf_3p: bytes):
    out = paperpilot.extract_pages_bytes(sample_pdf_3p, [1, 3])
    assert_valid_pdf_pages(out, 2, ["Page 1 Alpha", "Page 3 Gamma"])


def test_crop(sample_pdf_3p: bytes):
    out = paperpilot.crop(sample_pdf_3p, 10.0, 10.0, 500.0, 700.0)
    assert_valid_pdf_pages(out, 3)


def test_compare(sample_pdf_3p: bytes, sample_pdf_2p: bytes):
    same = paperpilot.compare(sample_pdf_3p, sample_pdf_3p)
    assert same["diff_detected"] is False
    diff = paperpilot.compare(sample_pdf_3p, sample_pdf_2p)
    assert diff["diff_detected"] is True


def test_scale_pages(sample_pdf_3p: bytes):
    out = paperpilot.scale_pages(sample_pdf_3p, target_size="A4", scale_factor=0.9)
    assert_valid_pdf_pages(out, 3)


def test_page_numbers(sample_pdf_3p: bytes):
    out = paperpilot.page_numbers(sample_pdf_3p, position="bottom-center", format="{n}/{total}")
    assert_valid_pdf_pages(out, 3)


def test_bates(sample_pdf_3p: bytes):
    out = paperpilot.bates(sample_pdf_3p, start_number=100, prefix="DOC-", padding=5)
    assert_valid_pdf_pages(out, 3)


def test_header_footer(sample_pdf_3p: bytes):
    out = paperpilot.header_footer(sample_pdf_3p, "Internal Use Only", position="top-center")
    assert_valid_pdf_pages(out, 3)


def test_set_metadata(sample_pdf_3p: bytes):
    out = paperpilot.set_metadata(
        sample_pdf_3p,
        title="Updated Title",
        author="Updated Author",
        subject="Testing",
        keywords="pdf,rust",
    )
    assert_valid_pdf_pages(out, 3)


# ---------------------------------------------------------------------------
# 4. Analysis, Extraction & Conversion
# ---------------------------------------------------------------------------

def test_extract_tables(sample_pdf_3p: bytes):
    res = paperpilot.extract_tables(sample_pdf_3p, format="json")
    assert isinstance(res, str)
    json.loads(res)


def test_search(sample_pdf_3p: bytes):
    pages = paperpilot.search(sample_pdf_3p, "Beta")
    assert pages == [2]


def test_scan_pii(sample_pdf_3p: bytes):
    res = paperpilot.scan_pii(sample_pdf_3p)
    assert isinstance(res, str)
    assert "alice@example.com" in res


def test_bookmarks(sample_pdf_3p: bytes):
    res = paperpilot.bookmarks(sample_pdf_3p)
    assert isinstance(res, str)


def test_to_html(sample_pdf_3p: bytes):
    html = paperpilot.to_html(sample_pdf_3p)
    assert "<html" in html.lower() or "<div" in html.lower()
    assert "Page 1 Alpha" in html


def test_to_json(sample_pdf_3p: bytes):
    raw = paperpilot.to_json(sample_pdf_3p, document_name="sample.pdf")
    data = json.loads(raw)
    assert isinstance(data, dict)


def test_validate(sample_pdf_3p: bytes):
    res = paperpilot.validate(sample_pdf_3p)
    assert isinstance(res, dict)


def test_hash_pdf(sample_pdf_3p: bytes, tmp_path: Path):
    p = tmp_path / "hash_target.pdf"
    p.write_bytes(sample_pdf_3p)
    digest = paperpilot.hash_pdf(str(p))
    assert isinstance(digest, str)
    assert len(digest) >= 32


def test_burst(sample_pdf_3p: bytes, tmp_path: Path):
    out_dir = tmp_path / "burst_out"
    out_dir.mkdir()
    files = paperpilot.burst(sample_pdf_3p, str(out_dir))
    assert len(files) == 3
    for idx, fpath in enumerate(files, start=1):
        data = Path(fpath).read_bytes()
        assert_valid_pdf_pages(data, 1, [f"Page {idx}"])


def test_linearize(sample_pdf_3p: bytes):
    out = paperpilot.linearize(sample_pdf_3p)
    assert_valid_pdf_pages(out, 3)


def test_cleanup(sample_pdf_3p: bytes):
    out = paperpilot.cleanup(sample_pdf_3p, sensitivity=1)
    assert_valid_pdf_pages(out, 3)


def test_classify(sample_pdf_3p: bytes):
    res = paperpilot.classify(sample_pdf_3p)
    assert isinstance(res, str)
    assert len(res) > 0


def test_extract_images(sample_pdf_3p: bytes, tmp_path: Path):
    out_dir = tmp_path / "img_out"
    out_dir.mkdir()
    files = paperpilot.extract_images(sample_pdf_3p, str(out_dir))
    assert isinstance(files, list)


def test_auto_rotate(sample_pdf_3p: bytes):
    out = paperpilot.auto_rotate(sample_pdf_3p)
    assert_valid_pdf_pages(out, 3)


def test_booklet(sample_pdf_3p: bytes):
    out = paperpilot.booklet(sample_pdf_3p)
    assert out.startswith(b"%PDF-")
    assert b"%%EOF" in out
    assert paperpilot.info(out)["page_count"] >= 1


def test_dedup_streams(sample_pdf_3p: bytes):
    out = paperpilot.dedup_streams(sample_pdf_3p)
    assert_valid_pdf_pages(out, 3)


def test_extract_patterns(sample_pdf_3p: bytes):
    res = paperpilot.extract_patterns(sample_pdf_3p, r"INV-\d{4}-\d{3}")
    assert "INV-2026-001" in res


def test_invert_colors(sample_pdf_3p: bytes):
    out = paperpilot.invert_colors(sample_pdf_3p)
    assert_valid_pdf_pages(out, 3)


def test_merge_alternate(sample_pdf_3p: bytes, sample_pdf_2p: bytes):
    out = paperpilot.merge_alternate(sample_pdf_3p, sample_pdf_2p)
    assert_valid_pdf_pages(
        out, 5,
        ["Page 1 Alpha", "Second Doc Page 1", "Page 2 Beta", "Second Doc Page 2", "Page 3 Gamma"],
    )


def test_nup(sample_pdf_3p: bytes):
    out = paperpilot.nup(sample_pdf_3p, pages_per_sheet=2)
    assert_valid_pdf_pages(out, 2)


def test_posterize(sample_pdf_3p: bytes):
    out = paperpilot.posterize(sample_pdf_3p, sheet_size="A4")
    assert out.startswith(b"%PDF-")
    assert b"%%EOF" in out
    assert paperpilot.info(out)["page_count"] >= 3


def test_remove_signatures(sample_pdf_3p: bytes):
    out = paperpilot.remove_signatures(sample_pdf_3p)
    assert_valid_pdf_pages(out, 3)


def test_split_by_outline(sample_pdf_3p: bytes):
    out = paperpilot.split_by_outline(sample_pdf_3p)
    assert out[:2] == b"PK"
    with zipfile.ZipFile(io.BytesIO(out)) as zf:
        names = zf.namelist()
        assert len(names) == 3
        for idx, name in enumerate(names, start=1):
            assert_valid_pdf_pages(zf.read(name), 1, [f"Page {idx}"])


def test_stamp(sample_pdf_3p: bytes):
    # 1x1 transparent PNG base64
    tiny_png_b64 = (
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII="
    )
    out = paperpilot.stamp(sample_pdf_3p, tiny_png_b64)
    assert_valid_pdf_pages(out, 3)


def test_to_epub(sample_pdf_3p: bytes):
    epub = paperpilot.to_epub(sample_pdf_3p)
    assert isinstance(epub, bytes)
    assert epub[:2] == b"PK"  # EPUB is a ZIP archive


def test_to_pdfa(sample_pdf_3p: bytes):
    out = paperpilot.to_pdfa(sample_pdf_3p)
    assert_valid_pdf_pages(out, 3)
