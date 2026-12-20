// What the home surface picks out of the data the window already has (B1).
//
// The surface itself is DOM in `main.ts`; the two choices worth holding still
// are which recent seforim to show and which daily learning rows exist.

import type { Card, Limud, Luach } from "./api.ts";

/** Recent seforim, once each, newest first, capped for the home cards. */
export function homeRecent(cards: readonly Card[], limit = 5): Card[] {
  const seen = new Set<string>();
  const out: Card[] = [];
  for (const card of cards) {
    if (seen.has(card.slug)) continue;
    seen.add(card.slug);
    if (out.length >= Math.max(0, limit)) break;
    out.push(card);
    if (out.length >= limit) break;
  }
  return out;
}

/** Today's tracks from the luach, without inventing any when it has none. */
export function homeLearning(luach: Luach | null): Limud[] {
  return luach ? luach.today.slice(0, 3) : [];
}
