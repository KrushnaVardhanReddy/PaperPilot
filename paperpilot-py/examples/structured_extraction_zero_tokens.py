"""Deterministic structured extraction at zero LLM token cost.

Demonstrates ``extract_tables``, ``extract_patterns``, and ``to_json``
on a PDF locally in Rust without calling any LLM.

Usage:
    python3 paperpilot-py/examples/structured_extraction_zero_tokens.py [path/to/file.pdf]
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import paperpilot


def _build_sample_pdf() -> bytes:
    """Create a minimal in-memory PDF with invoices, amounts, and IDs."""
    lines = [
        "Invoice Summary - INV-2026-001",
        "Date: 2026-04-15",
        "Item        Qty    Amount",
        "API Pro      2     $199.00",
        "Support      1     $49.00",
        "Total Due: $248.00",
    ]
    ops = " ".join(f"({line}) Tj T*" for line in lines)
    content = f"BT /F1 12 Tf 50 750 Td 18 TL {ops} ET"
    objects = [
        "1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj",
        "2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj",
        (
            "3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] "
            "/Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >> endobj"
        ),
        f"4 0 obj << /Length {len(content)} >> stream\n{content}\nendstream endobj",
        "5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj",
    ]
    pdf = "%PDF-1.4\n"
    offsets: list[int] = []
    for obj in objects:
        offsets.append(len(pdf))
        pdf += obj + "\n"
    xref_pos = len(pdf)
    pdf += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n"
    for offset in offsets:
        pdf += f"{offset:010d} 00000 n \n"
    pdf += f"trailer << /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n"
    return pdf.encode("latin1")


def load_pdf_bytes(argv: list[str]) -> bytes:
    if len(argv) > 1:
        return Path(argv[1]).read_bytes()
    return _build_sample_pdf()


def main() -> None:
    pdf_bytes = load_pdf_bytes(sys.argv)

    # 1. Extract tables
    tables = json.loads(paperpilot.extract_tables(pdf_bytes))
    print("=== 1. extract_tables ===")
    print(f"Total tables: {tables.get('total_tables', 0)}")

    # 2. Extract regex patterns (e.g. dollar amounts)
    amounts = json.loads(paperpilot.extract_patterns(pdf_bytes, pattern=r"\$\d+\.\d{2}"))
    print("\n=== 2. extract_patterns ===")
    print(json.dumps(amounts, indent=2))

    # 3. Export full structured JSON representation
    doc_json = json.loads(paperpilot.to_json(pdf_bytes))
    print("\n=== 3. to_json ===")
    print(f"Top-level keys: {list(doc_json.keys())}")


if __name__ == "__main__":
    main()
