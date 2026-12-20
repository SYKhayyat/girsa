import { check } from "./harness.mjs";
import { pageText } from "../.tmp-test/scantext.mjs";

const box = (text, top, left = 0) => ({
  text,
  top,
  bottom: top + 0.02,
  left,
  right: left + 0.1,
  confidence: 1,
});

export function run() {
  check("one line joins its words with spaces", pageText([box("ברכות", 0.1), box("כג", 0.101)]), "ברכות כג");
  check("a new line starts where the boxes drop", pageText([box("ברכות", 0.1), box("כג", 0.2)]), "ברכות\nכג");
  check("empty words and empty pages produce no stray spaces", pageText([box("", 0.1), box("  ", 0.1)]), "");
  check("an unread page has no text", pageText([]), "");
  check(
    "a small skew on one line is still one line",
    pageText([box("א", 0.1), box("ב", 0.108), box("ג", 0.103)]),
    "א ב ג",
  );
}
