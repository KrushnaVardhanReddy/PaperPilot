<script lang="ts">
  import { BLOG_POSTS, getBlogPostBySlug, type SurfaceId } from '../lib/blogPosts';
  import { DOWNLOAD_URL } from '../constants';

  interface Props {
    slug: string | null;
    onNavigate: (path: string) => void;
  }

  let { slug, onNavigate }: Props = $props();

  let activeSurface = $state<SurfaceId>('python');
  let copiedKey = $state<string | null>(null);

  let post = $derived(slug ? getBlogPostBySlug(slug) : undefined);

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
  });

  function handleLinkClick(e: MouseEvent, path: string) {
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

    <div class="blog-grid">
      {#each BLOG_POSTS as item}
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
              {#if surface.id === 'wasm'}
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
            <h3>Before (<code>scan_pii</code>)</h3>
            <pre class="code-block"><code>{post.postRunOutput.beforeScan}</code></pre>
          </div>
          <div>
            <h3>After (<code>scan_pii</code>)</h3>
            <pre class="code-block"><code>{post.postRunOutput.afterScan}</code></pre>
          </div>
        </div>
        <h3>Redacted Markdown Sent to LLM</h3>
        <pre class="code-block"><code>{post.postRunOutput.redactedMarkdown}</code></pre>
      </section>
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
