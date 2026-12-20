// The proof badge a scan carries (I1) — the short mark and what it claims.

import { check } from "./harness.mjs";
import { proofBadge, proofSaid, proofMarks } from "../.tmp-test/proof.mjs";

export function run() {
  check("an unproofed scan has a dash", proofBadge({ pages: 4, checked: 0, read: 0, proofed: 0, percent: 0 }), "—");
  check("part of a scan shows its percentage", proofBadge({ pages: 4, checked: 2, read: 0, proofed: 2, percent: 50 }), "50%");
  check("a fully checked scan gets one tick", proofBadge({ pages: 4, checked: 4, read: 0, proofed: 4, percent: 100 }), "✓");
  check("a fully read scan gets two ticks", proofBadge({ pages: 4, checked: 4, read: 4, proofed: 4, percent: 100 }), "✓✓");
  check("a read scan outranks a checked one", proofBadge({ pages: 2, checked: 2, read: 1, proofed: 2, percent: 100 }), "✓");
  const partial = { pages: 4, checked: 2, read: 1, proofed: 2, percent: 50 };
  check("the hover title explains the badge", proofMarks(partial).title.includes("%"), true);
  check("the said sentence names the count", proofSaid(partial).includes("2"), true);
}
