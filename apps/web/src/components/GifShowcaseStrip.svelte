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
      id: 'agentic-pdf-repair',
      badge: 'Self-Healing PDF',
      title: 'Agentic PDF Repair',
      description: 'Automatically detect and repair corrupted cross-reference tables and broken streams.',
      gifSrc: '/demos/week12-agentic-pdf-repair.gif',
      alt: 'Agentic PDF repair demo',
      toolHint: 'Repair'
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

  function tryTool() {
    closeModal();
    const el = document.getElementById('wasm-playground');
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'start' });
    } else {
      window.scrollTo({ top: 0, behavior: 'smooth' });
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<section class="gif-showcase-section" aria-label="Interactive product demos">
  <div class="gif-showcase-inner">
    <div class="gif-showcase-header">
      <span class="gif-showcase-eyebrow">See It In Action</span>
      <h2 class="gif-showcase-title">Built for Privacy, Agents &amp; Pipelines</h2>
      <p class="gif-showcase-subtitle">
        Click any workflow below to inspect it up close, then try it live in the browser playground.
      </p>
    </div>

    <div class="gif-grid">
      {#each demos as demo (demo.id)}
        <button
          type="button"
          class="gif-card"
          onclick={() => openModal(demo)}
          aria-label={`Inspect ${demo.title} demo`}
        >
          <div class="gif-thumb-wrap">
            <img
              src={demo.gifSrc}
              alt={demo.alt}
              loading="lazy"
              class="gif-thumb"
            />
            <span class="gif-zoom-pill">Click to expand</span>
          </div>
          <div class="gif-card-body">
            <span class="gif-badge">{demo.badge}</span>
            <h3 class="gif-card-title">{demo.title}</h3>
            <p class="gif-card-desc">{demo.description}</p>
          </div>
        </button>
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
        <button type="button" class="gif-try-btn" onclick={tryTool}>
          Try this tool →
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .gif-showcase-section {
    padding: 3rem 1.5rem;
    max-width: 1200px;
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
    max-width: 600px;
    margin: 0 auto;
  }

  .gif-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 1.25rem;
  }

  @media (max-width: 1024px) {
    .gif-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  @media (max-width: 640px) {
    .gif-grid {
      grid-template-columns: 1fr;
    }
  }

  .gif-card {
    display: flex;
    flex-direction: column;
    text-align: left;
    background: #0f172a;
    color: #f8fafc;
    border: 1px solid rgba(148, 163, 184, 0.2);
    border-radius: 16px;
    overflow: hidden;
    padding: 0;
    cursor: pointer;
    transition: transform 0.18s ease, border-color 0.18s ease, box-shadow 0.18s ease;
  }

  .gif-card:hover {
    transform: translateY(-3px);
    border-color: rgba(56, 189, 248, 0.55);
    box-shadow: 0 12px 28px rgba(2, 6, 23, 0.35);
  }

  .gif-thumb-wrap {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 10;
    background: #020617;
    overflow: hidden;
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
    transition: opacity 0.15s ease;
  }

  .gif-card:hover .gif-zoom-pill {
    opacity: 1;
  }

  .gif-card-body {
    padding: 1rem 1.1rem 1.2rem;
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
  }

  .gif-badge {
    display: inline-block;
    align-self: flex-start;
    font-size: 0.7rem;
    font-weight: 600;
    padding: 0.18rem 0.55rem;
    border-radius: 999px;
    background: rgba(56, 189, 248, 0.15);
    color: #38bdf8;
  }

  .gif-card-title {
    font-size: 1.05rem;
    font-weight: 700;
    margin: 0.15rem 0 0;
    color: #f8fafc;
  }

  .gif-card-desc {
    font-size: 0.85rem;
    line-height: 1.45;
    color: #94a3b8;
    margin: 0;
  }

  .gif-modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 1000;
    background: rgba(2, 6, 23, 0.8);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 1.25rem;
  }

  .gif-modal-card {
    width: 100%;
    max-width: 860px;
    background: #0f172a;
    color: #f8fafc;
    border: 1px solid rgba(148, 163, 184, 0.25);
    border-radius: 18px;
    overflow: hidden;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.55);
  }

  .gif-modal-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 1rem;
    padding: 1.1rem 1.35rem;
    border-bottom: 1px solid rgba(148, 163, 184, 0.15);
  }

  .gif-modal-title {
    margin: 0.35rem 0 0;
    font-size: 1.25rem;
    font-weight: 700;
  }

  .gif-modal-close {
    background: rgba(148, 163, 184, 0.12);
    color: #e2e8f0;
    border: none;
    border-radius: 8px;
    width: 2rem;
    height: 2rem;
    font-size: 1rem;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .gif-modal-close:hover {
    background: rgba(148, 163, 184, 0.25);
  }

  .gif-modal-media {
    background: #020617;
    display: flex;
    justify-content: center;
    max-height: 65vh;
    overflow: hidden;
  }

  .gif-modal-img {
    width: 100%;
    height: auto;
    max-height: 65vh;
    object-fit: contain;
    display: block;
  }

  .gif-modal-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    flex-wrap: wrap;
    padding: 1rem 1.35rem;
    border-top: 1px solid rgba(148, 163, 184, 0.15);
  }

  .gif-modal-desc {
    margin: 0;
    font-size: 0.9rem;
    color: #cbd5e1;
    flex: 1 1 300px;
  }

  .gif-try-btn {
    background: #38bdf8;
    color: #0f172a;
    border: none;
    border-radius: 10px;
    padding: 0.6rem 1.15rem;
    font-size: 0.9rem;
    font-weight: 700;
    cursor: pointer;
    white-space: nowrap;
  }

  .gif-try-btn:hover {
    background: #7dd3fc;
  }
</style>
