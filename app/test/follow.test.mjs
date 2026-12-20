// The follow-column picker's two answers (#105): follow exactly one column,
// or follow none. Pure arithmetic, no browser.

import { check } from "./harness.mjs";
import { followOptions, followValue } from "../.tmp-test/follow.mjs";

export function run() {
  const others = [
    { id: 7, title: "רש״י על ברכות" },
    { id: 9, title: "תוספות על ברכות" },
  ];
  const options = followOptions(others);
  check("none of the columns is offered first, as own scroll", options[0].value, "");
  check("and every column beside it is named", options.slice(1).map((o) => o.value), ["7", "9"]);
  check("each option says which column it follows", options[1].label.includes("רש״י על ברכות"), true);
  check("a pane following nobody selects own scroll", followValue(undefined), "");
  check("a pane following one selects exactly that pane", followValue(9), "9");
  check("following the first pane is not confused with following nobody", followValue(0), "0");
}
