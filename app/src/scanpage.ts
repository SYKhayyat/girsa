// How wide a scan page is rendered, and the shape it will take while it loads.
//
// A page is a photograph: rendering it at a new pixel width for every window
// resize is wasted work, and drawing it without knowing its aspect ratio moves
// everything under it when the canvas finally sizes itself. Both answers are
// small enough to lift out of the view and test without a canvas.

/** Device-pixel steps the render width is rounded up to. */
export const WIDTH_STEP = 128;
/** Below this a page is too soft to read; above it the canvas costs too much. */
export const MIN_RENDER_WIDTH = 640;
export const MAX_RENDER_WIDTH = 3200;

/** A DPR-aware render width that changes only in steps, never per pixel. */
export function quantizedWidth(cssWidth: number, dpr = 1): number {
  const pixels = (Number.isFinite(cssWidth) ? Math.max(0, cssWidth) : 0) *
    (Number.isFinite(dpr) ? Math.max(1, dpr) : 1);
  const stepped = Math.ceil(pixels / WIDTH_STEP) * WIDTH_STEP;
  return Math.max(MIN_RENDER_WIDTH, Math.min(MAX_RENDER_WIDTH, stepped));
}

/** Width over height, the one number a canvas needs before its page loads. */
export function aspectRatio(width: number, height: number): number {
  if (!Number.isFinite(width) || !Number.isFinite(height) || width <= 0 || height <= 0) return 1;
  return width / height;
}

/** The pages a spread shows: the current one, and the next where there is one. */
export function spreadPair(page: number, pages: number, spread: boolean): number[] {
  if (!spread) return [page];
  return page + 1 <= pages ? [page, page + 1] : [page];
}
