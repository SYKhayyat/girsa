// The badge a proof state wears (I1).
//
// The counting is Rust's (`girsa_app::proof`), and the words are `say.ts`'s;
// this is the one place that turns the counts into the short mark a shelf or a
// scan header can show. A single `✓` does not mean *this page* — it means every
// page of the book has at least level 1, and two ticks means every page was read
// against the image. Hover text says which claim is being made.

import type { ProofBook } from "./api.ts";
import { fill, say } from "./say.ts";

/** The short mark: ✓✓, ✓, a percentage, or a dash. */
export function proofBadge(book: ProofBook): string {
  if (book.pages === 0 || book.proofed === 0) return "—";
  if (book.read === book.pages) return "✓✓";
  if (book.proofed === book.pages) return "✓";
  return `${book.percent}%`;
}

/** What the badge claims, in a sentence for a title or a book page. */
export function proofSaid(book: ProofBook): string {
  if (book.pages === 0 || book.proofed === 0) return say("proofNone");
  if (book.read === book.pages) return say("proofRead");
  if (book.proofed === book.pages) return say("proofChecked");
  return fill("proofPages", {
    proofed: book.proofed,
    pages: book.pages,
    percent: book.percent,
  });
}

/** The badge as it is put on screen: mark, plus the hover explanation. */
export function proofMarks(book: ProofBook): { mark: string; title: string } {
  return {
    mark: proofBadge(book),
    title: fill("proofBadgeTitle", { said: proofSaid(book) }),
  };
}
