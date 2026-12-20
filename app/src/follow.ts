// Which column a pane's scroll follows (#105).
//
// The toolbar used to carry a blind button that grabbed whichever pane the
// layout happened to list first. A three-way split has no "first" that means
// anything to a reader, and there was no way to say *follow nobody* except by
// undoing the one link the button had made. The picker is named after the
// choice — **Follow which column** — and lists every column beside this one,
// plus **Own scroll** for none.

import { fill, say } from "./say.ts";

/** One option in the follow-column picker. */
export interface FollowOption {
  value: string;
  label: string;
}

/**
 * The options a follow-column picker offers.
 *
 * `own` is the *follow none* answer, always first, so a reader can undo a link
 * without hunting among names. `others` are the other panes of the tab, in
 * layout order.
 */
export function followOptions(
  others: readonly { id: number; title: string }[],
): FollowOption[] {
  return [
    { value: "", label: say("unlinkScroll") },
    ...others.map((other) => ({
      value: String(other.id),
      label: fill("followPane", { title: other.title || String(other.id) }),
    })),
  ];
}

/** The current value for a pane: its followed pane id, or empty for own scroll. */
export function followValue(follows: number | undefined | null): string {
  return follows === undefined || follows === null ? "" : String(follows);
}
