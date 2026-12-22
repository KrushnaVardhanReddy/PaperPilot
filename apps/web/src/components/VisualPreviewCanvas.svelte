<script lang="ts">
  export type PreviewMode = 'rotate' | 'watermark' | 'bates' | 'redact';
  export type BatesPosition = 'bottom-center' | 'bottom-right' | 'top-center' | 'top-right';

  interface Props {
    mode: PreviewMode;
    fileName?: string;
    angle?: number;
    watermarkText?: string;
    watermarkOpacity?: number;
    watermarkFontSize?: number;
    watermarkColor?: string;
    batesLabel?: string;
    batesPosition?: BatesPosition;
    redactX?: number;
    redactY?: number;
    redactW?: number;
    redactH?: number;
    imageFile?: File | null;
  }

  let {
    mode,
    fileName = 'document.pdf',
    angle = 0,
    watermarkText = 'CONFIDENTIAL',
    watermarkOpacity = 0.2,
    watermarkFontSize = 28,
    watermarkColor = '#808080',
    batesLabel = 'Page 1 of 10',
    batesPosition = 'bottom-right',
    redactX = 50,
    redactY = 50,
    redactW = 200,
    redactH = 100,
    imageFile = null
  }: Props = $props();

  let showAfter = $state(true);
  let canvasEl: HTMLCanvasElement | null = $state(null);
  let loadedImage: HTMLImageElement | null = $state(null);
  let imageNaturalW = $state(0);
  let imageNaturalH = $state(0);

  $effect(() => {
    if (!imageFile || !imageFile.type.startsWith('image/')) {
      loadedImage = null;
      imageNaturalW = 0;
      imageNaturalH = 0;
      return;
    }

    const url = URL.createObjectURL(imageFile);
    const img = new Image();
    img.onload = () => {
      loadedImage = img;
      imageNaturalW = img.naturalWidth;
      imageNaturalH = img.naturalHeight;
    };
    img.onerror = () => {
      loadedImage = null;
      imageNaturalW = 0;
      imageNaturalH = 0;
    };
    img.src = url;

    return () => {
      URL.revokeObjectURL(url);
    };
  });

  function drawDocumentWireframe(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number) {
    ctx.save();
    ctx.shadowColor = 'rgba(0, 0, 0, 0.14)';
    ctx.shadowBlur = 12;
    ctx.shadowOffsetY = 4;
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(x, y, w, h);
    ctx.restore();

    ctx.strokeStyle = '#cbd5e1';
    ctx.lineWidth = 1;
    ctx.strokeRect(x, y, w, h);

    // Header bar
    ctx.fillStyle = '#e2e8f0';
    ctx.fillRect(x + 18, y + 18, w * 0.48, 10);

    // Simulated body lines
    ctx.fillStyle = '#f1f5f9';
    const lineCount = 8;
    const startY = y + 42;
    const gap = Math.max(14, (h - 70) / lineCount);
    for (let i = 0; i < lineCount; i++) {
      const lineW = i % 3 === 2 ? w * 0.58 : w - 36;
      ctx.fillRect(x + 18, startY + i * gap, lineW, 6);
    }

    // Small footer accent line
    ctx.fillStyle = '#e2e8f0';
    ctx.fillRect(x + 18, y + h - 22, w - 36, 1);
  }

  function drawPreview() {
    if (!canvasEl) return;
    const ctx = canvasEl.getContext('2d');
    if (!ctx) return;

    const cssW = 360;
    const cssH = 260;
    const dpr = typeof window !== 'undefined' ? window.devicePixelRatio || 1 : 1;

    if (canvasEl.width !== Math.floor(cssW * dpr) || canvasEl.height !== Math.floor(cssH * dpr)) {
      canvasEl.width = Math.floor(cssW * dpr);
      canvasEl.height = Math.floor(cssH * dpr);
    }

    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, cssW, cssH);

    // Subtle canvas backdrop
    ctx.fillStyle = 'rgba(148, 163, 184, 0.12)';
    ctx.fillRect(0, 0, cssW, cssH);

    const cx = cssW / 2;
    const cy = cssH / 2;

    if (mode === 'redact' && loadedImage && imageNaturalW > 0 && imageNaturalH > 0) {
      const pad = 16;
      const scale = Math.min((cssW - pad * 2) / imageNaturalW, (cssH - pad * 2) / imageNaturalH);
      const drawW = imageNaturalW * scale;
      const drawH = imageNaturalH * scale;
      const dx = (cssW - drawW) / 2;
      const dy = (cssH - drawH) / 2;

      ctx.drawImage(loadedImage, dx, dy, drawW, drawH);

      if (showAfter) {
        const bx = dx + redactX * scale;
        const by = dy + redactY * scale;
        const bw = Math.max(2, redactW * scale);
        const bh = Math.max(2, redactH * scale);

        ctx.fillStyle = 'rgba(0, 0, 0, 0.92)';
        ctx.fillRect(bx, by, bw, bh);
        ctx.strokeStyle = '#ef4444';
        ctx.lineWidth = 1.5;
        ctx.strokeRect(bx, by, bw, bh);
      }
      return;
    }

    // Standard document page rectangle (portrait A4-ish ratio)
    const pageW = 152;
    const pageH = 204;
    const effectiveAngle = mode === 'rotate' && showAfter ? ((angle % 360) + 360) % 360 : 0;
    const isQuarterTurn = effectiveAngle === 90 || effectiveAngle === 270;
    const scale = isQuarterTurn ? 0.88 : 1;

    ctx.save();
    ctx.translate(cx, cy);
    ctx.rotate((effectiveAngle * Math.PI) / 180);
    ctx.scale(scale, scale);

    drawDocumentWireframe(ctx, -pageW / 2, -pageH / 2, pageW, pageH);

    // Corner orientation indicator for rotate mode
    if (mode === 'rotate') {
      ctx.fillStyle = showAfter ? '#2563eb' : '#64748b';
      ctx.font = 'bold 10px sans-serif';
      ctx.textAlign = 'left';
      ctx.textBaseline = 'top';
      ctx.fillText('▲ TOP', -pageW / 2 + 12, -pageH / 2 + 6);
    }

    // Watermark overlay
    if (mode === 'watermark' && showAfter) {
      const text = (watermarkText || 'WATERMARK').trim();
      ctx.save();
      ctx.globalAlpha = watermarkOpacity;
      ctx.fillStyle = watermarkColor;
      ctx.font = `700 ${Math.max(12, Math.min(watermarkFontSize, 42))}px sans-serif`;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.rotate(-Math.PI / 4);
      ctx.fillText(text, 0, 0, Math.max(40, Math.hypot(pageW, pageH) - 24));
      ctx.restore();
    }

    // Bates / Page Number corner stamp overlay
    if (mode === 'bates' && showAfter) {
      const label = (batesLabel || 'BATES-0001').trim();
      ctx.font = '600 9px monospace';
      const padX = 5;
      const boxW = Math.min(pageW - 16, ctx.measureText(label).width + padX * 2);
      const boxH = 16;

      let sx = 0;
      let sy = pageH / 2 - boxH - 8;
      if (batesPosition === 'bottom-right') {
        sx = pageW / 2 - boxW - 10;
        sy = pageH / 2 - boxH - 8;
      } else if (batesPosition === 'bottom-center') {
        sx = -boxW / 2;
        sy = pageH / 2 - boxH - 8;
      } else if (batesPosition === 'top-right') {
        sx = pageW / 2 - boxW - 10;
        sy = -pageH / 2 + 8;
      } else {
        sx = -boxW / 2;
        sy = -pageH / 2 + 8;
      }

      ctx.fillStyle = 'rgba(37, 99, 235, 0.14)';
      ctx.fillRect(sx, sy, boxW, boxH);
      ctx.strokeStyle = '#2563eb';
      ctx.lineWidth = 1;
      ctx.strokeRect(sx, sy, boxW, boxH);

      ctx.fillStyle = '#1d4ed8';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText(label, sx + boxW / 2, sy + boxH / 2 + 0.5, Math.max(20, boxW - padX * 2));
    }

    // Redact fallback wireframe overlay
    if (mode === 'redact' && showAfter) {
      const scaleX = pageW / 400;
      const scaleY = pageH / 520;
      const bx = -pageW / 2 + Math.min(pageW - 16, Math.max(0, redactX * scaleX));
      const by = -pageH / 2 + Math.min(pageH - 16, Math.max(0, redactY * scaleY));
      const bw = Math.min(pageW - 16, Math.max(12, redactW * scaleX));
      const bh = Math.min(pageH - 16, Math.max(10, redactH * scaleY));

      ctx.fillStyle = 'rgba(0, 0, 0, 0.92)';
      ctx.fillRect(bx, by, bw, bh);
      ctx.strokeStyle = '#ef4444';
      ctx.lineWidth = 1.5;
      ctx.strokeRect(bx, by, bw, bh);
    }

    ctx.restore();
  }

  $effect(() => {
    // Track all reactive inputs
    void mode;
    void angle;
    void watermarkText;
    void watermarkOpacity;
    void watermarkFontSize;
    void watermarkColor;
    void batesLabel;
    void batesPosition;
    void redactX;
    void redactY;
    void redactW;
    void redactH;
    void showAfter;
    void loadedImage;
    void imageNaturalW;
    void imageNaturalH;
    drawPreview();
  });
</script>

<div class="visual-preview-card">
  <div class="preview-header">
    <div class="preview-title">
      <span class="preview-badge">LIVE PREVIEW</span>
      <span class="preview-filename" title={fileName}>{fileName}</span>
    </div>
    <div class="preview-toggle" role="group" aria-label="Before and after preview toggle">
      <button
        type="button"
        class:active={!showAfter}
        onclick={() => (showAfter = false)}
      >
        Before
      </button>
      <button
        type="button"
        class:active={showAfter}
        onclick={() => (showAfter = true)}
      >
        After
      </button>
    </div>
  </div>

  <div class="canvas-wrap">
    <canvas
      bind:this={canvasEl}
      class="preview-canvas"
      aria-label={`Visual preview for ${mode} (${showAfter ? 'After' : 'Before'})`}
    ></canvas>
  </div>
</div>

<style>
  .visual-preview-card {
    margin: 1rem 0;
    border: 1px solid var(--border-color, rgba(148, 163, 184, 0.3));
    border-radius: var(--border-radius-md, 10px);
    background: var(--bg-surface, rgba(255, 255, 255, 0.04));
    overflow: hidden;
  }

  .preview-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    padding: 0.6rem 0.85rem;
    border-bottom: 1px solid var(--border-color, rgba(148, 163, 184, 0.2));
  }

  .preview-title {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-width: 0;
  }

  .preview-badge {
    font-size: 0.65rem;
    font-weight: 700;
    letter-spacing: 0.06em;
    padding: 0.15rem 0.45rem;
    border-radius: 999px;
    background: rgba(37, 99, 235, 0.15);
    color: #3b82f6;
    flex-shrink: 0;
  }

  .preview-filename {
    font-size: 0.8rem;
    color: var(--text-secondary, #94a3b8);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .preview-toggle {
    display: inline-flex;
    border: 1px solid var(--border-color, rgba(148, 163, 184, 0.3));
    border-radius: 6px;
    overflow: hidden;
    flex-shrink: 0;
  }

  .preview-toggle button {
    border: none;
    background: transparent;
    color: var(--text-secondary, #94a3b8);
    font-size: 0.75rem;
    font-weight: 600;
    padding: 0.28rem 0.65rem;
    cursor: pointer;
    transition: background 0.15s ease, color 0.15s ease;
  }

  .preview-toggle button.active {
    background: #2563eb;
    color: #ffffff;
  }

  .canvas-wrap {
    display: flex;
    justify-content: center;
    align-items: center;
    padding: 0.85rem;
  }

  .preview-canvas {
    width: 100%;
    max-width: 360px;
    height: auto;
    aspect-ratio: 360 / 260;
    border-radius: 6px;
    display: block;
  }
</style>
