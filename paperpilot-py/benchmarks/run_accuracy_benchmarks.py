#!/usr/bin/env python3
"""Deterministic layout & table accuracy benchmarks for PaperPilot."""

from __future__ import annotations

import json
import re
import tempfile
from collections import Counter
from pathlib import Path
from typing import Any

import paperpilot


def _pdf_escape(text: str) -> str:
    return text.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")


def build_minimal_pdf(content_stream: str, width: int = 612, height: int = 792) -> bytes:
    """Build a valid single-page PDF 1.4 document from a raw content stream."""
    stream_bytes = content_stream.encode("latin-1")
    objects: list[bytes] = [
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
        b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n",
        (
            f"3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] "
            f"/Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>\nendobj\n"
        ).encode("latin-1"),
        b"4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n",
        (
            f"5 0 obj\n<< /Length {len(stream_bytes)} >>\nstream\n".encode("latin-1")
            + stream_bytes
            + b"\nendstream\nendobj\n"
        ),
    ]

    header = b"%PDF-1.4\n"
    body = bytearray(header)
    offsets = [0]
    for obj in objects:
        offsets.append(len(body))
        body.extend(obj)

    xref_offset = len(body)
    xref = [f"xref\n0 {len(offsets)}\n0000000000 65535 f \n".encode("latin-1")]
    for off in offsets[1:]:
        xref.append(f"{off:010d} 00000 n \n".encode("latin-1"))

    trailer = (
        f"trailer\n<< /Size {len(offsets)} /Root 1 0 R >>\n"
        f"startxref\n{xref_offset}\n%%EOF\n"
    ).encode("latin-1")

    return bytes(body + b"".join(xref) + trailer)


def normalize_tokens(text: str) -> list[str]:
    return re.findall(r"[A-Za-z0-9]+", text.lower())


def token_f1(pred: str, gold: str) -> float:
    pred_toks = normalize_tokens(pred)
    gold_toks = normalize_tokens(gold)
    if not pred_toks and not gold_toks:
        return 1.0
    if not pred_toks or not gold_toks:
        return 0.0
    common = sum((Counter(pred_toks) & Counter(gold_toks)).values())
    if common == 0:
        return 0.0
    precision = common / len(pred_toks)
    recall = common / len(gold_toks)
    return 2 * precision * recall / (precision + recall)


def normalized_levenshtein_similarity(pred: str, gold: str) -> float:
    a = " ".join(normalize_tokens(pred))
    b = " ".join(normalize_tokens(gold))
    if a == b:
        return 1.0
    la, lb = len(a), len(b)
    if la == 0 or lb == 0:
        return 0.0
    prev = list(range(lb + 1))
    for i, ca in enumerate(a, 1):
        curr = [i]
        for j, cb in enumerate(b, 1):
            cost = 0 if ca == cb else 1
            curr.append(min(prev[j] + 1, curr[j - 1] + 1, prev[j - 1] + cost))
        prev = curr
    dist = prev[-1]
    return 1.0 - dist / max(la, lb)


def is_valid_bbox(bbox: Any) -> bool:
    if isinstance(bbox, dict):
        w, h = bbox.get("w"), bbox.get("h")
        x, y = bbox.get("x"), bbox.get("y")
        return (
            all(isinstance(v, (int, float)) for v in (x, y, w, h))
            and x >= 0
            and y >= 0
            and w > 0
            and h > 0
        )
    if not isinstance(bbox, (list, tuple)) or len(bbox) != 4:
        return False
    if not all(isinstance(v, (int, float)) for v in bbox):
        return False
    x0, y0, x1, y1 = bbox
    return x0 >= 0 and y0 >= 0 and x0 < x1 and y0 < y1


def benchmark_reading_order(tmp_dir: Path) -> dict[str, Any]:
    lines = [
        ("BT /F1 18 Tf 72 740 Td (Multi Column Layout Benchmark) Tj ET", "Multi Column Layout Benchmark"),
        ("BT /F1 11 Tf 72 690 Td (Left column paragraph one alpha.) Tj ET", "Left column paragraph one alpha."),
        ("BT /F1 11 Tf 72 660 Td (Left column paragraph two beta.) Tj ET", "Left column paragraph two beta."),
        ("BT /F1 11 Tf 330 690 Td (Right column paragraph one gamma.) Tj ET", "Right column paragraph one gamma."),
        ("BT /F1 11 Tf 330 660 Td (Right column paragraph two delta.) Tj ET", "Right column paragraph two delta."),
    ]
    pdf_bytes = build_minimal_pdf("\n".join(op for op, _ in lines))
    pdf_path = tmp_dir / "multi_column_reading_order.pdf"
    pdf_path.write_bytes(pdf_bytes)

    md = paperpilot.to_markdown(pdf_bytes)
    gold = " ".join(txt for _, txt in lines)

    idx_left = md.lower().find("left column paragraph two beta")
    idx_right = md.lower().find("right column paragraph one gamma")
    column_order_preserved = idx_left != -1 and idx_right != -1 and idx_left < idx_right

    return {
        "token_f1": round(token_f1(md, gold), 4),
        "levenshtein_similarity": round(normalized_levenshtein_similarity(md, gold), 4),
        "column_order_preserved": column_order_preserved,
    }


def _collect_tree_nodes(node: Any, out: list[dict[str, Any]]) -> None:
    if isinstance(node, dict):
        out.append(node)
        for v in node.values():
            _collect_tree_nodes(v, out)
    elif isinstance(node, list):
        for item in node:
            _collect_tree_nodes(item, out)


def benchmark_heading_hierarchy(tmp_dir: Path) -> dict[str, Any]:
    headings = [
        ("1. Introduction Overview", 24, 730),
        ("1.1 Methods Section", 18, 660),
        ("1.1.1 Data Collection", 14, 600),
    ]
    ops = [f"BT /F1 {sz} Tf 72 {y} Td ({_pdf_escape(txt)}) Tj ET" for txt, sz, y in headings]
    ops.append("BT /F1 11 Tf 72 560 Td (Body text describing the experiment.) Tj ET")
    pdf_path = tmp_dir / "heading_hierarchy_bbox.pdf"
    pdf_path.write_bytes(build_minimal_pdf("\n".join(ops)))

    tree_raw = paperpilot.to_tree(str(pdf_path), include_bbox=True)
    if isinstance(tree_raw, bytes):
        tree_raw = tree_raw.decode("utf-8")
    tree = json.loads(tree_raw) if isinstance(tree_raw, str) else tree_raw

    nodes: list[dict[str, Any]] = []
    _collect_tree_nodes(tree, nodes)

    matched = 0
    for txt, _, _ in headings:
        expected_min_level = (
            3 if txt.startswith("1.1.1") else (2 if txt.startswith("1.1") else 1)
        )
        if any(
            txt.lower() in str(n.get("title", "")).lower()
            and int(n.get("level", 1)) >= expected_min_level
            for n in nodes
        ):
            matched += 1
    heading_recall = matched / len(headings)

    bboxes = [n["bbox"] for n in nodes if "bbox" in n and n["bbox"] is not None]
    valid_bboxes = sum(1 for b in bboxes if is_valid_bbox(b))
    bbox_validity = (valid_bboxes / len(bboxes)) if bboxes else 0.0

    return {
        "heading_recall": round(heading_recall, 4),
        "bbox_validity": round(bbox_validity, 4),
        "bbox_count": len(bboxes),
    }


def benchmark_table_extraction(tmp_dir: Path) -> dict[str, Any]:
    rows = [
        ["Metric", "Baseline", "PaperPilot"],
        ["Latency", "12.4ms", "3.2ms"],
        ["Accuracy", "0.88", "0.96"],
    ]
    x_cols = [72, 212, 352, 492]
    y_rows = [700, 670, 640, 610]

    ops: list[str] = ["0.5 w"]
    for y in y_rows:
        ops.append(f"{x_cols[0]} {y} m {x_cols[-1]} {y} l S")
    for x in x_cols:
        ops.append(f"{x} {y_rows[-1]} m {x} {y_rows[0]} l S")

    for r_idx, row in enumerate(rows):
        y_text = y_rows[r_idx] - 20
        for c_idx, cell in enumerate(row):
            x_text = x_cols[c_idx] + 8
            ops.append(f"BT /F1 11 Tf {x_text} {y_text} Td ({_pdf_escape(cell)}) Tj ET")

    pdf_path = tmp_dir / "complex_table_grid.pdf"
    pdf_path.write_bytes(build_minimal_pdf("\n".join(ops)))

    tables_raw = paperpilot.extract_tables(pdf_path.read_bytes())
    tables = json.loads(tables_raw) if isinstance(tables_raw, str) else tables_raw
    if isinstance(tables, dict) and "tables" in tables:
        tables = tables["tables"]

    gold_cells = [c for row in rows for c in row]
    pred_cells: list[str] = []
    bboxes: list[Any] = []

    if isinstance(tables, list):
        for tbl in tables:
            if isinstance(tbl, dict):
                if "bbox" in tbl and tbl["bbox"] is not None:
                    bboxes.append(tbl["bbox"])
                headers = tbl.get("headers")
                body_rows = tbl.get("data") or tbl.get("cells") or (
                    tbl.get("rows") if isinstance(tbl.get("rows"), list) else []
                )
                raw_rows = ([headers] if isinstance(headers, list) and headers else []) + list(body_rows)
                pred_rows: list[list[str]] = []
                for row in raw_rows:
                    if isinstance(row, list):
                        row_cells = []
                        for cell in row:
                            if isinstance(cell, dict):
                                row_cells.append(str(cell.get("text", "")).strip())
                            else:
                                row_cells.append(str(cell).strip())
                        pred_rows.append(row_cells)
                        pred_cells.extend(row_cells)
                    elif isinstance(row, dict):
                        val = str(row.get("text", "")).strip()
                        pred_rows.append([val])
                        pred_cells.append(val)

    structure_valid = bool(tables) and len(pred_rows) == 3 and all(len(r) == 3 for r in pred_rows)
    exact_matches = (
        sum(
            1
            for r_idx in range(3)
            for c_idx in range(3)
            if pred_rows[r_idx][c_idx] == gold_cells[r_idx * 3 + c_idx]
        )
        if structure_valid
        else 0
    )
    cell_exact_match = exact_matches / len(gold_cells)
    cell_f1_score = token_f1(" ".join(pred_cells), " ".join(gold_cells))
    bbox_validity = (sum(1 for b in bboxes if is_valid_bbox(b)) / len(bboxes)) if bboxes else 0.0

    return {
        "cell_exact_match": round(cell_exact_match, 4),
        "cell_f1": round(cell_f1_score, 4),
        "bbox_validity": round(bbox_validity, 4),
        "tables_detected": len(tables) if isinstance(tables, list) else 0,
    }


def benchmark_real_fixture_sample() -> dict[str, Any]:
    repo_root = Path(__file__).resolve().parent.parent.parent
    sample_path = repo_root / "paperpilot-pdf" / "tests" / "fixtures" / "sample.pdf"
    md = paperpilot.to_markdown(sample_path.read_bytes())
    tree_raw = paperpilot.to_tree(str(sample_path), include_bbox=True)
    if isinstance(tree_raw, bytes):
        tree_raw = tree_raw.decode("utf-8")
    tree = json.loads(tree_raw) if isinstance(tree_raw, str) else tree_raw
    return {
        "markdown_non_empty": bool(md and md.strip()),
        "tree_valid": isinstance(tree, (dict, list)) and len(tree) > 0,
    }


def run_all_benchmarks() -> dict[str, Any]:
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        return {
            "reading_order": benchmark_reading_order(tmp_dir),
            "heading_hierarchy": benchmark_heading_hierarchy(tmp_dir),
            "table_extraction": benchmark_table_extraction(tmp_dir),
            "real_fixture_sample": benchmark_real_fixture_sample(),
        }


if __name__ == "__main__":
    print(json.dumps(run_all_benchmarks(), indent=2))
