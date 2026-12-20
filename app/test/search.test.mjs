// The one decision the search panel makes when saving results as a folder (F5).
//
// The folder is a list of seforim, not of hits: three lines from one sefer are
// one member of the study set, and the order is the order they answered in.

import { check } from "./harness.mjs";
import { hitWorks } from "../.tmp-test/search.mjs";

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
}
