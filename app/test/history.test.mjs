import { check, ok, notOk } from "./harness.mjs";
import { Backs, sameReturn } from "../.tmp-test/history.mjs";

const point = (at, extra = {}) => ({
  tab: 0,
  pane: 4,
  slug: "bavli/berakhot",
  at,
  linksOpen: true,
  linksAt: at,
  ...extra,
});

export function run() {
  const backs = new Backs();
  notOk("a fresh tab has nowhere to go back to", backs.peek(0));
  check("and popping it is null, not an error", backs.pop(0), null);

  const first = point("girsa:x/1#1");
  const second = point("girsa:x/2#2");
  backs.push(0, first);
  backs.push(0, second);
  check("back returns the newest point first", backs.pop(0), second);
  check("and then the one before it", backs.pop(0), first);
  check("until the stack is empty", backs.depth(0), 0);

  backs.push(0, first);
  backs.push(1, second);
  check("tabs keep separate stacks", backs.peek(0), first);
  check("so going back in tab 1 does not touch tab 0", backs.pop(1), second);
  check("and tab 0 still has its own point", backs.pop(0), first);

  backs.push(0, first);
  backs.push(0, { ...first });
  check("the same point twice does not make a second back press", backs.depth(0), 1);
  backs.push(0, { ...first, at: "girsa:x/2#2", linksAt: "girsa:x/2#2" });
  check("a different passage is a different point", backs.depth(0), 2);

  const capped = new Backs(2);
  capped.push(0, point("1"));
  capped.push(0, point("2"));
  capped.push(0, point("3"));
  check("a deep chain keeps the most recent points", capped.depth(0), 2);
  check("and the oldest falls off the bottom", capped.pop(0).at, "3");
  check("then the next oldest of the kept pair", capped.pop(0).at, "2");

  ok("two identical points compare equal", sameReturn(first, { ...first }));
  notOk(
    "a different links panel is a different point",
    sameReturn(first, { ...first, linksOpen: false }),
  );
}
