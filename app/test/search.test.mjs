// The one decision the search panel makes when saving results as a folder (F5).
//
// The folder is a list of seforim, not of hits: three lines from one sefer are
// one member of the study set, and the order is the order they answered in.

import { check } from "./harness.mjs";
import { answerRows, bestFormFirst, bestFormRank, groupByWork, hitWorks, parseRecent, rememberQuery } from "../.tmp-test/search.mjs";

export function run() {
  const hit = (work, title) => ({ work, title, id: `${work}#1` });
  const found = [
    hit("rashi", "רש״י"),
    hit("tosafot", "תוספות"),
    hit("rashi", "רש״י"),
    hit("rambam", "רמב״ם"),
  ];
  const works = hitWorks(found);
  check("save results keeps one row per sefer", works.length, 3);
  check("and keeps the title and order the results had", works.map((w) => [w.work, w.title]), [
    ["rashi", "רש״י"],
    ["tosafot", "תוספות"],
    ["rambam", "רמב״ם"],
  ]);
  check("no hits is no works", hitWorks([]).length, 0);

  const groups = groupByWork(found);
  check("grouping by sefer keeps first-appearance order", groups.map((g) => g.work), [
    "rashi",
    "tosafot",
    "rambam",
  ]);
  check("and puts every hit of one sefer in its own group", groups.map((g) => g.hits.length), [2, 1, 1]);
  check("a sefer's title travels with its group", groups[0].title, "רש״י");
  check("no hits makes no groups", groupByWork([]).length, 0);

  check("a recent search goes to the front once", rememberQuery(["שבת", "ברכות"], "שבת"), ["שבת", "ברכות"]);
  check("a new recent search is added", rememberQuery(["שבת"], "  ברכות  "), ["ברכות", "שבת"]);
  check("an empty search is not remembered", rememberQuery(["שבת"], "  "), ["שבת"]);
  check("the recent list is capped", rememberQuery(["a", "b", "c"], "d", 2), ["d", "a"]);
  check("recent storage ignores malformed data", parseRecent("not json"), []);
  check("recent storage drops non-strings and duplicates", parseRecent('["a","a",2," b ",""]'), ["a", "b"]);

  const form = (id, fields) => ({ id, work: "w", title: "w", page: null, by: null, guessed: false, ...fields });
  const typeset = form("typeset", {});
  const text = form("text", { by: "embedded" });
  const ocrText = form("ocr-text", { by: "tesseract", guessed: true });
  const scan = form("scan", { page: 3, by: "tesseract", guessed: true });
  check("typeset ranks before text, OCR text and scans", [scan, ocrText, text, typeset].map(bestFormRank), [3, 2, 1, 0]);
  check(
    "best form first puts the best reading surface first and keeps within-kind order",
    bestFormFirst([scan, text, ocrText, typeset, form("typeset-2", {})]).map((h) => h.id),
    ["typeset", "typeset-2", "text", "ocr-text", "scan"],
  );
  check("one kind keeps the engine order", bestFormFirst([text, form("text-2", { by: "embedded" })]).map((h) => h.id), ["text", "text-2"]);

  // A zero answer replaces the previous list rather than leaving its rows up.
  check("a zero answer draws no rows", answerRows({ total: 0, hits: [text] }), []);
  check("an answer with rows draws them", answerRows({ total: 1, hits: [text] }), [text]);
  check("an empty answer is empty", answerRows({ total: 0, hits: [] }), []);
}
