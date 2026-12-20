import { check } from "./harness.mjs";
import { reportPassage, reportText, REPORT_PASSAGE } from "../.tmp-test/report.mjs";

export function run() {
  const full = reportText({
    sefer: "ברכות",
    slug: "bavli/berakhot",
    place: "2a:1",
    selected: "אמר רבי",
    passage: "אמר רבי חנינא",
    trouble: "will-not-open: broken",
    window: "test",
    when: "2026-12-19T00:00:00.000Z",
  });
  for (const part of [
    "ברכות",
    "bavli/berakhot",
    "2a:1",
    "אמר רבי",
    "אמר רבי חנינא",
    "will-not-open: broken",
    "2026-12-19T00:00:00.000Z",
  ]) {
    check(`the report carries ${part}`, full.includes(part), true);
  }
  const bare = reportText({ sefer: "ברכות", slug: "bavli/berakhot", place: "2a:1" });
  check("empty optional facts are omitted", bare.includes("Passage:"), false);
  check("a short passage is kept", reportPassage("  שלום  "), "שלום");
  const long = "א".repeat(REPORT_PASSAGE + 50);
  check("a long passage is capped", reportPassage(long).length, REPORT_PASSAGE + 1);
  check("the cap ends in a visible mark", reportPassage(long).endsWith("…"), true);
}
