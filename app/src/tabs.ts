// Tab verbs that are about the *strip* rather than any one pane: closing the
// others and finding a tab once the strip is too long to scan.

/** Above this many tabs the strip also gets an "all open books" menu. */
export const TAB_OVERFLOW = 8;

/** Whether the strip has outgrown a quick scan and needs the menu. */
export function overflowing(count: number, limit = TAB_OVERFLOW): boolean {
  return count > limit;
}

/**
 * The index order in which *close others* should be sent to the shell.
 *
 * Highest first: removing a tab at a lower index would shift every later one,
 * so closing down from the end keeps each original index valid until its turn,
 * and the active tab — which the caller skips — never moves while we work.
 */
export function closeOthersOrder(count: number, active: number): number[] {
  if (!Number.isInteger(count) || count < 2) return [];
  if (!Number.isInteger(active) || active < 0 || active >= count) return [];
  return Array.from({ length: count }, (_, index) => index)
    .filter((index) => index !== active)
    .sort((a, b) => b - a);
}
