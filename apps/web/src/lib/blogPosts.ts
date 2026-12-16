export type SurfaceId = 'python' | 'cli' | 'rest' | 'mcp' | 'wasm';

import { BLOG_POSTS_PART_2 } from './blogPostsPart2';
import { BLOG_POSTS_PART_3 } from './blogPostsPart3';
import { BLOG_POSTS_ADVANCED } from './blogPostsAdvanced';

export interface BlogSurfaceExample {
  id: SurfaceId;
  label: string;
  language: string;
  code: string;
  note?: string;
  ctaLabel?: string;
  ctaHref?: string;
}

export interface BlogPost {
  slug: string;
  title: string;
  description: string;
  date: string;
  readTime: string;
  tags: string[];
  realInput: {
    filename: string;
    summary: string;
    preview: string;
  };
  surfaces: BlogSurfaceExample[];
  postRunOutput: {
    beforeScan: string;
    afterScan: string;
    redactedMarkdown: string;
  };
}

export const BLOG_POSTS: BlogPost[] = [
  {
    slug: 'zero-leak-pii-redaction-before-llm',
    title: 'Zero-Leak PII Redaction Before Sending PDFs to an LLM',
    description:
      'Scan and redact SSNs, emails, and sensitive PII from PDFs locally before sending context to an LLM—using Python, CLI, REST API, MCP, or Browser WASM.',
    date: '2026-12-12',
    readTime: '4 min read',
    tags: ['PII Redaction', 'LLM Security', 'Local-First'],
    realInput: {
      filename: 'client_intake.pdf',
      summary:
        '1-page intake form containing a sample SSN (123-45-6789), email (alice@acme.com), and custom account ID (ACCT-9942).',
      preview: `CLIENT INTAKE FORM
Name: Alice Johnson
SSN: 123-45-6789
Email: alice@acme.com
Account ID: ACCT-9942
Notes: Requesting Q4 portfolio review.`
    },
    surfaces: [
      {
        id: 'python',
        label: 'Python',
        language: 'python',
        code: `import json
import paperpilot

with open("client_intake.pdf", "rb") as f:
    pdf_bytes = f.read()

# 1. Scan for built-in PII before touching any external LLM
scan = json.loads(paperpilot.scan_pii(pdf_bytes))
print("Detected:", scan["findings"])

# 2. Permanently redact built-in PII + custom terms locally
paperpilot.redact(
    "client_intake.pdf",
    output="client_intake.redacted.pdf",
    patterns=["ssn", "email"],
    terms=["ACCT-9942"],
)

# 3. Convert the clean PDF to LLM-ready Markdown
md = paperpilot.to_markdown("client_intake.redacted.pdf")
print(md)`
      },
      {
        id: 'cli',
        label: 'CLI',
        language: 'bash',
        code: `# Scan & redact SSNs, emails, and custom terms in one local pass
paperpilot-cli redact client_intake.pdf \\
  --patterns ssn,email \\
  --terms ACCT-9942 \\
  --output client_intake.redacted.pdf

# Export clean Markdown for your LLM prompt
paperpilot-cli to-markdown client_intake.redacted.pdf`
      },
      {
        id: 'rest',
        label: 'REST API',
        language: 'bash',
        code: `curl -X POST http://localhost:8787/api/v1/redact \\
  -F "file=@client_intake.pdf" \\
  -F "patterns=ssn,email" \\
  -F "terms=ACCT-9942" \\
  --output client_intake.redacted.pdf`
      },
      {
        id: 'mcp',
        label: 'MCP',
        language: 'json',
        code: `{
  "tool": "redact",
  "arguments": {
    "input_path": "client_intake.pdf",
    "output_path": "client_intake.redacted.pdf",
    "patterns": ["ssn", "email"],
    "terms": ["ACCT-9942"]
  }
}`
      },
      {
        id: 'wasm',
        label: 'Browser WASM / Desktop',
        language: 'text',
        code: `Run 100% client-side in your browser with zero file uploads—
redact built-in PII (ssn, email) plus custom terms like ACCT-9942,
or use the PaperPilot Desktop App for batch folder redaction.`,
        note: 'No server round-trip: PDF bytes stay in local memory.',
        ctaLabel: 'Open Sanitize PDF Tool',
        ctaHref: '/tools/sanitize-pdf'
      }
    ],
    postRunOutput: {
      beforeScan: `{
  "file": "client_intake.pdf",
  "pii_found": true,
  "findings": [
    { "type": "ssn", "value": "123-45-6789", "page": 1 },
    { "type": "email", "value": "alice@acme.com", "page": 1 }
  ]
}`,
      afterScan: `{
  "file": "client_intake.redacted.pdf",
  "pii_found": false,
  "findings": []
}`,
      redactedMarkdown: `CLIENT INTAKE FORM
Name: Alice Johnson
SSN: [REDACTED]
Email: [REDACTED]
Account ID: [REDACTED]
Notes: Requesting Q4 portfolio review.`
    }
  }
  ,
  ...BLOG_POSTS_PART_2,
  ...BLOG_POSTS_PART_3,
  ...BLOG_POSTS_ADVANCED
];

export function getBlogPostBySlug(slug: string): BlogPost | undefined {
  return BLOG_POSTS.find((post) => post.slug === slug);
}
