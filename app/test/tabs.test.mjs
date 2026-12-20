// The tab strip's two verbs that are not about one tab: the overflow menu
// threshold and the order in which "close others" has to be sent to the shell.

import { check, ok } from "./harness.mjs";
import { closeOthersOrder, overflowing, TAB_OVERFLOW } from "../.tmp-test/tabs.mjs";

export async function run() {
  ok("the tab menu waits until the strip has outgrown a scan", overflowing(TAB_OVERFLOW + 1));
  ok("a strip within the limit needs no menu", !overflowing(TAB_OVERFLOW));
  ok("a caller can set its own limit", !overflowing(8, 8) && overflowing(3, 2));

  check(
    "close others goes from the end so original indices stay valid",
    closeOthersOrder(4, 1),
    [3, 2, 0],
  );
  check("closing others around the first tab", closeOthersOrder(3, 0), [2, 1]);
  check("closing others around the last tab", closeOthersOrder(3, 2), [1, 0]);

  check("close others declines a single tab", closeOthersOrder(1, 0), []);
  check("close others declines an impossible active index", closeOthersOrder(3, 3), []);
  check("close others declines a negative active index", closeOthersOrder(3, -1), []);
  check("close others declines a fractional active index", closeOthersOrder(3, 1.5), []);
}
