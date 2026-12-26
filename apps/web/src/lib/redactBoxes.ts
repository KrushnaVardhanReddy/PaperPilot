export interface RedactRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface WasmRedactRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * Returns the index of the topmost redaction box containing `(ptX, ptY)`, or `-1` if none.
 */
export function hitTestRedactBox(boxes: RedactRect[], ptX: number, ptY: number): number {
  for (let i = boxes.length - 1; i >= 0; i--) {
    const b = boxes[i];
    if (ptX >= b.x && ptX <= b.x + b.w && ptY >= b.y && ptY <= b.y + b.h) {
      return i;
    }
  }
  return -1;
}

/**
 * Appends a new redaction box if it meets `minSize` in both dimensions.
 */
export function addRedactBox(
  boxes: RedactRect[],
  rect: RedactRect,
  minSize = 10
): { boxes: RedactRect[]; selectedIndex: number } {
  if (rect.w < minSize || rect.h < minSize) {
    return { boxes, selectedIndex: -1 };
  }
  const next = [...boxes, rect];
  return { boxes: next, selectedIndex: next.length - 1 };
}

/**
 * Immutably updates the redaction box at `index`.
 */
export function updateRedactBox(
  boxes: RedactRect[],
  index: number,
  patch: Partial<RedactRect>
): RedactRect[] {
  if (index < 0 || index >= boxes.length) return boxes;
  return boxes.map((box, i) => (i === index ? { ...box, ...patch } : box));
}

/**
 * Removes the redaction box at `index` and returns the next valid `selectedIndex`.
 */
export function deleteRedactBox(
  boxes: RedactRect[],
  index: number
): { boxes: RedactRect[]; selectedIndex: number } {
  if (index < 0 || index >= boxes.length) {
    return { boxes, selectedIndex: boxes.length > 0 ? Math.min(index, boxes.length - 1) : -1 };
  }
  const next = boxes.filter((_, i) => i !== index);
  const selectedIndex = next.length === 0 ? -1 : Math.min(index, next.length - 1);
  return { boxes: next, selectedIndex };
}

/**
 * Converts UI `RedactRect[]` into the `{ x, y, width, height }[]` payload expected by `wasmPdfClient.img_redact`.
 */
export function toWasmRedactRects(boxes: RedactRect[]): WasmRedactRect[] {
  return boxes.map((b) => ({
    x: Math.round(b.x),
    y: Math.round(b.y),
    width: Math.max(1, Math.round(b.w)),
    height: Math.max(1, Math.round(b.h))
  }));
}
