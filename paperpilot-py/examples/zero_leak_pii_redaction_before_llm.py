"""Zero-leak PII redaction before any LLM call using PaperPilot.

Demonstrates the local privacy pipeline:
    scan_pii -> permanent redact -> sanitize metadata -> to_markdown

Usage:
    python3 paperpilot-py/examples/zero_leak_pii_redaction_before_llm.py [path/to/file.pdf]
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import paperpilot


def _build_sample_pdf() -> bytes:
    """Create a minimal in-memory PDF containing sample PII."""
    lines = [
        "Customer Intake Form",
        "Applicant: Jane Doe",
        "Email: jane.doe@example.com",
        "Phone: 555-867-5309",
        "SSN: 123-45-6789",
        "Notes: Requesting account review for Q2.",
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

    # 1. Scan for PII locally
    pii_report = json.loads(paperpilot.scan_pii(pdf_bytes))
    print("=== 1. PII Scan ===")
    print(f"Total findings: {pii_report.get('total_findings', 0)}")
    print(f"By category: {pii_report.get('findings_by_category', {})}")

    # 2. Permanently redact sensitive terms
    redacted_pdf = paperpilot.redact(
        pdf_bytes,
        terms=["jane.doe@example.com", "555-867-5309", "123-45-6789"],
    )
    print(f"\n=== 2. Redact ===\nRedacted PDF size: {len(redacted_pdf)} bytes")

    # 3. Sanitize document metadata, scripts, and private data
    sanitized_pdf = paperpilot.sanitize(redacted_pdf)
    print(f"\n=== 3. Sanitize ===\nSanitized PDF size: {len(sanitized_pdf)} bytes")

    # 4. Convert safe PDF to Markdown before sending to an LLM
    safe_markdown = paperpilot.to_markdown(sanitized_pdf)
    print("\n=== 4. Safe Markdown for LLM ===")
    print(safe_markdown)


if __name__ == "__main__":
    main()
