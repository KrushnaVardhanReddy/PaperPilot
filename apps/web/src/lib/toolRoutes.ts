export interface ToolRoute {
  slug: string;
  toolId: string;
  title: string;
  description: string;
}

export const TOOL_ROUTES: ToolRoute[] = [
  {
    slug: 'merge-pdf',
    toolId: 'merge',
    title: 'Merge PDFs Online Free (100% Private, No Upload) — PaperPilot',
    description:
      'Combine multiple PDF files in your browser using WebAssembly. Zero file uploads, instant local processing.',
  },
  {
    slug: 'split-pdf',
    toolId: 'split',
    title: 'Split PDF Pages Online Free (100% Private, No Upload) — PaperPilot',
    description:
      'Extract or split PDF pages into separate documents locally in your browser with WebAssembly. No server uploads.',
  },
  {
    slug: 'compress-pdf',
    toolId: 'compress',
    title: 'Compress PDF Online Free (100% Private, No Upload) — PaperPilot',
    description:
      'Reduce PDF file size directly in your browser using client-side WebAssembly. Fast, private, zero uploads.',
  },
  {
    slug: 'sanitize-pdf',
    toolId: 'sanitize',
    title: 'Sanitize PDF & Remove Metadata (100% Private, No Upload) — PaperPilot',
    description:
      'Strip hidden metadata and scripts from PDF files locally in your browser with WebAssembly.',
  },
  {
    slug: 'pdf-to-markdown',
    toolId: 'pdf_to_markdown',
    title: 'Convert PDF to Markdown Online Free (100% Private) — PaperPilot',
    description:
      'Extract clean Markdown from PDFs in your browser using WebAssembly. No uploads, 100% client-side.',
  },
  {
    slug: 'document-to-tree',
    toolId: 'to_tree',
    title: 'Document to Tree Index Online Free (100% Private) — PaperPilot',
    description:
      'Build a deterministic hierarchical bookmark and heading tree index with page ranges and token estimates in your browser.',
  },
];

const ROUTE_BY_SLUG = new Map<string, ToolRoute>(
  TOOL_ROUTES.map((route) => [route.slug, route]),
);

const ROUTE_BY_TOOL_ID = new Map<string, ToolRoute>(
  TOOL_ROUTES.map((route) => [route.toolId, route]),
);

/**
 * Resolves a `/tools/<slug>` pathname to its WASM tool ID and SEO metadata.
 * Returns `null` if the pathname does not match a known tool route.
 */
export function resolveToolRoute(pathname: string): ToolRoute | null {
  const normalized = pathname.replace(/\/+$/, '');
  const prefix = '/tools/';
  if (!normalized.startsWith(prefix)) {
    return null;
  }
  const slug = normalized.slice(prefix.length);
  if (!slug || slug.includes('/')) {
    return null;
  }
  return ROUTE_BY_SLUG.get(slug) ?? null;
}

/**
 * Looks up the SEO route metadata for a given WASM tool ID.
 */
export function getToolRouteById(toolId: string): ToolRoute | null {
  return ROUTE_BY_TOOL_ID.get(toolId) ?? null;
}
