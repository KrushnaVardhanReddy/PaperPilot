<script lang="ts">
  import { BLOG_POSTS, getBlogPostBySlug, type SurfaceId } from '../lib/blogPosts';
  import { DOWNLOAD_URL } from '../constants';
  import { wasmPdfClient } from '../lib/wasm';

  interface WasmToolConfig {
    supported: boolean;
    toolName?: string;
    label?: string;
    defaultOptions?: Record<string, unknown>;
    note?: string;
    nativeNote?: string;
  }

  const WASM_TOOL_CONFIGS: Record<string, WasmToolConfig> = {
    'zero-leak-pii-redaction-before-llm': {
      supported: true,
      toolName: 'pii_scan',
      label: 'Scan PII (WASM)',
      defaultOptions: {},
    },
    'pdf-to-markdown-and-rag-chunks': {
      supported: false,
      toolName: 'chunk_rag',
      label: 'RAG Chunking',
      nativeNote:
        'Full Markdown layout & token-budgeted RAG chunking (chunk_rag) runs in the PaperPilot Desktop App, CLI, and Python SDK, and is not bundled in the browser WASM build.',
    },
    'compress-pdfs-locally': {
      supported: true,
      toolName: 'compress',
      label: 'Compress PDF (WASM)',
      defaultOptions: {},
    },
    'merge-and-split-pdfs-locally': {
      supported: true,
      toolName: 'split',
      label: 'Split PDF (WASM)',
      defaultOptions: { ranges: '1-1' },
    },
    'scrub-metadata-and-sanitize-pdfs': {
      supported: true,
      toolName: 'sanitize',
      label: 'Sanitize PDF (WASM)',
      defaultOptions: { remove_metadata: true, remove_scripts: true, remove_attachments: true },
    },
    'local-ocr-dark-mode-screenshots-and-pdfs': {
      supported: false,
      toolName: 'ocr-image',
      label: 'Offline OCR',
      nativeNote:
        'Native OCR (ocr-image / Tesseract-backed PDF OCR) is available in the PaperPilot Desktop App, CLI, and Python SDK, and is not bundled in the browser WASM build.',
    },
    'extract-tables-from-pdfs-zero-tokens': {
      supported: false,
      toolName: 'extract_tables',
      label: 'Extract Tables',
      nativeNote:
        'Structured CSV/JSON table extraction (extract_tables) runs in the PaperPilot Desktop App, CLI, and Python SDK, and is not bundled in the browser WASM build.',
    },
    'repair-corrupted-pdfs-locally': {
      supported: false,
      toolName: 'repair_pdf',
      label: 'Repair PDF',
      nativeNote:
        'Corrupted PDF xref & stream repair (repair_pdf) runs in the PaperPilot Desktop App, CLI, and Python SDK, and is not bundled in the browser WASM build.',
    },
    'encrypt-and-decrypt-pdfs-locally': {
      supported: true,
      toolName: 'encrypt',
      label: 'Encrypt PDF (WASM)',
      defaultOptions: { password: 'paperpilot-demo-password' },
    },
    'watermark-and-bates-stamp-pdfs': {
      supported: true,
      toolName: 'watermark',
      label: 'Watermark PDF (WASM)',
      defaultOptions: { text: 'CONFIDENTIAL' },
    },
    'rotate-crop-scale-pdf-pages': {
      supported: true,
      toolName: 'rotate',
      label: 'Rotate PDF (WASM)',
      defaultOptions: { angle: 90, pages: 'all' },
    },
    'validate-and-convert-to-pdfa': {
      supported: false,
      toolName: 'pdfa_validate',
      label: 'PDF/A Validation & Conversion',
      nativeNote:
        'Full ISO 19005 PDF/A validation & conversion runs in the PaperPilot Desktop App, CLI, and Python SDK, and is not bundled in the browser WASM build.',
    },
    'advanced-multiformat-rag-langchain-langgraph': {
      supported: false,
      nativeNote:
        'Multi-format RAG pipelines with LangChain (PaperPilotPDFLoader) and LangGraph run natively in the PaperPilot Desktop App, Python SDK, and CLI, and are not bundled in the browser WASM build.',
    },
    'advanced-enterprise-compliance-pipeline': {
      supported: false,
      nativeNote:
        'The end-to-end compliance pipeline (scan_pii → redact → sanitize → sign_pdf → to_pdfa) runs natively in the PaperPilot Desktop App, Python SDK, and CLI, and is not bundled in the browser WASM build.',
    },
    'advanced-streaming-large-pdfs-iter-pages': {
      supported: false,
      nativeNote:
        'Constant-memory streaming with iter_pages(pdf) and page_chunks=True runs natively in the PaperPilot Desktop App, Python SDK, and CLI, and is not bundled in the browser WASM build.',
    },
    'advanced-scientific-latex-and-complex-tables': {
      supported: false,
      nativeNote:
        'LaTeX equation extraction and borderless/merged-cell table parsing run natively in the PaperPilot Desktop App, Python SDK, and CLI, and are not bundled in the browser WASM build.',
    },
  };

  interface Props {
    slug: string | null;
    onNavigate: (path: string) => void;
  }

  let { slug, onNavigate }: Props = $props();

  let activeSurface = $state<SurfaceId>('python');
  let copiedKey = $state<string | null>(null);

  const TOPIC_FILTERS = [
    'All',
    'Advanced',
    'AI & RAG',
    'Security & PII',
    'OCR',
    'Optimization',
    'Enterprise',
  ] as const;

  let selectedTopic = $state<string>('All');
  let searchQuery = $state<string>('');

  let filteredPosts = $derived.by(() => {
    const q = searchQuery.trim().toLowerCase();
    return BLOG_POSTS.filter((item) => {
      const matchesTopic =
        selectedTopic === 'All' ||
        item.tags.some((t) => t.trim().toLowerCase() === selectedTopic.trim().toLowerCase());
      if (!matchesTopic) return false;
      if (!q) return true;
      return (
        item.title.toLowerCase().includes(q) ||
        item.description.toLowerCase().includes(q) ||
        item.tags.some((t) => t.toLowerCase().includes(q))
      );
    });
  });

  let selectedFile = $state<File | null>(null);
  let optionsJson = $state<string>('{}');
  let isRunning = $state<boolean>(false);
  let runError = $state<string | null>(null);
  let inputBytes = $state<number | null>(null);
  let outputBytes = $state<number | null>(null);
  let outputText = $state<string | null>(null);
  let outputPdfBytes = $state<Uint8Array | null>(null);
  let outputFilename = $state<string>('output.pdf');
  let showInputPreview = $state<boolean>(false);
  let inputPreviewUrl = $state<string | null>(null);

  $effect(() => {
    if (!selectedFile) {
      inputPreviewUrl = null;
      showInputPreview = false;
      return;
    }
    const url = URL.createObjectURL(selectedFile);
    inputPreviewUrl = url;
    return () => {
      URL.revokeObjectURL(url);
    };
  });

  let post = $derived(slug ? getBlogPostBySlug(slug) : undefined);
  let wasmConfig = $derived(slug ? WASM_TOOL_CONFIGS[slug] : undefined);

  $effect(() => {
    const title = post
      ? `${post.title} — PaperPilot Blog`
      : 'Blog — PaperPilot';
    const description = post
      ? post.description
      : 'Practical local-first PDF workflows across Python, CLI, REST API, MCP, and Browser WASM.';

    document.title = title;
    let metaDesc = document.querySelector('meta[name="description"]');
    if (!metaDesc) {
      metaDesc = document.createElement('meta');
      metaDesc.setAttribute('name', 'description');
      document.head.appendChild(metaDesc);
    }
    metaDesc.setAttribute('content', description);
  });

  $effect(() => {
    if (post && post.surfaces.length > 0) {
      activeSurface = post.surfaces[0].id;
    }
    const cfg = post ? WASM_TOOL_CONFIGS[post.slug] : undefined;
    optionsJson = JSON.stringify(cfg?.defaultOptions ?? {}, null, 2);
    runError = null;
    inputBytes = null;
    outputBytes = null;
    outputText = null;
    outputPdfBytes = null;
  });

  async function loadSamplePdf() {
    const activeSlug = slug;
    runError = null;
    try {
      const res = await fetch('/samples/sample.pdf');
      if (slug !== activeSlug) return;
      if (!res.ok) {
        runError = 'Failed to load sample PDF.';
        return;
      }
      const blob = await res.blob();
      if (slug !== activeSlug) return;
      selectedFile = new File([blob], 'sample.pdf', { type: 'application/pdf' });
      outputText = null;
      outputPdfBytes = null;
      outputBytes = null;
      inputBytes = selectedFile.size;
    } catch (err) {
      runError = err instanceof Error ? err.message : 'Failed to load sample PDF.';
    }
  }

  function handleFileChange(e: Event) {
    const input = e.target as HTMLInputElement;
    selectedFile = input.files?.[0] ?? null;
    runError = null;
    outputText = null;
    outputPdfBytes = null;
    outputBytes = null;
    inputBytes = selectedFile ? selectedFile.size : null;
  }

  async function runWasmTool() {
    if (!selectedFile || !wasmConfig || !wasmConfig.supported) return;
    const activeSlug = slug;
    isRunning = true;
    runError = null;
    outputText = null;
    outputPdfBytes = null;
    outputBytes = null;

    try {
      const parsedOptions = optionsJson.trim() ? JSON.parse(optionsJson) : {};
      const buffer = await selectedFile.arrayBuffer();
      if (slug !== activeSlug) return;
      const fileBytes = new Uint8Array(buffer);
      inputBytes = fileBytes.byteLength;
      const baseName = selectedFile.name.replace(/\.pdf$/i, '') || 'document';

      switch (wasmConfig.toolName) {
        case 'pii_scan': {
          const res = await wasmPdfClient.pii_scan(fileBytes, parsedOptions);
          outputText = res;
          outputBytes = new TextEncoder().encode(res).byteLength;
          break;
        }
        case 'compress': {
          const res = await wasmPdfClient.compress(fileBytes);
          outputPdfBytes = res;
          outputBytes = res.byteLength;
          outputFilename = `${baseName}-compressed.pdf`;
          break;
        }
        case 'split': {
          const ranges = String(parsedOptions.ranges ?? '1-1');
          const parts = await wasmPdfClient.split(fileBytes, ranges);
          if (parts.length > 0) {
            outputPdfBytes = parts[0];
            outputBytes = parts[0].byteLength;
            outputFilename = `${baseName}-split-1.pdf`;
            outputText = `Split into ${parts.length} PDF part(s). Showing download for part 1.`;
          } else {
            outputText = 'No pages matched the specified range.';
          }
          break;
        }
        case 'sanitize': {
          const res = await wasmPdfClient.sanitize(fileBytes, parsedOptions);
          outputPdfBytes = res;
          outputBytes = res.byteLength;
          outputFilename = `${baseName}-sanitized.pdf`;
          break;
        }
        case 'extract_text': {
          const res = await wasmPdfClient.extract_text(fileBytes);
          outputText = res;
          outputBytes = new TextEncoder().encode(res).byteLength;
          break;
        }
        case 'pdf_info': {
          const res = await wasmPdfClient.pdf_info(fileBytes);
          outputText = res;
          outputBytes = new TextEncoder().encode(res).byteLength;
          break;
        }
        case 'encrypt': {
          const password = String(parsedOptions.password ?? 'paperpilot-demo-password');
          const res = await wasmPdfClient.encrypt(fileBytes, password);
          outputPdfBytes = res;
          outputBytes = res.byteLength;
          outputFilename = `${baseName}-encrypted.pdf`;
          break;
        }
        case 'watermark': {
          const text = String(parsedOptions.text ?? 'CONFIDENTIAL');
          const res = await wasmPdfClient.watermark(fileBytes, text);
          outputPdfBytes = res;
          outputBytes = res.byteLength;
          outputFilename = `${baseName}-watermarked.pdf`;
          break;
        }
        case 'rotate': {
          const angle = Number(parsedOptions.angle ?? 90);
          const pages = String(parsedOptions.pages ?? 'all');
          const res = await wasmPdfClient.rotate(fileBytes, angle, pages);
          outputPdfBytes = res;
          outputBytes = res.byteLength;
          outputFilename = `${baseName}-rotated.pdf`;
          break;
        }
        default:
          throw new Error(`Unsupported WASM tool: ${wasmConfig.toolName}`);
      }
    } catch (err) {
      runError = err instanceof Error ? err.message : String(err);
    } finally {
      isRunning = false;
    }
  }

  function downloadOutputPdf() {
    if (!outputPdfBytes) return;
    const copy = new Uint8Array(outputPdfBytes);
    const blob = new Blob([copy], { type: 'application/pdf' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = outputFilename;
    a.click();
    URL.revokeObjectURL(url);
  }

  function handleLinkClick(e: MouseEvent, path: string) {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey || e.button !== 0) {
      return;
    }
    e.preventDefault();
    onNavigate(path);
  }

  async function copyCode(key: string, text: string) {
    try {
      await navigator.clipboard.writeText(text);
      copiedKey = key;
      setTimeout(() => {
        if (copiedKey === key) copiedKey = null;
      }, 1500);
    } catch {
      // Clipboard unavailable
    }
  }
</script>

<div class="blog-shell">
  {#if !slug}
    <header class="blog-header">
      <p class="blog-eyebrow">PaperPilot Engineering Blog</p>
      <h1 class="blog-title">Local-First PDF Workflows</h1>
      <p class="blog-subtitle">
        Reproducible recipes across Python, CLI, REST API, MCP, and Browser WASM.
      </p>
    </header>

    <div class="blog-controls">
      <input
        type="search"
        class="blog-search-input"
        placeholder="Search workflows by title, summary, or tag..."
        aria-label="Search blog posts"
        bind:value={searchQuery}
      />
      <div class="blog-filter-pills" role="group" aria-label="Filter by topic">
        {#each TOPIC_FILTERS as topic}
          <button
            type="button"
            class="blog-filter-pill"
            class:active={selectedTopic === topic}
            onclick={() => (selectedTopic = topic)}
          >
            {topic}
          </button>
        {/each}
      </div>
    </div>

    <div class="blog-grid">
      {#each filteredPosts as item}
        <article class="blog-card">
          <div class="blog-card-meta">
            <span>{item.date}</span>
            <span aria-hidden="true">•</span>
            <span>{item.readTime}</span>
          </div>
          <h2 class="blog-card-title">
            <a href={`/blog/${item.slug}`} onclick={(e) => handleLinkClick(e, `/blog/${item.slug}`)}>
              {item.title}
            </a>
          </h2>
          <p class="blog-card-desc">{item.description}</p>
          <div class="blog-tags">
            {#each item.tags as tag}
              <span class="blog-tag">{tag}</span>
            {/each}
          </div>
          <a
            class="blog-read-more"
            href={`/blog/${item.slug}`}
            onclick={(e) => handleLinkClick(e, `/blog/${item.slug}`)}
          >
            Read workflow →
          </a>
        </article>
      {/each}
      {#if filteredPosts.length === 0}
        <p class="blog-empty">No workflows match your current filter or search.</p>
      {/if}
    </div>
  {:else if post}
    <article class="post-article">
      <nav class="post-breadcrumb" aria-label="Breadcrumb">
        <a href="/blog" onclick={(e) => handleLinkClick(e, '/blog')}>← All Blog Posts</a>
      </nav>

      <header class="post-header">
        <div class="blog-card-meta">
          <span>{post.date}</span>
          <span aria-hidden="true">•</span>
          <span>{post.readTime}</span>
        </div>
        <h1 class="post-title">{post.title}</h1>
        <p class="post-description">{post.description}</p>
        <div class="blog-tags">
          {#each post.tags as tag}
            <span class="blog-tag">{tag}</span>
          {/each}
        </div>
      </header>

      <section class="post-section">
        <h2>1. Real Input</h2>
        <p class="section-note">
          <strong>{post.realInput.filename}</strong> — {post.realInput.summary}
        </p>
        <pre class="code-block"><code>{post.realInput.preview}</code></pre>
      </section>

      <section class="post-section">
        <h2>2. Run Across All 5 Surfaces</h2>
        <div class="surface-tabs" role="tablist" aria-label="PaperPilot surfaces">
          {#each post.surfaces as surface}
            <button
              type="button"
              role="tab"
              aria-selected={activeSurface === surface.id}
              class="surface-tab"
              class:active={activeSurface === surface.id}
              onclick={() => (activeSurface = surface.id)}
            >
              {surface.label}
            </button>
          {/each}
        </div>

        {#each post.surfaces as surface}
          {#if activeSurface === surface.id}
            <div class="surface-panel" role="tabpanel">
              <div class="code-header">
                <span class="code-lang">{surface.language}</span>
                <button
                  type="button"
                  class="copy-btn"
                  onclick={() => copyCode(surface.id, surface.code)}
                >
                  {copiedKey === surface.id ? 'Copied' : 'Copy'}
                </button>
              </div>
              <pre class="code-block"><code>{surface.code}</code></pre>
              {#if surface.note}
                <p class="surface-note">{surface.note}</p>
              {/if}
              {#if surface.id === 'python'}
                <div class="surface-ctas">
                  <a
                    href="https://colab.research.google.com/github/KrushnaVardhanReddy/PaperPilot/blob/feature/v0.11.0/paperpilot-py/examples/paperpilot_quickstart.ipynb"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="cta-secondary"
                  >
                    Open in Google Colab ↗
                  </a>
                </div>
              {:else if surface.id === 'wasm'}
                <div class="surface-ctas">
                  {#if surface.ctaHref && surface.ctaLabel}
                    <a
                      href={surface.ctaHref}
                      class="cta-primary"
                      onclick={(e) => handleLinkClick(e, surface.ctaHref!)}
                    >
                      {surface.ctaLabel}
                    </a>
                  {/if}
                  <a
                    href={DOWNLOAD_URL}
                    target="_blank"
                    rel="noopener noreferrer"
                    class="cta-secondary"
                  >
                    Download Desktop App
                  </a>
                </div>
              {/if}
            </div>
          {/if}
        {/each}
      </section>

      <section class="post-section">
        <h2>3. Post-Run Output</h2>
        <div class="output-grid">
          <div>
            <h3>Before</h3>
            <pre class="code-block"><code>{post.postRunOutput.beforeScan}</code></pre>
          </div>
          <div>
            <h3>After</h3>
            <pre class="code-block"><code>{post.postRunOutput.afterScan}</code></pre>
          </div>
        </div>
        <h3>Output Preview</h3>
        <pre class="code-block"><code>{post.postRunOutput.redactedMarkdown}</code></pre>
      </section>

      {#if wasmConfig}
        <section class="post-section wasm-runner">
          <h2>4. Try It Live in Browser (WASM)</h2>
          {#if wasmConfig.supported}
            <p class="section-note">
              Run <code>{wasmConfig.toolName}</code> locally in your browser via <code>paperpilot-wasm</code> — your PDF never leaves your device.
            </p>
            {#if wasmConfig.note}
              <p class="surface-note">{wasmConfig.note}</p>
            {/if}
            <div class="wasm-controls">
              <div class="wasm-field">
                <span>Upload PDF</span>
                <div style="display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap;">
                  <input type="file" accept=".pdf,application/pdf" onchange={handleFileChange} />
                  <button type="button" class="surface-tab" onclick={loadSamplePdf}>
                    Use Sample PDF
                  </button>
                  {#if selectedFile}
                    <span style="font-size: 0.85rem; color: #34d399;">Loaded: {selectedFile.name}</span>
                    <button
                      type="button"
                      class="surface-tab"
                      onclick={() => (showInputPreview = !showInputPreview)}
                    >
                      {showInputPreview ? 'Hide Input PDF' : 'Preview Input PDF'}
                    </button>
                  {/if}
                </div>
                {#if showInputPreview && inputPreviewUrl}
                  <iframe
                    src={inputPreviewUrl}
                    title="Input PDF Preview"
                    style="width: 100%; height: 420px; border: 1px solid rgba(255, 255, 255, 0.12); border-radius: 0.5rem; margin-top: 0.5rem; background: #fff;"
                  ></iframe>
                {/if}
              </div>
              <label class="wasm-field">
                <span>Options (JSON)</span>
                <textarea
                  class="wasm-textarea"
                  rows="4"
                  bind:value={optionsJson}
                  spellcheck="false"
                ></textarea>
                <span style="font-size: 0.8rem; color: #94a3b8;">
                  {!wasmConfig.defaultOptions || Object.keys(wasmConfig.defaultOptions).length === 0
                    ? 'No options required for this tool.'
                    : `JSON options for ${wasmConfig.toolName}, e.g. ${JSON.stringify(wasmConfig.defaultOptions)}`}
                </span>
              </label>
              <div class="wasm-actions">
                <button
                  type="button"
                  class="wasm-run-btn"
                  disabled={!selectedFile || isRunning}
                  onclick={runWasmTool}
                >
                  {isRunning ? 'Running…' : 'Run in Browser ▶'}
                </button>
                {#if outputPdfBytes}
                  <button
                    type="button"
                    class="wasm-download-btn"
                    onclick={downloadOutputPdf}
                  >
                    Download Output PDF
                  </button>
                {/if}
              </div>
            </div>

            {#if runError}
              <p class="wasm-error" role="alert">{runError}</p>
            {/if}

            {#if inputBytes !== null || outputBytes !== null || outputText !== null}
              <div class="wasm-output">
                <div class="wasm-stats">
                  {#if inputBytes !== null}
                    <span>Input: <strong>{inputBytes.toLocaleString()}</strong> bytes</span>
                  {/if}
                  {#if outputBytes !== null}
                    <span>Output: <strong>{outputBytes.toLocaleString()}</strong> bytes</span>
                  {/if}
                </div>
                {#if outputText !== null}
                  <div style="display: flex; justify-content: flex-end; margin-bottom: 0.35rem;">
                    <button
                      type="button"
                      class="surface-tab"
                      onclick={() => outputText !== null && copyCode('wasm-output', outputText)}
                    >
                      {copiedKey === 'wasm-output' ? 'Copied!' : 'Copy Output'}
                    </button>
                  </div>
                  <pre class="code-block"><code>{outputText}</code></pre>
                {/if}
              </div>
            {/if}
          {:else}
            <div class="wasm-native-note">
              <p>
                <strong>Native-only tool (<code>{wasmConfig.toolName}</code>):</strong> {wasmConfig.nativeNote}
              </p>
              <a
                href={DOWNLOAD_URL}
                target="_blank"
                rel="noopener noreferrer"
                class="cta-secondary"
              >
                Download Desktop App
              </a>
            </div>
          {/if}
        </section>
      {/if}
    </article>
  {:else}
    <div class="post-not-found">
      <h1>Post not found</h1>
      <p>The requested blog post does not exist.</p>
      <a href="/blog" onclick={(e) => handleLinkClick(e, '/blog')}>← Back to Blog</a>
    </div>
  {/if}
</div>

<style>
  .blog-shell {
    max-width: 920px;
    margin: 0 auto;
    padding: 2.5rem 1.25rem 4rem;
    color: var(--text-primary);
  }

  .blog-header {
    margin-bottom: 2.25rem;
  }

  .blog-eyebrow {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--accent-primary);
    text-transform: uppercase;
    letter-spacing: 0.06em;
    margin: 0 0 0.5rem;
  }

  .blog-title,
  .post-title {
    font-size: clamp(1.75rem, 3.2vw, 2.35rem);
    line-height: 1.2;
    margin: 0 0 0.75rem;
  }

  .blog-subtitle,
  .post-description {
    color: var(--text-secondary);
    font-size: 1.05rem;
    line-height: 1.6;
    margin: 0;
  }

  .blog-grid {
    display: grid;
    gap: 1.25rem;
  }

  .blog-controls {
    display: flex;
    flex-direction: column;
    gap: 0.85rem;
    margin-bottom: 1.5rem;
  }

  .blog-search-input {
    width: 100%;
    padding: 0.65rem 0.9rem;
    border-radius: var(--border-radius-md, 8px);
    border: 1px solid var(--border-color);
    background: var(--surface-1);
    color: var(--text-primary);
    font-size: 0.95rem;
  }

  .blog-filter-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  .blog-filter-pill {
    padding: 0.35rem 0.8rem;
    border-radius: 999px;
    border: 1px solid var(--border-color);
    background: var(--surface-1);
    color: var(--text-secondary);
    font-size: 0.85rem;
    cursor: pointer;
    transition: all 0.15s ease;
  }

  .blog-filter-pill:hover {
    border-color: var(--accent-primary);
    color: var(--text-primary);
  }

  .blog-filter-pill.active {
    background: var(--accent-primary);
    border-color: var(--accent-primary);
    color: #fff;
  }

  .blog-empty {
    color: var(--text-muted);
    font-size: 0.95rem;
    padding: 1.5rem 0;
  }

  .blog-card {
    background: var(--surface-1);
    border: 1px solid var(--border-color);
    border-radius: var(--border-radius-lg);
    padding: 1.5rem;
  }

  .blog-card-meta {
    display: flex;
    gap: 0.5rem;
    font-size: 0.85rem;
    color: var(--text-muted);
    margin-bottom: 0.5rem;
  }

  .blog-card-title {
    margin: 0 0 0.5rem;
    font-size: 1.3rem;
  }

  .blog-card-title a {
    color: var(--text-primary);
    text-decoration: none;
  }

  .blog-card-title a:hover {
    color: var(--accent-primary);
  }

  .blog-card-desc {
    color: var(--text-secondary);
    line-height: 1.55;
    margin: 0 0 1rem;
  }

  .blog-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 0.45rem;
    margin-top: 0.75rem;
  }

  .blog-tag {
    font-size: 0.78rem;
    padding: 0.2rem 0.55rem;
    border-radius: var(--border-radius-sm);
    background: var(--surface-2);
    border: 1px solid var(--border-color);
    color: var(--text-secondary);
  }

  .blog-read-more {
    display: inline-block;
    margin-top: 1rem;
    color: var(--accent-primary);
    text-decoration: none;
    font-weight: 600;
    font-size: 0.92rem;
  }

  .post-breadcrumb {
    margin-bottom: 1.5rem;
  }

  .post-breadcrumb a,
  .post-not-found a {
    color: var(--accent-primary);
    text-decoration: none;
    font-weight: 500;
  }

  .wasm-runner {
    border: 1px solid var(--border-color);
    border-radius: 12px;
    padding: 1.25rem;
    background: var(--bg-secondary);
  }

  .wasm-controls {
    display: flex;
    flex-direction: column;
    gap: 0.9rem;
    margin-top: 0.75rem;
  }

  .wasm-field {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    font-size: 0.875rem;
    font-weight: 500;
    color: var(--text-primary);
  }

  .wasm-textarea {
    width: 100%;
    padding: 0.65rem 0.75rem;
    border-radius: 8px;
    border: 1px solid var(--border-color);
    background: var(--bg-primary);
    color: var(--text-primary);
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 0.85rem;
    resize: vertical;
  }

  .wasm-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    align-items: center;
  }

  .wasm-run-btn,
  .wasm-download-btn {
    padding: 0.55rem 1rem;
    border-radius: 8px;
    font-size: 0.875rem;
    font-weight: 600;
    cursor: pointer;
    border: 1px solid transparent;
  }

  .wasm-run-btn {
    background: var(--accent-primary);
    color: #fff;
  }

  .wasm-run-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .wasm-download-btn {
    background: var(--bg-primary);
    color: var(--text-primary);
    border-color: var(--border-color);
  }

  .wasm-output {
    margin-top: 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .wasm-stats {
    display: flex;
    flex-wrap: wrap;
    gap: 1rem;
    font-size: 0.85rem;
    color: var(--text-secondary);
  }

  .wasm-error {
    margin-top: 0.75rem;
    color: #ef4444;
    font-size: 0.875rem;
  }

  .wasm-native-note {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    align-items: flex-start;
    font-size: 0.925rem;
    color: var(--text-secondary);
  }

  .post-header {
    margin-bottom: 2rem;
    padding-bottom: 1.5rem;
    border-bottom: 1px solid var(--border-color);
  }

  .post-section {
    margin-bottom: 2.25rem;
  }

  .post-section h2 {
    font-size: 1.3rem;
    margin: 0 0 0.75rem;
  }

  .post-section h3 {
    font-size: 1rem;
    margin: 1rem 0 0.5rem;
    color: var(--text-secondary);
  }

  .section-note {
    color: var(--text-secondary);
    margin: 0 0 0.75rem;
  }

  .surface-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-bottom: 0.75rem;
  }

  .surface-tab {
    background: var(--surface-2);
    color: var(--text-secondary);
    border: 1px solid var(--border-color);
    border-radius: var(--border-radius-md);
    padding: 0.45rem 0.85rem;
    font-size: 0.88rem;
    font-weight: 500;
    cursor: pointer;
  }

  .surface-tab.active {
    background: var(--accent-primary);
    color: #ffffff;
    border-color: var(--accent-primary);
  }

  .surface-panel {
    border: 1px solid var(--border-color);
    border-radius: var(--border-radius-md);
    background: var(--surface-1);
    overflow: hidden;
  }

  .code-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.45rem 0.85rem;
    background: var(--surface-2);
    border-bottom: 1px solid var(--border-color);
    font-size: 0.8rem;
    color: var(--text-muted);
  }

  .copy-btn {
    background: var(--surface-3);
    color: var(--text-primary);
    border: 1px solid var(--border-color);
    border-radius: var(--border-radius-sm);
    padding: 0.2rem 0.55rem;
    font-size: 0.78rem;
    cursor: pointer;
  }

  .code-block {
    margin: 0;
    padding: 1rem;
    background: var(--surface-1);
    border: 1px solid var(--border-color);
    border-radius: var(--border-radius-md);
    overflow-x: auto;
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 0.86rem;
    line-height: 1.55;
    color: var(--text-primary);
  }

  .surface-panel .code-block {
    border: none;
    border-radius: 0;
  }

  .surface-note {
    margin: 0;
    padding: 0.75rem 1rem 0;
    font-size: 0.88rem;
    color: var(--text-secondary);
  }

  .surface-ctas {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    padding: 0.85rem 1rem 1rem;
  }

  .cta-primary,
  .cta-secondary {
    display: inline-block;
    padding: 0.5rem 0.9rem;
    border-radius: var(--border-radius-md);
    font-size: 0.88rem;
    font-weight: 600;
    text-decoration: none;
  }

  .cta-primary {
    background: var(--accent-primary);
    color: #ffffff;
  }

  .cta-secondary {
    background: var(--surface-2);
    color: var(--text-primary);
    border: 1px solid var(--border-color);
  }

  .output-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: 1rem;
  }
</style>
