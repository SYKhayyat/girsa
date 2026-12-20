// The one decision the search panel makes when saving results as a folder (F5).
//
// The folder is a list of seforim, not of hits: three lines from one sefer are
// one member of the study set, and the order is the order they answered in.

import { check } from "./harness.mjs";
import { groupByWork, hitWorks } from "../.tmp-test/search.mjs";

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
}
