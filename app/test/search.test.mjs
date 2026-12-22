// What the search panel keeps between questions.
//
// Ordering and grouping moved into Rust (`girsa_app::results`, tested there):
// what is left in the window's search module and answerable without a browser
// is the recent-questions list, which is storage shape and not a decision about
// the answer.

import { check } from "./harness.mjs";
import { parseRecent, rememberQuery } from "../.tmp-test/search.mjs";

export function run() {
  check("a recent search goes to the front once", rememberQuery(["שבת", "ברכות"], "שבת"), ["שבת", "ברכות"]);
  check("a new recent search is added", rememberQuery(["שבת"], "  ברכות  "), ["ברכות", "שבת"]);
  check("an empty search is not remembered", rememberQuery(["שבת"], "  "), ["שבת"]);
  check("the recent list is capped", rememberQuery(["a", "b", "c"], "d", 2), ["d", "a"]);
  check("recent storage ignores malformed data", parseRecent("not json"), []);
  check("recent storage drops non-strings and duplicates", parseRecent('["a","a",2," b ",""]'), ["a", "b"]);
}
