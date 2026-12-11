"""Unmocked integration tests for paperpilot-py using real PDF fixtures."""

from __future__ import annotations

import json
from pathlib import Path
import pytest

import paperpilot

REPO_ROOT = Path(__file__).resolve().parents[2]
E2E_DIR = REPO_ROOT / "tests" / "e2e_fixtures"
SAMPLE_PDF = REPO_ROOT / "paperpilot-pdf" / "tests" / "fixtures" / "sample.pdf"
SMALLPDF_GUIDE = REPO_ROOT / "fixtures" / "Get_Started_With_Smallpdf.pdf"
MULTI_PAGE_PDF = E2E_DIR / "multi_page.pdf"
FORM_PDF = E2E_DIR / "form.pdf"
FORM_FILLED_PDF = E2E_DIR / "form_filled.pdf"
CONTRACT_V1 = REPO_ROOT / "test_samples" / "contract_v1.pdf"
CONTRACT_V2 = REPO_ROOT / "test_samples" / "contract_v2.pdf"
SCAN_PDF = REPO_ROOT / "apps" / "desktop" / "tests" / "fixtures" / "automation" / "scan.pdf"


def _require_bytes(path: Path) -> bytes:
    assert path.exists(), f"Fixture not found: {path}"
    return path.read_bytes()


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


def test_info_and_info_bytes_on_real_pdfs():
    for path in [SAMPLE_PDF, SMALLPDF_GUIDE, MULTI_PAGE_PDF, FORM_PDF]:
        data = _require_bytes(path)
        meta = _validate_pdf_pages(data)
        meta_b = paperpilot.info_bytes(data)
        assert meta["page_count"] == meta_b["page_count"]


def test_extract_text_markdown_html_json_and_bookmarks():
    data = _require_bytes(SMALLPDF_GUIDE)

    text = paperpilot.extract_text(data)
    text_b = paperpilot.extract_text_bytes(data)
    assert len(text.strip()) > 0
    assert text == text_b

    md = paperpilot.to_markdown(data)
    md_b = paperpilot.to_markdown_bytes(data)
    assert len(md.strip()) > 0
    assert md == md_b

    html = paperpilot.to_html(data)
    assert "<" in html and len(html.strip()) > 0

    js = paperpilot.to_json(data)
    assert len(js.strip()) > 0

    bms = paperpilot.bookmarks(data)
    assert isinstance(json.loads(bms), list)


def test_chunk_rag_search_scan_pii_and_extract_tables():
    data = _require_bytes(SMALLPDF_GUIDE)

    chunks = paperpilot.chunk_rag(data, max_tokens=256, overlap=32)
    chunks_b = paperpilot.chunk_rag_bytes(data, max_tokens=256, overlap=32)
    assert len(chunks) >= 1
    assert len(chunks) == len(chunks_b)
    assert "text" in chunks[0] and "token_count" in chunks[0]

    hits = paperpilot.search(data, "Smallpdf")
    assert isinstance(hits, list)
    assert len(hits) >= 1

    pii = paperpilot.scan_pii(data)
    pii_data = json.loads(pii)
    assert "total_findings" in pii_data and isinstance(pii_data["findings"], list)

    tables = paperpilot.extract_tables(data)
    tables_data = json.loads(tables)
    assert "total_tables" in tables_data and isinstance(tables_data["tables"], list)


def test_merge_split_extract_delete_reorder_pages():
    multi_data = _require_bytes(MULTI_PAGE_PDF)
    sample_data = _require_bytes(SAMPLE_PDF)
    multi_pages = paperpilot.info(multi_data)["page_count"]
    sample_pages = paperpilot.info(sample_data)["page_count"]
    assert multi_pages >= 2

    # Merge
    merged = paperpilot.merge([multi_data, sample_data])
    merged_b = paperpilot.merge_bytes([multi_data, sample_data])
    expected_total = multi_pages + sample_pages
    _validate_pdf_pages(merged, expected_pages=expected_total)
    _validate_pdf_pages(merged_b, expected_pages=expected_total)
    assert paperpilot.extract_text(merged).strip() != ""
    assert paperpilot.extract_text(merged_b).strip() != ""

    # Split
    parts = paperpilot.split(multi_data, "1")
    parts_b = paperpilot.split_bytes(multi_data, "1")
    assert len(parts) == len(parts_b) >= 2
    assert paperpilot.info(parts[0])["page_count"] == 1
    assert paperpilot.extract_text(parts[0]).strip() != ""
    assert paperpilot.extract_text(parts_b[0]).strip() != ""

    # Extract pages
    extracted = paperpilot.extract_pages(multi_data, [1, 2])
    extracted_b = paperpilot.extract_pages_bytes(multi_data, [1, 2])
    assert paperpilot.info(extracted)["page_count"] == 2
    assert paperpilot.info_bytes(extracted_b)["page_count"] == 2
    assert paperpilot.extract_text(extracted).strip() != ""
    assert paperpilot.extract_text(extracted_b).strip() != ""

    # Delete pages
    deleted = paperpilot.delete_pages(multi_data, [1])
    assert paperpilot.info(deleted)["page_count"] == multi_pages - 1
    assert paperpilot.extract_text(deleted).strip() != ""

    # Reorder pages
    order = list(range(multi_pages, 0, -1))
    reordered = paperpilot.reorder_pages(multi_data, order)
    assert paperpilot.info(reordered)["page_count"] == multi_pages
    assert paperpilot.extract_text(reordered).strip() != ""


def test_rotate_crop_scale_page_numbers_and_watermark():
    data = _require_bytes(MULTI_PAGE_PDF)
    orig_count = paperpilot.info(data)["page_count"]

    rot = paperpilot.rotate(data, degrees=90)
    rot_b = paperpilot.rotate_bytes(data, degrees=90)
    _validate_pdf_pages(rot, expected_pages=orig_count)
    _validate_pdf_pages(rot_b, expected_pages=orig_count)

    cropped = paperpilot.crop(data, left=10.0, bottom=10.0, right=500.0, top=700.0)
    _validate_pdf_pages(cropped, expected_pages=orig_count)

    scaled = paperpilot.scale_pages(data, "A4")
    _validate_pdf_pages(scaled, expected_pages=orig_count)

    numbered = paperpilot.page_numbers(data)
    _validate_pdf_pages(numbered, expected_pages=orig_count)

    wm = paperpilot.watermark(data, "DRAFT", angle=45.0, opacity=0.3)
    wm_b = paperpilot.watermark_bytes(data, "DRAFT", angle=45.0, opacity=0.3)
    assert paperpilot.info(wm)["page_count"] == orig_count
    assert paperpilot.info_bytes(wm_b)["page_count"] == orig_count
    assert paperpilot.extract_text(wm).strip() != ""
    assert paperpilot.extract_text(wm_b).strip() != ""


def test_compress_redact_encrypt_decrypt_repair_sanitize_flatten_metadata():
    data = _require_bytes(FORM_FILLED_PDF)
    orig_count = paperpilot.info(data)["page_count"]

    comp = paperpilot.compress(data, level="medium")
    comp_b = paperpilot.compress_bytes(data, level="medium")
    assert comp.startswith(b"%PDF-") and comp_b.startswith(b"%PDF-")
    assert paperpilot.extract_text(comp).strip() != ""
    assert paperpilot.extract_text(comp_b).strip() != ""

    red = paperpilot.redact(data, ["Name", "Address"])
    red_b = paperpilot.redact_bytes(data, ["Name", "Address"])
    assert red.startswith(b"%PDF-") and red_b.startswith(b"%PDF-")
    assert paperpilot.extract_text(red).strip() != ""
    assert paperpilot.extract_text(red_b).strip() != ""

    enc = paperpilot.encrypt(data, user_password="secret")
    enc_b = paperpilot.encrypt_bytes(data, user_password="secret")
    assert enc.startswith(b"%PDF-") and enc_b.startswith(b"%PDF-")

    dec = paperpilot.decrypt(enc, password="secret")
    dec_b = paperpilot.decrypt_bytes(enc_b, password="secret")
    assert paperpilot.info(dec)["page_count"] == orig_count
    assert paperpilot.info_bytes(dec_b)["page_count"] == orig_count
    assert paperpilot.extract_text(dec).strip() != ""
    assert paperpilot.extract_text(dec_b).strip() != ""

    rep = paperpilot.repair(data)
    rep_b = paperpilot.repair_bytes(data)
    assert paperpilot.info(rep)["page_count"] == orig_count
    assert paperpilot.info_bytes(rep_b)["page_count"] == orig_count
    assert paperpilot.extract_text(rep).strip() != ""
    assert paperpilot.extract_text(rep_b).strip() != ""

    san = paperpilot.sanitize(data)
    san_b = paperpilot.sanitize_bytes(data)
    assert paperpilot.info(san)["page_count"] == orig_count
    assert paperpilot.info_bytes(san_b)["page_count"] == orig_count
    assert paperpilot.extract_text(san).strip() != ""
    assert paperpilot.extract_text(san_b).strip() != ""

    flat = paperpilot.flatten(data)
    assert paperpilot.info(flat)["page_count"] == orig_count
    assert paperpilot.extract_text(flat).strip() != ""

    meta_pdf = paperpilot.set_metadata(data, title="Real PDF Test", author="PaperPilot")
    assert meta_pdf.startswith(b"%PDF-")
    assert paperpilot.info(meta_pdf)["page_count"] == orig_count
    assert paperpilot.extract_text(meta_pdf).strip() != ""


def test_compare_real_contracts():
    c1 = _require_bytes(CONTRACT_V1)
    c2 = _require_bytes(CONTRACT_V2)

    same = paperpilot.compare(c1, c1)
    diff = paperpilot.compare(c1, c2)
    assert isinstance(same, (dict, list, str))
    assert isinstance(diff, (dict, list, str))


def test_scan_pdf_handles_image_only_pdf():
    data = _require_bytes(SCAN_PDF)
    meta = paperpilot.info(data)
    assert meta["page_count"] >= 1
    text = paperpilot.extract_text(data)
    assert isinstance(text, str)


def test_list_tools_and_run_tool_on_real_pdf():
    if not SAMPLE_PDF.exists():
        pytest.skip(f"Fixture not found: {SAMPLE_PDF}")
    tools = paperpilot.list_tools()
    assert isinstance(tools, list)
    assert len(tools) > 0

    res = paperpilot.run_tool("info", json.dumps({"input_path": str(SAMPLE_PDF)}))
    assert res is not None


def test_batch3_inspect_and_extract_on_real_pdf(tmp_path):
    data = _require_bytes(SAMPLE_PDF)
    val = paperpilot.validate(data)
    assert isinstance(val, dict)
    assert val["valid"] is True

    h = paperpilot.hash_pdf(str(SAMPLE_PDF))
    assert isinstance(h, str) and len(h) > 0

    cls = json.loads(paperpilot.classify(data))
    assert cls is None or isinstance(cls, dict)

    pat = json.loads(paperpilot.extract_patterns(data, r"\d+"))
    assert isinstance(pat, dict)
    assert "findings" in pat

    img_dir = tmp_path / "images"
    img_dir.mkdir()
    imgs = paperpilot.extract_images(data, str(img_dir))
    assert isinstance(imgs, list)

    burst_dir = tmp_path / "burst"
    burst_dir.mkdir()
    pages = paperpilot.burst(data, str(burst_dir))
    assert isinstance(pages, list)
    assert len(pages) == paperpilot.info(data)["page_count"]
    assert paperpilot.extract_text(Path(pages[0]).read_bytes()).strip() != ""


def test_batch3_transform_and_convert_on_real_pdf():
    data = _require_bytes(SAMPLE_PDF)

    for fn, args in [
        (paperpilot.bates, (data, 1, "DOC-", 4, "bottom-right")),
        (paperpilot.header_footer, (data, "CONFIDENTIAL", "top-center")),
        (paperpilot.linearize, (data,)),
        (paperpilot.cleanup, (data, 1)),
        (paperpilot.auto_rotate, (data,)),
        (paperpilot.booklet, (data,)),
        (paperpilot.dedup_streams, (data,)),
        (paperpilot.invert_colors, (data,)),
        (paperpilot.nup, (data, 2)),
        (paperpilot.posterize, (data, "A4")),
        (paperpilot.remove_signatures, (data,)),
        (paperpilot.to_pdfa, (data,)),
    ]:
        out = fn(*args)
        assert isinstance(out, bytes) and len(out) > 0
        assert paperpilot.info(out)["page_count"] >= 1
        assert paperpilot.extract_text(out).strip() != ""

    alt = paperpilot.merge_alternate(data, data)
    assert isinstance(alt, bytes)
    assert paperpilot.info(alt)["page_count"] == paperpilot.info(data)["page_count"] * 2
    assert paperpilot.extract_text(alt).strip() != ""

    epub = paperpilot.to_epub(data)
    assert isinstance(epub, bytes) and epub.startswith(b"PK")

    outline_zip = paperpilot.split_by_outline(data)
    assert isinstance(outline_zip, bytes) and outline_zip.startswith(b"PK")

    # 1x1 transparent PNG base64 for stamp
    png_b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII="
    stamped = paperpilot.stamp(data, png_b64)
    assert isinstance(stamped, bytes) and len(stamped) > 0
    assert paperpilot.info(stamped)["page_count"] >= 1
    assert paperpilot.extract_text(stamped).strip() != ""


def test_langchain_and_llamaindex_loaders_on_real_pdf(monkeypatch):
    import sys
    import types

    py_src = str(REPO_ROOT / "paperpilot-py" / "python")
    if py_src not in sys.path:
        sys.path.insert(0, py_src)

    from paperpilot_loaders import PaperPilotPDFLoader, PaperPilotPDFReader

    if not SMALLPDF_GUIDE.exists():
        pytest.skip(f"Fixture not found: {SMALLPDF_GUIDE}")

    with pytest.raises(ValueError):
        PaperPilotPDFLoader(SMALLPDF_GUIDE, mode="invalid")  # type: ignore[arg-type]
    with pytest.raises(ValueError):
        PaperPilotPDFReader(mode="invalid")  # type: ignore[arg-type]

    class _FakeLCDoc:
        def __init__(self, page_content: str, metadata: dict):
            self.page_content = page_content
            self.metadata = metadata

    class _FakeLIDoc:
        def __init__(self, text: str, metadata: dict):
            self.text = text
            self.metadata = metadata

    lc_core = types.ModuleType("langchain_core")
    lc_docs = types.ModuleType("langchain_core.documents")
    lc_docs.Document = _FakeLCDoc  # type: ignore[attr-defined]
    monkeypatch.setitem(sys.modules, "langchain_core", lc_core)
    monkeypatch.setitem(sys.modules, "langchain_core.documents", lc_docs)

    li_pkg = types.ModuleType("llama_index")
    li_core = types.ModuleType("llama_index.core")
    li_schema = types.ModuleType("llama_index.core.schema")
    li_schema.Document = _FakeLIDoc  # type: ignore[attr-defined]
    monkeypatch.setitem(sys.modules, "llama_index", li_pkg)
    monkeypatch.setitem(sys.modules, "llama_index.core", li_core)
    monkeypatch.setitem(sys.modules, "llama_index.core.schema", li_schema)

    for mode in ("markdown", "text", "chunks"):
        lc_result = PaperPilotPDFLoader(
            SMALLPDF_GUIDE, mode=mode, max_tokens=256, overlap=32  # type: ignore[arg-type]
        ).load()
        assert len(lc_result) >= 1
        assert len(lc_result[0].page_content.strip()) > 0
        assert lc_result[0].metadata["page_count"] >= 1

        li_result = PaperPilotPDFReader(
            mode=mode, max_tokens=256, overlap=32  # type: ignore[arg-type]
        ).load_data(SMALLPDF_GUIDE, extra_info={"corpus": "test"})
        assert len(li_result) >= 1
        assert len(li_result[0].text.strip()) > 0
        assert li_result[0].metadata["corpus"] == "test"
        assert li_result[0].metadata["page_count"] >= 1
