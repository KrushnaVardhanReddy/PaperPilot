<script lang="ts">
  import {
    addRedactBox,
    deleteRedactBox,
    hitTestRedactBox,
    type RedactRect
  } from '../lib/redactBoxes';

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
    redactBoxes?: RedactRect[];
    selectedRedactIndex?: number;
    imageFile?: File | null;
    onRedactChange?: (rect: { x: number; y: number; w: number; h: number }) => void;
    onRedactBoxesChange?: (boxes: RedactRect[], selectedIndex: number) => void;
    onSelectedRedactIndexChange?: (index: number) => void;
    onImageReady?: (ready: boolean) => void;
    onImageError?: (hasError: boolean) => void;
    onDragChange?: (dragging: boolean) => void;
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
    redactBoxes,
    selectedRedactIndex = -1,
    imageFile = null,
    onRedactChange,
    onRedactBoxesChange,
    onSelectedRedactIndexChange,
    onImageReady,
    onImageError,
    onDragChange
  }: Props = $props();

  const CSS_W = 360;
  const CSS_H = 260;
  const WIREFRAME_W = 152;
  const WIREFRAME_H = 204;
  const FALLBACK_NATURAL_W = 400;
  const FALLBACK_NATURAL_H = 520;
  const MIN_REDACT_SIZE = 10;

  let showAfter = $state(true);
  let canvasEl: HTMLCanvasElement | null = $state(null);
  let loadedImage: HTMLImageElement | null = $state(null);
  let imageNaturalW = $state(0);
  let imageNaturalH = $state(0);
  let isDragging = $state(false);
  let dragStartX = $state(0);
  let dragStartY = $state(0);
  let dragCurrX = $state(0);
  let dragCurrY = $state(0);

  let dragImageRef: HTMLImageElement | null = null;

  $effect(() => {
    let cancelled = false;
    loadedImage = null;
    imageNaturalW = 0;
    imageNaturalH = 0;
    isDragging = false;
    activePointerId = null;
    dragImageRef = null;
    onImageReady?.(false);
    onImageError?.(false);

    const isImageFile =
      imageFile &&
      (imageFile.type === 'image/png' ||
        imageFile.type === 'image/jpeg' ||
        /\.(png|jpe?g)$/i.test(imageFile.name));
    if (!isImageFile) {
      return;
    }

    const url = URL.createObjectURL(imageFile);
    const img = new Image();
    img.onload = () => {
      if (cancelled) return;
      loadedImage = img;
      imageNaturalW = img.naturalWidth;
      imageNaturalH = img.naturalHeight;
      const valid = img.naturalWidth > 0 && img.naturalHeight > 0;
      onImageError?.(!valid);
      onImageReady?.(valid);
    };
    img.onerror = () => {
      if (cancelled) return;
      loadedImage = null;
      imageNaturalW = 0;
      imageNaturalH = 0;
      onImageError?.(true);
      onImageReady?.(false);
    };
    img.src = url;

    return () => {
      cancelled = true;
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

    const cssW = CSS_W;
    const cssH = CSS_H;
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
      const bounds = getRedactBounds();
      ctx.drawImage(loadedImage, bounds.dx, bounds.dy, bounds.drawW, bounds.drawH);

      if (showAfter) {
        const boxes = getEffectiveRedactBoxes();
        for (let i = 0; i < boxes.length; i++) {
          const b = boxes[i];
          const isSelected = redactBoxes ? i === selectedRedactIndex : true;
          drawRedactSelection(
            ctx,
            bounds.dx + b.x * bounds.scaleX,
            bounds.dy + b.y * bounds.scaleY,
            Math.max(0, b.w * bounds.scaleX),
            Math.max(0, b.h * bounds.scaleY),
            isSelected,
            false
          );
        }
        if (isDragging) {
          const dragRect = getNormalizedRect(dragStartX, dragStartY, dragCurrX, dragCurrY, bounds.maxW, bounds.maxH);
          drawRedactSelection(
            ctx,
            bounds.dx + dragRect.x * bounds.scaleX,
            bounds.dy + dragRect.y * bounds.scaleY,
            Math.max(0, dragRect.w * bounds.scaleX),
            Math.max(0, dragRect.h * bounds.scaleY),
            true,
            true
          );
        }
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
      const boxes = getEffectiveRedactBoxes();
      const scaleX = pageW / FALLBACK_NATURAL_W;
      const scaleY = pageH / FALLBACK_NATURAL_H;
      for (let i = 0; i < boxes.length; i++) {
        const b = boxes[i];
        const isSelected = redactBoxes ? i === selectedRedactIndex : true;
        const bx = -pageW / 2 + Math.min(pageW - 2, Math.max(0, b.x * scaleX));
        const by = -pageH / 2 + Math.min(pageH - 2, Math.max(0, b.y * scaleY));
        const bw = Math.min(pageW - (bx + pageW / 2), Math.max(0, b.w * scaleX));
        const bh = Math.min(pageH - (by + pageH / 2), Math.max(0, b.h * scaleY));
        drawRedactSelection(ctx, bx, by, bw, bh, isSelected, false);
      }
      if (isDragging) {
        const dragRect = getNormalizedRect(dragStartX, dragStartY, dragCurrX, dragCurrY, FALLBACK_NATURAL_W, FALLBACK_NATURAL_H);
        const bx = -pageW / 2 + Math.min(pageW - 2, Math.max(0, dragRect.x * scaleX));
        const by = -pageH / 2 + Math.min(pageH - 2, Math.max(0, dragRect.y * scaleY));
        const bw = Math.min(pageW - (bx + pageW / 2), Math.max(0, dragRect.w * scaleX));
        const bh = Math.min(pageH - (by + pageH / 2), Math.max(0, dragRect.h * scaleY));
        drawRedactSelection(ctx, bx, by, bw, bh, true, true);
      }
    }

    ctx.restore();
  }

  function getRedactBounds() {
    if (loadedImage && imageNaturalW > 0 && imageNaturalH > 0) {
      const pad = 16;
      const scale = Math.min((CSS_W - pad * 2) / imageNaturalW, (CSS_H - pad * 2) / imageNaturalH);
      const drawW = imageNaturalW * scale;
      const drawH = imageNaturalH * scale;
      return {
        dx: (CSS_W - drawW) / 2,
        dy: (CSS_H - drawH) / 2,
        drawW,
        drawH,
        scaleX: scale,
        scaleY: scale,
        maxW: imageNaturalW,
        maxH: imageNaturalH
      };
    }
    return {
      dx: (CSS_W - WIREFRAME_W) / 2,
      dy: (CSS_H - WIREFRAME_H) / 2,
      drawW: WIREFRAME_W,
      drawH: WIREFRAME_H,
      scaleX: WIREFRAME_W / FALLBACK_NATURAL_W,
      scaleY: WIREFRAME_H / FALLBACK_NATURAL_H,
      maxW: FALLBACK_NATURAL_W,
      maxH: FALLBACK_NATURAL_H
    };
  }

  function getNormalizedRect(x1: number, y1: number, x2: number, y2: number, maxW: number, maxH: number) {
    const x = Math.max(0, Math.min(x1, x2));
    const y = Math.max(0, Math.min(y1, y2));
    const right = Math.min(maxW, Math.max(x1, x2));
    const bottom = Math.min(maxH, Math.max(y1, y2));
    return {
      x,
      y,
      w: Math.max(0, right - x),
      h: Math.max(0, bottom - y)
    };
  }

  function getEffectiveRedactBoxes(): RedactRect[] {
    return redactBoxes ?? [{ x: redactX, y: redactY, w: redactW, h: redactH }];
  }

  function drawRedactSelection(
    ctx: CanvasRenderingContext2D,
    bx: number,
    by: number,
    bw: number,
    bh: number,
    selected = true,
    dragging = isDragging
  ) {
    ctx.save();
    ctx.fillStyle = dragging ? 'rgba(99, 102, 241, 0.22)' : 'rgba(0, 0, 0, 0.92)';
    ctx.fillRect(bx, by, bw, bh);

    ctx.strokeStyle = selected ? '#6366f1' : '#94a3b8';
    ctx.lineWidth = selected ? 1.5 : 1;
    ctx.setLineDash(selected ? [4, 3] : []);
    ctx.strokeRect(bx, by, bw, bh);
    ctx.setLineDash([]);

    if (!selected) {
      ctx.restore();
      return;
    }

    const handleSize = 5;
    const half = handleSize / 2;
    const corners = [
      [bx, by],
      [bx + bw, by],
      [bx, by + bh],
      [bx + bw, by + bh]
    ];
    ctx.fillStyle = '#6366f1';
    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 1;
    for (const [hx, hy] of corners) {
      ctx.fillRect(hx - half, hy - half, handleSize, handleSize);
      ctx.strokeRect(hx - half, hy - half, handleSize, handleSize);
    }
    ctx.restore();
  }

  function pointerToNaturalCoords(e: PointerEvent): { x: number; y: number } {
    if (!canvasEl) return { x: 0, y: 0 };
    const rect = canvasEl.getBoundingClientRect();
    if (rect.width === 0 || rect.height === 0) return { x: 0, y: 0 };
    const cssX = ((e.clientX - rect.left) / rect.width) * CSS_W;
    const cssY = ((e.clientY - rect.top) / rect.height) * CSS_H;
    const bounds = getRedactBounds();
    const nx = (cssX - bounds.dx) / bounds.scaleX;
    const ny = (cssY - bounds.dy) / bounds.scaleY;
    return {
      x: Math.max(0, Math.min(bounds.maxW, nx)),
      y: Math.max(0, Math.min(bounds.maxH, ny))
    };
  }

  let activePointerId: number | null = null;

  function handlePointerDown(e: PointerEvent) {
    if (mode !== 'redact' || !showAfter || !canvasEl || e.button !== 0 || isDragging) return;
    if (!loadedImage || imageNaturalW <= 0 || imageNaturalH <= 0) return;
    e.preventDefault();
    const pt = pointerToNaturalCoords(e);
    if (redactBoxes) {
      const hitIdx = hitTestRedactBox(redactBoxes, pt.x, pt.y);
      if (hitIdx >= 0) {
        onSelectedRedactIndexChange?.(hitIdx);
        canvasEl.focus();
        return;
      }
    }
    dragImageRef = loadedImage;
    canvasEl.setPointerCapture(e.pointerId);
    activePointerId = e.pointerId;
    isDragging = true;
    dragStartX = pt.x;
    dragStartY = pt.y;
    dragCurrX = pt.x;
    dragCurrY = pt.y;
  }

  function handlePointerMove(e: PointerEvent) {
    if (!isDragging || e.pointerId !== activePointerId) return;
    if (!loadedImage || loadedImage !== dragImageRef || imageNaturalW <= 0 || imageNaturalH <= 0) {
      isDragging = false;
      activePointerId = null;
      dragImageRef = null;
      return;
    }
    const pt = pointerToNaturalCoords(e);
    dragCurrX = pt.x;
    dragCurrY = pt.y;
  }

  function handlePointerUp(e: PointerEvent) {
    if (!isDragging || e.pointerId !== activePointerId) return;
    if (canvasEl?.hasPointerCapture(e.pointerId)) {
      canvasEl.releasePointerCapture(e.pointerId);
    }
    const sameImage = loadedImage !== null && loadedImage === dragImageRef && imageNaturalW > 0 && imageNaturalH > 0;
    isDragging = false;
    activePointerId = null;
    dragImageRef = null;
    if (!sameImage) return;
    const pt = pointerToNaturalCoords(e);
    const bounds = getRedactBounds();
    const rect = getNormalizedRect(dragStartX, dragStartY, pt.x, pt.y, bounds.maxW, bounds.maxH);
    if (rect.w >= MIN_REDACT_SIZE && rect.h >= MIN_REDACT_SIZE) {
      if (redactBoxes) {
        const next = addRedactBox(redactBoxes, rect, MIN_REDACT_SIZE);
        if (next.selectedIndex >= 0) {
          onRedactBoxesChange?.(next.boxes, next.selectedIndex);
        }
      } else {
        onRedactChange?.(rect);
      }
    }
  }

  function handlePointerCancel(e: PointerEvent) {
    if (!isDragging || e.pointerId !== activePointerId) return;
    if (canvasEl?.hasPointerCapture(e.pointerId)) {
      canvasEl.releasePointerCapture(e.pointerId);
    }
    isDragging = false;
    activePointerId = null;
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (mode !== 'redact' || !showAfter || !redactBoxes) return;
    if (selectedRedactIndex < 0 || selectedRedactIndex >= redactBoxes.length) return;
    if (e.key === 'Delete' || e.key === 'Backspace') {
      e.preventDefault();
      const next = deleteRedactBox(redactBoxes, selectedRedactIndex);
      onRedactBoxesChange?.(next.boxes, next.selectedIndex);
    }
  }

  function handleDeleteSelected() {
    if (!redactBoxes || selectedRedactIndex < 0 || selectedRedactIndex >= redactBoxes.length) return;
    const next = deleteRedactBox(redactBoxes, selectedRedactIndex);
    onRedactBoxesChange?.(next.boxes, next.selectedIndex);
  }

  $effect(() => {
    $effect(() => {
      onDragChange?.(isDragging);
    });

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
    void redactBoxes;
    void selectedRedactIndex;
    void showAfter;
    void loadedImage;
    void imageNaturalW;
    void imageNaturalH;
    void isDragging;
    void dragStartX;
    void dragStartY;
    void dragCurrX;
    void dragCurrY;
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
      class:redact-interactive={mode === 'redact' && showAfter}
      tabindex={mode === 'redact' && showAfter ? 0 : undefined}
      aria-label={`Visual preview for ${mode} (${showAfter ? 'After' : 'Before'})`}
      onpointerdown={handlePointerDown}
      onpointermove={handlePointerMove}
      onpointerup={handlePointerUp}
      onpointercancel={handlePointerCancel}
      onkeydown={handleKeyDown}
    ></canvas>
    {#if mode === 'redact' && showAfter}
      <div class="redact-controls-row">
        <p class="preview-hint">
          Drag to add redaction box • Click box to select • Delete/Backspace to remove
          {#if redactBoxes}
            ({redactBoxes.length} {redactBoxes.length === 1 ? 'box' : 'boxes'})
          {/if}
        </p>
        {#if redactBoxes && selectedRedactIndex >= 0 && selectedRedactIndex < redactBoxes.length}
          <button type="button" class="delete-box-btn" onclick={handleDeleteSelected}>
            Delete Selected
          </button>
        {/if}
      </div>
    {/if}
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
    flex-direction: column;
    justify-content: center;
    align-items: center;
    gap: 0.4rem;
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

  .preview-canvas.redact-interactive {
    cursor: crosshair;
    touch-action: none;
  }

  .preview-hint {
    margin: 0;
    font-size: 0.72rem;
    color: var(--text-secondary, #94a3b8);
  }
</style>
