// Turning a page's OCR word boxes into the plain text a reader can copy.
//
// The boxes are in reading order from the engine; the only layout fact the text
// still needs is where one line ends, which their vertical position carries.
// A line break is decided by the top edge moving more than a small fraction of
// the page — enough to survive the tiny skew between boxes on one line, small
// enough to catch the gap between lines.

import type { WordBox } from "./api.ts";

/** Vertical drift, as a fraction of the page, that still belongs to one line. */
export const LINE_GAP = 0.012;

/** The words of one page, one line per line, spaces between words. */
export function pageText(words: readonly WordBox[]): string {
  let out = "";
  let top: number | null = null;
  for (const word of words) {
    const text = word.text.trim();
    if (!text) continue;
    if (out !== "") {
      out += top !== null && Math.abs(word.top - top) <= LINE_GAP ? " " : "\n";
    }
    out += text;
    top = word.top;
  }
  return out.trim();
}
