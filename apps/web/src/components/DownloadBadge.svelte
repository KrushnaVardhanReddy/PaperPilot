<script lang="ts">
  import { onMount } from 'svelte';
  import { ENABLE_DOWNLOAD_COUNT_BADGE, MIN_DOWNLOAD_COUNT_THRESHOLD } from '../constants';

  interface Props {
    repo?: string;
    npmPackage?: string;
    forceShow?: boolean;
    minThreshold?: number;
  }

  let {
    repo = 'KrushnaVardhanReddy/PaperPilot',
    npmPackage = '@usepaperpilot/mcp',
    forceShow = false,
    minThreshold = MIN_DOWNLOAD_COUNT_THRESHOLD
  }: Props = $props();

  let downloadCount = $state<number | null>(null);
  let githubDownloads = $state<number>(0);
  let npmDownloads = $state<number>(0);
  let pypiDownloads = $state<number>(0);
  let latestReleaseTag = $state<string | null>(null);
  let loading = $state(true);

  // If feature flag is off and not explicitly forced, do not query or display
  const isEnabled = $derived(forceShow || ENABLE_DOWNLOAD_COUNT_BADGE);

  onMount(async () => {
    if (!isEnabled) {
      loading = false;
      return;
    }

    try {
      const cacheKey = `eco_dls_${repo}_${npmPackage}`;
      const cached = sessionStorage.getItem(cacheKey);
      if (cached) {
        const parsed = JSON.parse(cached);
        if (Date.now() - parsed.timestamp < 1000 * 60 * 15) { // 15 min cache
          downloadCount = parsed.count;
          githubDownloads = parsed.ghCount || 0;
          npmDownloads = parsed.npmCount || 0;
          pypiDownloads = parsed.pypiCount ?? Math.max(0, parsed.count - githubDownloads - npmDownloads);
          latestReleaseTag = parsed.tag;
          loading = false;
          return;
        }
      }

      const pypiPackages = [
        'usepaperpilot',
        'langchain-paperpilot',
        'llama-index-readers-paperpilot',
        'haystack-paperpilot'
      ];

      // Fetch GitHub Releases, npm, and PyPI stats in parallel
      const [ghRes, npmRes, ...pypiResults] = await Promise.allSettled([
        fetch(`https://api.github.com/repos/${repo}/releases`),
        fetch(`https://api.npmjs.org/downloads/range/2026-01-01:${new Date().toISOString().slice(0, 10)}/${npmPackage}`),
        ...pypiPackages.map((pkg) =>
          fetch(`https://img.shields.io/pypi/dm/${pkg}.json`)
            .then((r) => (r.ok ? r.json() : null))
            .catch(() => null)
        )
      ]);

      let ghTotal = 0;
      let npmTotal = 0;
      let pypiTotal = 0;

      if (ghRes.status === 'fulfilled' && ghRes.value.ok) {
        const releases = await ghRes.value.json();
        if (Array.isArray(releases) && releases.length > 0) {
          latestReleaseTag = releases[0].tag_name || releases[0].name;
          for (const rel of releases) {
            if (Array.isArray(rel.assets)) {
              for (const asset of rel.assets) {
                ghTotal += Number(asset.download_count) || 0;
              }
            }
          }
        }
      }

      if (npmRes.status === 'fulfilled' && npmRes.value.ok) {
        const npmData = await npmRes.value.json();
        if (Array.isArray(npmData?.downloads)) {
          for (const item of npmData.downloads) {
            npmTotal += Number(item.downloads) || 0;
          }
        }
      }

      for (const pypiRes of pypiResults) {
        if (pypiRes.status === 'fulfilled' && pypiRes.value?.value) {
          const raw = String(pypiRes.value.value).trim().toLowerCase().replace(/,/g, '').replace(/\/(month|week|day)$/, '');
          if (raw.endsWith('m')) {
            pypiTotal += Math.round(parseFloat(raw) * 1_000_000) || 0;
          } else if (raw.endsWith('k')) {
            pypiTotal += Math.round(parseFloat(raw) * 1_000) || 0;
          } else {
            pypiTotal += parseInt(raw, 10) || 0;
          }
        }
      }

      const total = ghTotal + npmTotal + pypiTotal;
      if (total > 0) {
        downloadCount = total;
        githubDownloads = ghTotal;
        npmDownloads = npmTotal;
        pypiDownloads = pypiTotal;
        sessionStorage.setItem(
          cacheKey,
          JSON.stringify({
            count: total,
            ghCount: ghTotal,
            npmCount: npmTotal,
            pypiCount: pypiTotal,
            tag: latestReleaseTag,
            timestamp: Date.now()
          })
        );
      }
    } catch {
      // Fallback silently if offline or rate limited
    } finally {
      loading = false;
    }
  });

  function formatCount(count: number): string {
    if (count >= 1_000_000) {
      const millions = Math.floor(count / 100_000) / 10;
      return `${millions % 1 === 0 ? millions.toFixed(0) : millions.toFixed(1)}M+`;
    }
    if (count >= 1_000) {
      // Use floor so 1,061 stays true to "1K+" (doesn't falsely round up before reaching 1,100)
      const thousands = Math.floor(count / 100) / 10;
      return `${thousands % 1 === 0 ? thousands.toFixed(0) : thousands.toFixed(1)}K+`;
    }
    return count.toLocaleString();
  }

  const shouldRender = $derived(
    isEnabled && !loading && downloadCount !== null && downloadCount >= minThreshold
  );
  const tooltip = $derived(
    downloadCount !== null
      ? `${downloadCount.toLocaleString()} total ecosystem downloads (${githubDownloads.toLocaleString()} desktop/CLI + ${pypiDownloads.toLocaleString()} PyPI + ${npmDownloads.toLocaleString()} npm)${latestReleaseTag ? ` · Latest: ${latestReleaseTag}` : ''}`
      : 'Ecosystem Downloads'
  );
</script>

{#if shouldRender}
<div class="downloads-badge-wrap">
  <a
    href={`https://github.com/${repo}/releases/latest`}
    target="_blank"
    rel="noopener noreferrer"
    class="downloads-badge"
    aria-label={tooltip}
  >
    <svg class="dl-icon" viewBox="0 0 24 24" width="14" height="14" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round">
      <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
      <polyline points="7 10 12 15 17 10"></polyline>
      <line x1="12" y1="15" x2="12" y2="3"></line>
    </svg>
    <span class="label">Downloads</span>
    <span class="count-pill">
      {formatCount(downloadCount!)}
    </span>
  </a>

  <div class="downloads-popover" role="tooltip">
    <div class="popover-title">Total downloads ({formatCount(downloadCount!)})</div>
    <ul>
      <li><span>Desktop &amp; CLI (GitHub)</span><strong>{githubDownloads.toLocaleString()}</strong></li>
      <li><span>Python packages (PyPI)</span><strong>{pypiDownloads.toLocaleString()}</strong></li>
      <li><span>MCP package (npm)</span><strong>{npmDownloads.toLocaleString()}</strong></li>
    </ul>
  </div>
</div>
{/if}

<style>
  .downloads-badge-wrap {
    position: relative;
    display: inline-flex;
  }

  .downloads-badge {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 8px 3px 8px;
    font-size: 0.75rem;
    font-weight: 500;
    color: #94a3b8;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 9999px;
    text-decoration: none;
    transition: all 0.2s ease;
  }

  .downloads-badge:hover {
    color: #f1f5f9;
    background: rgba(255, 255, 255, 0.1);
    border-color: rgba(99, 102, 241, 0.4);
  }

  .dl-icon {
    color: #818cf8;
  }

  .count-pill {
    background: rgba(99, 102, 241, 0.2);
    color: #c7d2fe;
    font-weight: 700;
    font-size: 0.72rem;
    padding: 1px 6px;
    border-radius: 9999px;
    border: 1px solid rgba(99, 102, 241, 0.35);
  }

  .downloads-popover {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    min-width: 220px;
    padding: 10px 12px;
    border-radius: 10px;
    background: rgba(15, 23, 42, 0.96);
    border: 1px solid rgba(99, 102, 241, 0.35);
    box-shadow: 0 12px 28px rgba(0, 0, 0, 0.4);
    color: #e2e8f0;
    font-size: 0.74rem;
    line-height: 1.4;
    opacity: 0;
    transform: translateY(-4px);
    pointer-events: none;
    transition: opacity 0.16s ease, transform 0.16s ease;
    z-index: 60;
    white-space: nowrap;
  }

  .downloads-badge-wrap:hover .downloads-popover,
  .downloads-badge-wrap:focus-within .downloads-popover {
    opacity: 1;
    transform: translateY(0);
  }

  .popover-title {
    font-weight: 700;
    color: #f8fafc;
    margin-bottom: 6px;
    padding-bottom: 5px;
    border-bottom: 1px solid rgba(148, 163, 184, 0.2);
  }

  .downloads-popover ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .downloads-popover li {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    color: #cbd5e1;
  }

  .downloads-popover strong {
    color: #c7d2fe;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
</style>
