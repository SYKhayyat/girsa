// The reading ruler (C8): a movable horizontal band that dims everything
// except the line the reader is on.
//
// It is a comfort of the room, not a fact about the sefer, so it is persisted
// with the look settings in the personal session and not with a book. The
// overlay itself has no state beyond the pointer: the stylesheet owns the
// colour and the band, this only keeps the band under the pointer.

let band: HTMLElement | null = null;

function height(): number {
  return Math.max(36, Math.min(96, window.innerHeight * 0.09));
}

function put(y: number): void {
  if (!band) return;
  const h = height();
  const top = Math.max(0, Math.min(window.innerHeight - h, y - h / 2));
  band.style.height = `${h}px`;
  band.style.top = `${top}px`;
}

function follow(event: PointerEvent): void {
  put(event.clientY);
}

/**
 * Show or hide the ruler. Idempotent, because `applyLook` calls it on every
 * reload and the window's own toggle calls it without rebuilding the panes.
 */
export function applyRuler(on: boolean): void {
  if (!on) {
    if (!band) return;
    document.removeEventListener("pointermove", follow);
    band.remove();
    band = null;
    return;
  }
  if (!band) {
    band = document.createElement("div");
    band.className = "reading-ruler";
    band.setAttribute("aria-hidden", "true");
    document.body.append(band);
    document.addEventListener("pointermove", follow, { passive: true });
  }
  put(window.innerHeight * 0.35);
}
