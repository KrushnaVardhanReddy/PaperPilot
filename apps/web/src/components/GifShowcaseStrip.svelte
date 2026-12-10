<script lang="ts">
  interface ShowcaseDemo {
    id: string;
    badge: string;
    title: string;
    description: string;
    gifSrc: string;
    alt: string;
    toolHint: string;
  }

  const demos: ShowcaseDemo[] = [
    {
      id: 'zero-leak-redaction',
      badge: 'Privacy & Redaction',
      title: 'Zero-Leak Redaction',
      description: 'Permanently scrub PII and sensitive patterns locally in WASM—no bytes ever leave your browser.',
      gifSrc: '/demos/week01-zero-leak-redaction.gif',
      alt: 'Zero-leak client-side PDF redaction demo',
      toolHint: 'Redact'
    },
    {
      id: 'mcp-agent-bates-split',
      badge: 'MCP & Agents',
      title: 'MCP Agent Bates Split',
      description: 'Let AI agents split, Bates-stamp, and organize legal or compliance packets via MCP.',
      gifSrc: '/demos/week02-mcp-agent-bates-split.gif',
      alt: 'MCP agent Bates numbering and PDF split demo',
      toolHint: 'Split & Bates'
    },
    {
      id: 'structure-aware-rag',
      badge: 'AI & RAG',
      title: 'Structure-Aware RAG',
      description: 'Extract layout-preserving Markdown and semantic chunks ready for vector databases and LLMs.',
      gifSrc: '/demos/week03-structure-aware-rag.gif',
      alt: 'Structure-aware RAG chunking demo',
      toolHint: 'RAG Chunk'
    },
    {
      id: 'document-forensics-diff',
      badge: 'Forensics & Diff',
      title: 'Document Forensics Diff',
      description: 'Compare PDF revisions visually and structurally to catch subtle text, font, or metadata edits.',
      gifSrc: '/demos/week04-document-forensics-diff.gif',
      alt: 'Document forensics and visual diff demo',
      toolHint: 'Diff'
    },
    {
      id: 'pdfa-archival',
      badge: 'Compliance',
      title: 'PDF/A Archival',
      description: 'Validate and convert documents into ISO-compliant PDF/A-1b, PDF/A-2b, and PDF/A-3b archives.',
      gifSrc: '/demos/week07-pdfa-archival.gif',
      alt: 'PDF/A archival conversion demo',
      toolHint: 'PDF/A'
    },
    {
      id: 'office-to-markdown',
      badge: 'Conversion',
      title: 'Office to Markdown',
      description: 'Transform DOCX, XLSX, and PPTX files into clean, structured Markdown with tables intact.',
      gifSrc: '/demos/week10-office-to-markdown.gif',
      alt: 'Office to Markdown conversion demo',
      toolHint: 'Convert'
    },
    {
      id: 'batch-compression-scale',
      badge: 'Optimization',
      title: 'Batch Compression',
      description: 'Shrink multi-file PDF bundles at scale with lossless stream optimization and image downsampling.',
      gifSrc: '/demos/week11-batch-compression-scale.gif',
      alt: 'Batch PDF compression at scale demo',
      toolHint: 'Compress'
    },
    {
      id: 'agentic-pdf-repair',
      badge: 'Self-Healing PDF',
      title: 'Agentic PDF Repair',
      description: 'Automatically detect and repair corrupted cross-reference tables and broken streams.',
      gifSrc: '/demos/week12-agentic-pdf-repair.gif',
      alt: 'Agentic PDF repair demo',
      toolHint: 'Repair'
    },
    {
      id: 'metadata-scrubbing',
      badge: 'Security',
      title: 'Metadata Scrubbing',
      description: 'Strip hidden author tags, XMP history, annotations, and embedded tracking metadata in one pass.',
      gifSrc: '/demos/week19-metadata-scrubbing.gif',
      alt: 'PDF metadata scrubbing demo',
      toolHint: 'Scrub Metadata'
    },
    {
      id: 'python-pipe-68-tools',
      badge: 'Python & CLI',
      title: '68-Tool Python Pipeline',
      description: 'Compose 68+ native Rust PDF, RAG chunking, and conversion tools in Python or CLI.',
      gifSrc: '/demos/week28-python-pipe-68-tools.gif',
      alt: '68-tool Python pipeline demo',
      toolHint: 'Pipeline'
    }
  ];

  let activeDemo = $state<ShowcaseDemo | null>(null);
  let activeIndex = $state(0);
  let sliderTrack: HTMLDivElement | undefined = $state();

  function openModal(demo: ShowcaseDemo) {
    activeDemo = demo;
  }

  function closeModal() {
    activeDemo = null;
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && activeDemo) {
      closeModal();
    }
  }

  const desktopOnlyIds = new Set([
    'structure-aware-rag',
    'document-forensics-diff',
    'pdfa-archival',
    'office-to-markdown',
    'agentic-pdf-repair'
  ]);

  function getCtaLabel(demo: ShowcaseDemo): string {
    if (demo.id === 'mcp-agent-bates-split') return 'View MCP Docs →';
    if (demo.id === 'python-pipe-68-tools') return 'View Python Docs →';
    if (desktopOnlyIds.has(demo.id)) return 'Download Desktop App →';
    return 'Try in Browser →';
  }

  const wasmToolMap: Record<string, string> = {
    'zero-leak-redaction': 'img_redact',
    'batch-compression-scale': 'compress',
    'metadata-scrubbing': 'metadata'
  };

  function tryTool(demo?: ShowcaseDemo | null) {
    closeModal();
    if (demo?.id === 'mcp-agent-bates-split') {
      window.open('https://docs.usepaperpilot.com/developer/mcp-agent-integration/', '_blank', 'noopener');
      return;
    }
    if (demo?.id === 'python-pipe-68-tools') {
      window.open('https://docs.usepaperpilot.com/python/', '_blank', 'noopener');
      return;
    }
    if (demo && desktopOnlyIds.has(demo.id)) {
      const dl = document.getElementById('download') || document.getElementById('desktop-download');
      if (dl) {
        dl.scrollIntoView({ behavior: 'smooth', block: 'start' });
      } else {
        window.open('https://github.com/KrushnaVardhanReddy/PaperPilot/releases/latest', '_blank', 'noopener');
      }
      return;
    }
    const toolId = demo ? wasmToolMap[demo.id] : undefined;
    if (toolId) {
      window.location.href = `/?tool=${toolId}#wasm-playground`;
      return;
    }
    const el = document.getElementById('wasm-playground');
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'start' });
    } else {
      window.scrollTo({ top: 0, behavior: 'smooth' });
    }
  }

  function scrollToIndex(index: number) {
    if (!sliderTrack) return;
    const clamped = Math.max(0, Math.min(index, demos.length - 1));
    const card = sliderTrack.children[clamped] as HTMLElement | undefined;
    if (card) {
      sliderTrack.scrollTo({
        left: card.offsetLeft,
        behavior: 'smooth'
      });
    }
    activeIndex = clamped;
  }

  function prevSlide() {
    scrollToIndex(activeIndex - 1);
  }

  function nextSlide() {
    scrollToIndex(activeIndex + 1);
  }

  function handleScroll() {
    if (!sliderTrack) return;
    const scrollLeft = sliderTrack.scrollLeft;
    let closestIdx = 0;
    let minDiff = Infinity;
    for (let i = 0; i < sliderTrack.children.length; i++) {
      const child = sliderTrack.children[i] as HTMLElement;
      const diff = Math.abs(child.offsetLeft - scrollLeft);
      if (diff < minDiff) {
        minDiff = diff;
        closestIdx = i;
      }
    }
    activeIndex = closestIdx;
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<section class="gif-showcase-section" aria-label="Interactive product demos">
  <div class="gif-showcase-inner">
    <div class="gif-showcase-header">
      <span class="gif-showcase-eyebrow">See It In Action</span>
      <h2 class="gif-showcase-title">Built for Privacy, Agents &amp; Pipelines</h2>
      <p class="gif-showcase-subtitle">
        Browse 10 live workflows below—click any preview to inspect it up close, or jump straight into the browser playground.
      </p>
    </div>

    <div class="slider-wrapper">
      <button
        type="button"
        class="slider-arrow slider-arrow-prev"
        onclick={prevSlide}
        disabled={activeIndex === 0}
        aria-label="Previous demos"
      >
        &#8249;
      </button>

      <div
        class="slider-track"
        bind:this={sliderTrack}
        onscroll={handleScroll}
        role="region"
        aria-label="Demo cards carousel"
      >
        {#each demos as demo (demo.id)}
          <article class="gif-card">
            <button
              type="button"
              class="gif-thumb-wrap"
              onclick={() => openModal(demo)}
              aria-label={`Inspect ${demo.title} demo`}
            >
              <img
                src={demo.gifSrc}
                alt={demo.alt}
                loading="lazy"
                class="gif-thumb"
              />
              <span class="gif-zoom-pill">Click to expand</span>
            </button>

            <div class="gif-card-body">
              <span class="gif-badge">{demo.badge}</span>
              <h3 class="gif-card-title">{demo.title}</h3>
              <p class="gif-card-desc">{demo.description}</p>
              <button
                type="button"
                class="gif-card-cta"
                onclick={() => tryTool(demo)}
              >
                {getCtaLabel(demo)}
              </button>
            </div>
          </article>
        {/each}
      </div>

      <button
        type="button"
        class="slider-arrow slider-arrow-next"
        onclick={nextSlide}
        disabled={activeIndex >= demos.length - 1}
        aria-label="Next demos"
      >
        &#8250;
      </button>
    </div>

    <div class="slider-dots" role="tablist" aria-label="Demo slide navigation">
      {#each demos as demo, i (demo.id)}
        <button
          type="button"
          class="slider-dot"
          class:active={i === activeIndex}
          onclick={() => scrollToIndex(i)}
          aria-label={`Go to ${demo.title}`}
          aria-selected={i === activeIndex}
          role="tab"
        ></button>
      {/each}
    </div>
  </div>
</section>

{#if activeDemo}
  <div
    class="gif-modal-backdrop"
    role="dialog"
    aria-modal="true"
    aria-label={activeDemo.title}
    tabindex="-1"
    onclick={(e) => {
      if (e.target === e.currentTarget) closeModal();
    }}
    onkeydown={(e) => {
      if (e.key === 'Escape') closeModal();
    }}
  >
    <div class="gif-modal-card">
      <div class="gif-modal-header">
        <div>
          <span class="gif-badge">{activeDemo.badge}</span>
          <h3 class="gif-modal-title">{activeDemo.title}</h3>
        </div>
        <button
          type="button"
          class="gif-modal-close"
          onclick={closeModal}
          aria-label="Close modal"
        >
          ✕
        </button>
      </div>

      <div class="gif-modal-media">
        <img src={activeDemo.gifSrc} alt={activeDemo.alt} class="gif-modal-img" />
      </div>

      <div class="gif-modal-footer">
        <p class="gif-modal-desc">{activeDemo.description}</p>
        <button type="button" class="gif-try-btn" onclick={() => tryTool(activeDemo)}>
          {getCtaLabel(activeDemo)}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .gif-showcase-section {
    padding: 3rem 1.5rem;
    max-width: 1240px;
    margin: 0 auto;
  }

  .gif-showcase-header {
    text-align: center;
    margin-bottom: 2rem;
  }

  .gif-showcase-eyebrow {
    display: inline-block;
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #38bdf8;
    margin-bottom: 0.5rem;
  }

  .gif-showcase-title {
    font-size: clamp(1.5rem, 2.5vw, 2rem);
    font-weight: 700;
    margin: 0 0 0.5rem;
    color: inherit;
  }

  .gif-showcase-subtitle {
    font-size: 0.95rem;
    opacity: 0.8;
    max-width: 620px;
    margin: 0 auto;
  }

  .slider-wrapper {
    position: relative;
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .slider-track {
    display: flex;
    gap: 1.25rem;
    overflow-x: auto;
    scroll-snap-type: x mandatory;
    scroll-behavior: smooth;
    scrollbar-width: none;
    -ms-overflow-style: none;
    padding: 0.25rem 0 0.5rem;
    width: 100%;
  }

  .slider-track::-webkit-scrollbar {
    display: none;
  }

  .gif-card {
    flex: 0 0 calc((100% - 2.5rem) / 3);
    scroll-snap-align: start;
    display: flex;
    flex-direction: column;
    text-align: left;
    background: #0f172a;
    color: #f8fafc;
    border: 1px solid rgba(148, 163, 184, 0.2);
    border-radius: 16px;
    overflow: hidden;
    transition: transform 0.18s ease, border-color 0.18s ease, box-shadow 0.18s ease;
  }

  @media (max-width: 1024px) {
    .gif-card {
      flex: 0 0 calc((100% - 1.25rem) / 2);
    }
  }

  @media (max-width: 640px) {
    .gif-card {
      flex: 0 0 100%;
    }

    .slider-arrow {
      display: none;
    }
  }

  .gif-card:hover {
    transform: translateY(-4px);
    border-color: rgba(56, 189, 248, 0.55);
    box-shadow: 0 14px 30px rgba(2, 6, 23, 0.35);
  }

  .gif-thumb-wrap {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 10;
    background: #020617;
    overflow: hidden;
    border: none;
    padding: 0;
    cursor: pointer;
    display: block;
  }

  .gif-thumb {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .gif-zoom-pill {
    position: absolute;
    right: 0.6rem;
    bottom: 0.6rem;
    font-size: 0.7rem;
    font-weight: 600;
    padding: 0.2rem 0.55rem;
    border-radius: 999px;
    background: rgba(15, 23, 42, 0.85);
    color: #e2e8f0;
    border: 1px solid rgba(148, 163, 184, 0.3);
    opacity: 0;
    transition: opacity 0.18s ease;
  }

  .gif-thumb-wrap:hover .gif-zoom-pill {
    opacity: 1;
  }

  .gif-card-body {
    padding: 1rem 1.15rem 1.2rem;
    display: flex;
    flex-direction: column;
    flex: 1;
    gap: 0.45rem;
  }

  .gif-badge {
    display: inline-block;
    width: fit-content;
    font-size: 0.7rem;
    font-weight: 600;
    padding: 0.18rem 0.55rem;
    border-radius: 999px;
    background: rgba(56, 189, 248, 0.14);
    color: #38bdf8;
  }

  .gif-card-title {
    font-size: 1.02rem;
    font-weight: 700;
    margin: 0.15rem 0 0;
    color: #f8fafc;
  }

  .gif-card-desc {
    font-size: 0.84rem;
    line-height: 1.45;
    color: #cbd5e1;
    margin: 0;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .gif-card-cta {
    margin-top: auto;
    padding-top: 0.55rem;
    background: none;
    border: none;
    color: #38bdf8;
    font-size: 0.84rem;
    font-weight: 700;
    text-align: left;
    cursor: pointer;
    padding-left: 0;
    padding-right: 0;
    width: fit-content;
    transition: color 0.15s ease, transform 0.15s ease;
  }

  .gif-card-cta:hover {
    color: #7dd3fc;
    transform: translateX(2px);
  }

  .slider-arrow {
    flex-shrink: 0;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: 999px;
    border: 1px solid rgba(148, 163, 184, 0.3);
    background: #0f172a;
    color: #f8fafc;
    font-size: 1.5rem;
    line-height: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: border-color 0.15s ease, background 0.15s ease, opacity 0.15s ease;
  }

  .slider-arrow:hover:not(:disabled) {
    border-color: #38bdf8;
    background: #1e293b;
  }

  .slider-arrow:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  .slider-dots {
    display: flex;
    justify-content: center;
    gap: 0.5rem;
    margin-top: 1.25rem;
  }

  .slider-dot {
    width: 0.55rem;
    height: 0.55rem;
    border-radius: 999px;
    border: none;
    padding: 0;
    background: rgba(148, 163, 184, 0.35);
    cursor: pointer;
    transition: width 0.2s ease, background 0.2s ease;
  }

  .slider-dot.active {
    width: 1.5rem;
    background: #38bdf8;
  }

  .gif-modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 1000;
    background: rgba(2, 6, 23, 0.8);
    backdrop-filter: blur(6px);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 1.5rem;
  }

  .gif-modal-card {
    width: min(860px, 100%);
    background: #0f172a;
    color: #f8fafc;
    border: 1px solid rgba(148, 163, 184, 0.25);
    border-radius: 20px;
    overflow: hidden;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.55);
  }

  .gif-modal-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 1rem;
    padding: 1.25rem 1.5rem 0.75rem;
  }

  .gif-modal-title {
    margin: 0.35rem 0 0;
    font-size: 1.25rem;
    font-weight: 700;
  }

  .gif-modal-close {
    background: rgba(148, 163, 184, 0.15);
    color: #f8fafc;
    border: none;
    border-radius: 999px;
    width: 2rem;
    height: 2rem;
    cursor: pointer;
    font-size: 1rem;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .gif-modal-close:hover {
    background: rgba(148, 163, 184, 0.3);
  }

  .gif-modal-media {
    background: #020617;
    padding: 0.5rem 1.5rem;
    display: flex;
    justify-content: center;
  }

  .gif-modal-img {
    max-width: 100%;
    max-height: 60vh;
    border-radius: 10px;
    object-fit: contain;
  }

  .gif-modal-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    flex-wrap: wrap;
    padding: 1rem 1.5rem 1.35rem;
  }

  .gif-modal-desc {
    margin: 0;
    font-size: 0.9rem;
    color: #cbd5e1;
    flex: 1 1 320px;
  }

  .gif-try-btn {
    background: #38bdf8;
    color: #020617;
    border: none;
    border-radius: 10px;
    padding: 0.65rem 1.25rem;
    font-weight: 700;
    font-size: 0.9rem;
    cursor: pointer;
    transition: background 0.15s ease;
  }

  .gif-try-btn:hover {
    background: #7dd3fc;
  }
</style>
