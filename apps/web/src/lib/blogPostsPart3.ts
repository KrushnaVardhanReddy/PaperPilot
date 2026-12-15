import type { BlogPost } from './blogPosts';

export const BLOG_POSTS_PART_3: BlogPost[] = [
  {
    slug: 'extract-tables-from-pdfs-zero-tokens',
    title: 'Extract Tables & Structured Data from PDFs at Zero Token Cost',
    description:
      'Extract multi-column tables and structured rows from PDFs into JSON or CSV locally—without spending a single LLM token—via Python, CLI, REST API, MCP, or Browser WASM.',
    date: '2026-12-12',
    readTime: '4 min read',
    tags: ['Table Extraction', 'Zero Tokens', 'Structured Data'],
    realInput: {
      filename: 'q4_invoice_ledger.pdf',
      summary:
        '1-page financial ledger containing a 4-column line-item table (SKU, Description, Qty, Total) and invoice subtotal.',
      preview: `ACME CORP — Q4 INVOICE LEDGER
SKU       Description              Qty   Total
PP-101    Enterprise License        12   $4,800.00
PP-204    On-Premises Runner         2   $1,500.00
PP-309    Compliance Audit Pack      1     $950.00
Subtotal: $7,250.00`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import json
import paperpilot

with open("q4_invoice_ledger.pdf", "rb") as f:
    pdf_bytes = f.read()

# Extract all tables locally using deterministic layout geometry
tables = json.loads(paperpilot.extract_tables(pdf_bytes, pages=[1]))

for row in tables[0]["rows"]:
    print(row)`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `# Extract tables to structured JSON locally
paperpilot-cli extract-tables --input q4_invoice_ledger.pdf \\
  --pages 1 \\
  --format json \\
  --output ledger.json

# Or export directly to CSV
paperpilot-cli extract-tables --input q4_invoice_ledger.pdf --format csv --output ledger.csv`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/pdf/extract-tables \\
  -F "file=@q4_invoice_ledger.pdf" \\
  -F "pages=1" \\
  -F "format=json"`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "pdf_extract_tables",
  "arguments": {
    "input_path": "q4_invoice_ledger.pdf",
    "pages": [1],
    "format": "json"
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Drop any financial PDF into the browser to extract clean CSV/JSON tables
100% locally in WebAssembly—zero cloud uploads and zero token spend.`,
        note: 'Deterministic bounding-box parser runs in-browser.',
        ctaLabel: 'Open Extract Tables Tool',
        ctaHref: '/tools/extract-tables'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "q4_invoice_ledger.pdf",
  "pages": 1,
  "detected_tables": 1,
  "llm_tokens_used": 0
}`,
      afterScan: `{
  "file": "q4_invoice_ledger.pdf",
  "tables": [
    {
      "page": 1,
      "headers": ["SKU", "Description", "Qty", "Total"],
      "row_count": 3
    }
  ],
  "llm_tokens_used": 0
}`,
      redactedMarkdown: `| SKU | Description | Qty | Total |
| --- | --- | --- | --- |
| PP-101 | Enterprise License | 12 | $4,800.00 |
| PP-204 | On-Premises Runner | 2 | $1,500.00 |
| PP-309 | Compliance Audit Pack | 1 | $950.00 |`
    }
  },
  {
    slug: 'repair-corrupted-pdfs-locally',
    title: 'Auto-Repair Corrupted PDFs & Broken XREF Streams',
    description:
      'Recover unreadable PDFs with broken XREF tables, truncated trailers, or malformed object streams locally using Python, CLI, REST API, MCP, or Browser WASM.',
    date: '2026-12-12',
    readTime: '4 min read',
    tags: ['PDF Repair', 'XREF Recovery', 'Local-First'],
    realInput: {
      filename: 'damaged_contract.pdf',
      summary:
        '4-page scanned contract with a truncated %%EOF trailer and corrupted cross-reference (XREF) byte offsets.',
      preview: `%PDF-1.7
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj
... [truncated XREF stream at offset 48120] ...
Error: Invalid XREF table; missing %%EOF marker.`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

# Diagnose structural PDF errors before repairing
report = paperpilot.inspect_pdf("damaged_contract.pdf")
print("Issues:", report["errors"])

# Rebuild XREF table and trailer locally
paperpilot.repair(
    "damaged_contract.pdf",
    output="damaged_contract.repaired.pdf",
    rebuild_xref=True,
)`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `# Auto-repair broken XREF streams and missing trailers
paperpilot-cli repair damaged_contract.pdf \\
  --rebuild-xref \\
  --output damaged_contract.repaired.pdf`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/repair \\
  -F "file=@damaged_contract.pdf" \\
  -F "rebuild_xref=true" \\
  --output damaged_contract.repaired.pdf`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "repair_pdf",
  "arguments": {
    "input_path": "damaged_contract.pdf",
    "output_path": "damaged_contract.repaired.pdf",
    "rebuild_xref": true
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Upload a broken PDF to rebuild its XREF table and object streams
directly in browser memory—no server upload required.`,
        note: 'Recovers truncated downloads and malformed scanner exports.',
        ctaLabel: 'Open Repair PDF Tool',
        ctaHref: '/tools/repair-pdf'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "damaged_contract.pdf",
  "valid": false,
  "errors": ["corrupt_xref_table", "missing_eof_marker"]
}`,
      afterScan: `{
  "file": "damaged_contract.repaired.pdf",
  "valid": true,
  "pages_recovered": 4,
  "errors": []
}`,
      redactedMarkdown: `Repair Summary:
- Rebuilt XREF table (42 objects indexed)
- Restored %%EOF trailer
- Recovered 4/4 pages cleanly`
    }
  },
  {
    slug: 'encrypt-and-decrypt-pdfs-locally',
    title: 'Encrypt, Decrypt & Password-Protect PDFs Locally',
    description:
      'Apply password encryption, set owner/user permissions, or unlock password-protected PDFs locally—using Python, CLI, REST API, MCP, or Browser WASM.',
    date: '2026-12-12',
    readTime: '3 min read',
    tags: ['PDF Encryption', 'Password Protection', 'Security'],
    realInput: {
      filename: 'board_minutes_q4.pdf',
      summary:
        '6-page confidential board packet requiring password protection and print/copy restrictions.',
      preview: `CONFIDENTIAL — Q4 BOARD MINUTES
Date: December 12, 2026
Distribution: Executive Committee Only
Status: Unencrypted`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

# Encrypt with password protection and restrict printing/copying
paperpilot.encrypt(
    "board_minutes_q4.pdf",
    output="board_minutes_q4.locked.pdf",
    user_password="review-2026",
    owner_password="admin-vault-key",
    permissions={"print": False, "copy": False},
)

# Decrypt locally when authorized
paperpilot.decrypt(
    "board_minutes_q4.locked.pdf",
    output="board_minutes_q4.unlocked.pdf",
    password="review-2026",
)`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `# Encrypt PDF with password protection
paperpilot-cli encrypt board_minutes_q4.pdf \\
  --user-password "review-2026" \\
  --owner-password "admin-vault-key" \\
  --no-print --no-copy \\
  --output board_minutes_q4.locked.pdf`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/encrypt \\
  -F "file=@board_minutes_q4.pdf" \\
  -F "user_password=review-2026" \\
  -F "owner_password=admin-vault-key" \\
  --output board_minutes_q4.locked.pdf`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "encrypt_pdf",
  "arguments": {
    "input_path": "board_minutes_q4.pdf",
    "output_path": "board_minutes_q4.locked.pdf",
    "user_password": "review-2026",
    "owner_password": "admin-vault-key"
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Lock or unlock PDFs with password encryption 100% client-side.
Your passwords and document bytes never leave your device.`,
        note: 'Supports both user and owner permission flags.',
        ctaLabel: 'Open Encrypt PDF Tool',
        ctaHref: '/tools/encrypt-pdf'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "board_minutes_q4.pdf",
  "encrypted": false,
  "algorithm": null
}`,
      afterScan: `{
  "file": "board_minutes_q4.locked.pdf",
  "encrypted": true,
  "encrypted": true,
  "permissions": { "print": false, "copy": false }
}`,
      redactedMarkdown: `Encryption Applied:
- Encryption: enabled
- User Password: Required to open
- Permissions: Printing disabled, Copying disabled`
    }
  },
  {
    slug: 'watermark-and-bates-stamp-pdfs',
    title: 'Add Watermarks, Page Numbers & Bates Stamping to PDFs',
    description:
      'Apply diagonal text watermarks, page numbers, and sequential Bates stamps (e.g., ACME-0001) to legal or enterprise PDFs locally via Python, CLI, REST API, MCP, or Browser WASM.',
    date: '2026-12-12',
    readTime: '4 min read',
    tags: ['Bates Stamping', 'Watermarking', 'Legal Tech'],
    realInput: {
      filename: 'discovery_bundle.pdf',
      summary:
        '10-page legal discovery exhibit requiring a "CONFIDENTIAL" watermark and sequential Bates numbers starting at ACME-0001.',
      preview: `EXHIBIT A — VENDOR AGREEMENT
Section 1. Definitions
...
[No watermark or Bates stamp applied]`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

# Add diagonal watermark + sequential Bates stamps in one pass
paperpilot.stamp(
    "discovery_bundle.pdf",
    output="discovery_bundle.stamped.pdf",
    watermark="CONFIDENTIAL",
    bates_prefix="ACME-",
    bates_start=1,
    bates_digits=4,
)`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `# Apply watermark and Bates stamping locally
paperpilot-cli stamp discovery_bundle.pdf \\
  --watermark "CONFIDENTIAL" \\
  --bates-prefix "ACME-" \\
  --bates-start 1 \\
  --output discovery_bundle.stamped.pdf`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/stamp \\
  -F "file=@discovery_bundle.pdf" \\
  -F "watermark=CONFIDENTIAL" \\
  -F "bates_prefix=ACME-" \\
  -F "bates_start=1" \\
  --output discovery_bundle.stamped.pdf`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "stamp_pdf",
  "arguments": {
    "input_path": "discovery_bundle.pdf",
    "output_path": "discovery_bundle.stamped.pdf",
    "watermark": "CONFIDENTIAL",
    "bates_prefix": "ACME-",
    "bates_start": 1
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Stamp legal exhibits with custom watermarks, page numbers, or
Bates numbering directly in your browser—zero file uploads.`,
        note: 'Vector-crisp text overlays across all pages.',
        ctaLabel: 'Open Watermark & Bates Tool',
        ctaHref: '/tools/watermark-pdf'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "discovery_bundle.pdf",
  "pages": 10,
  "watermark": null,
  "bates_range": null
}`,
      afterScan: `{
  "file": "discovery_bundle.stamped.pdf",
  "pages": 10,
  "watermark": "CONFIDENTIAL",
  "bates_range": "ACME-0001 .. ACME-0010"
}`,
      redactedMarkdown: `Stamping Complete:
- Watermark: "CONFIDENTIAL" (diagonal, 25% opacity)
- Bates Range: ACME-0001 through ACME-0010 (bottom-right)`
    }
  },
  {
    slug: 'rotate-crop-scale-pdf-pages',
    title: 'Rotate, Crop & Scale PDF Pages Programmatically',
    description:
      'Fix sideways scans, trim printer margins, or standardize page dimensions to A4/Letter locally using Python, CLI, REST API, MCP, or Browser WASM.',
    date: '2026-12-12',
    readTime: '3 min read',
    tags: ['Page Geometry', 'Rotate & Crop', 'PDF Normalization'],
    realInput: {
      filename: 'scanned_blueprint.pdf',
      summary:
        '3-page architectural scan with page 2 rotated 90 degrees and oversized 1-inch scanner margins.',
      preview: `Page 1: 612x792 pt (0 deg)
Page 2: 792x612 pt (90 deg sideways)
Page 3: 612x792 pt (0 deg)`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

# Rotate page 2 by 270 deg, crop 36pt margins, and normalize to Letter
paperpilot.transform_pages(
    "scanned_blueprint.pdf",
    output="scanned_blueprint.clean.pdf",
    rotate={2: 270},
    crop_margins=36,
    scale_to="letter",
)`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `# Rotate page 2, trim 36pt margins, and scale to Letter
paperpilot-cli transform-pages scanned_blueprint.pdf \\
  --rotate "2:270" \\
  --crop-margins 36 \\
  --scale-to letter \\
  --output scanned_blueprint.clean.pdf`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/transform-pages \\
  -F "file=@scanned_blueprint.pdf" \\
  -F "rotate=2:270" \\
  -F "crop_margins=36" \\
  -F "scale_to=letter" \\
  --output scanned_blueprint.clean.pdf`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "transform_pages",
  "arguments": {
    "input_path": "scanned_blueprint.pdf",
    "output_path": "scanned_blueprint.clean.pdf",
    "rotate": { "2": 270 },
    "crop_margins": 36,
    "scale_to": "letter"
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Rotate sideways pages, crop scanner borders, and resize to A4 or Letter
100% locally in your browser.`,
        note: 'Preserves vector crispness and embedded fonts.',
        ctaLabel: 'Open Rotate & Crop Tool',
        ctaHref: '/tools/rotate-crop-pdf'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "scanned_blueprint.pdf",
  "pages": [
    { "page": 1, "rotation": 0, "size": "612x792" },
    { "page": 2, "rotation": 90, "size": "792x612" },
    { "page": 3, "rotation": 0, "size": "612x792" }
  ]
}`,
      afterScan: `{
  "file": "scanned_blueprint.clean.pdf",
  "pages": [
    { "page": 1, "rotation": 0, "size": "612x792" },
    { "page": 2, "rotation": 0, "size": "612x792" },
    { "page": 3, "rotation": 0, "size": "612x792" }
  ]
}`,
      redactedMarkdown: `Geometry Normalized:
- Page 2 rotated 270 deg (now upright)
- Trimmed 36pt margins on all 3 pages
- Standardized to US Letter (612x792 pt)`
    }
  },
  {
    slug: 'validate-and-convert-to-pdfa',
    title: 'Validate PDFs & Convert to PDF/A for Long-Term Archival',
    description:
      'Check ISO 19005 PDF/A compliance and convert standard PDFs into self-contained PDF/A-2b archives locally via Python, CLI, REST API, MCP, or Browser WASM.',
    date: '2026-12-12',
    readTime: '4 min read',
    tags: ['PDF/A', 'Archival Compliance', 'ISO 19005'],
    realInput: {
      filename: 'tax_filing_2026.pdf',
      summary:
        '8-page tax filing with unembedded Helvetica fonts and missing XMP archival metadata.',
      preview: `2026 CORPORATE TAX FILING
PDF Version: 1.5
Embedded Fonts: Partial (Helvetica missing)
PDF/A Conformance: None`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import paperpilot

# 1. Validate PDF/A-2b compliance
check = paperpilot.validate_pdfa("tax_filing_2026.pdf", level="2b")
print("Compliant:", check["compliant"], "Issues:", check["issues"])

# 2. Convert to self-contained PDF/A-2b locally
paperpilot.to_pdfa(
    "tax_filing_2026.pdf",
    output="tax_filing_2026.pdfa.pdf",
    level="2b",
)`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `# Validate and convert to PDF/A-2b for long-term archival
paperpilot-cli to-pdfa tax_filing_2026.pdf \\
  --level 2b \\
  --output tax_filing_2026.pdfa.pdf`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/to-pdfa \\
  -F "file=@tax_filing_2026.pdf" \\
  -F "level=2b" \\
  --output tax_filing_2026.pdfa.pdf`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "convert_to_pdfa",
  "arguments": {
    "input_path": "tax_filing_2026.pdf",
    "output_path": "tax_filing_2026.pdfa.pdf",
    "level": "2b"
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Validate ISO 19005 compliance and embed all fonts and color profiles
into a self-contained PDF/A-2b archive directly in your browser.`,
        note: 'Zero external dependencies; ideal for compliance workflows.',
        ctaLabel: 'Open PDF/A Converter',
        ctaHref: '/tools/pdfa-converter'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "tax_filing_2026.pdf",
  "pdfa_compliant": false,
  "issues": ["unembedded_font:Helvetica", "missing_xmp_metadata"]
}`,
      afterScan: `{
  "file": "tax_filing_2026.pdfa.pdf",
  "pdfa_compliant": true,
  "level": "PDF/A-2b",
  "issues": []
}`,
      redactedMarkdown: `PDF/A-2b Conversion Complete:
- Embedded all font subsets
- Added ISO 19005-2 XMP metadata & sRGB output intent
- Validation: PASS (0 errors)`
    }
  }
];
