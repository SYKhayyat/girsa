// One column of reading.
//
// A pane holds a sefer, renders a window of it, and reports where the reader
// is. It does not decide where anything goes — it is told, by `main.ts`, which
// asks Rust.

import { api } from "./api.ts";
import type { FixMark, Line, MarkRow, PaneId, Place, Relation, Run, Said, Text } from "./api.ts";
import { glyph, toolStrip } from "./controls.ts";
import { everywhereSaid, marking, type Marking, type Nothing } from "./mefarshim.ts";
import { alsoCalled, sefer } from "./names.ts";
import { fill, say } from "./say.ts";

/** How many lines are put on the page at once, and how many more at an edge. */
const WINDOW = 400;
const STEP = 300;

/**
 * The most lines the document holds at once — the window, plus room to reach
 * an edge twice before anything comes off the other end.
 *
 * > *"Mishnah Berurah, 17,418 segments, scrolled to its end: 400 lines in the
 * > document on opening, 17,418 after 240 jumps. `extend()` appends and
 * > prepends and nothing ever removes a line."*
 *
 * The ceiling has to clear `WINDOW + STEP`, or an extend would trim into the
 * lines it had just drawn; past that the number is a trade between how far a
 * reader can turn back without a round trip and how much page the browser is
 * laying out. Two steps of slack is a thousand lines either side of where they
 * are standing, which is more than anybody reads back through in one motion.
 */
const KEEP = WINDOW + 2 * STEP;

/** How often a scroll updates the address label and moves the followers. */
const REPORT_EVERY = 80;
/** …and how long after the last line to report the one they stopped on. */
const REPORT_SETTLE = 120;

/**
 * Which navigation request is newest.
 *
 * A pane opens at a remembered place and a table of contents click asks for
 * another before the first lookup has answered. Without a ticket the slower
 * answer drew the old place last, so the click looked dead. Each request takes
 * a ticket and drops its answer if a newer one has begun; `pane.test.mjs`
 * pins the rule without a browser.
 */
export class Navigation {
  private ticket = 0;

  /** Take a ticket for a new destination. */
  begin(): number {
    this.ticket += 1;
    return this.ticket;
  }

  /** Whether this request is still the newest one. */
  current(ticket: number): boolean {
    return ticket === this.ticket;
  }
}

/** A stretch of the sefer, as indices into `lines`. */
export interface Drawn {
  from: number;
  to: number;
}

/**
 * Which lines should be on the page after the reader reaches an edge.
 *
 * **Both ends move.** The old rule moved one: `to` forward at the bottom,
 * `from` back at the top, and the far end stayed where it was from the moment
 * the sefer opened. That is a window in the sense that it starts small, and not
 * in the sense that it stays that way — a reader working through Mishnah
 * Berurah front to back finished holding all 17,418 lines, and every `paint()`
 * on the way there walked every line drawn so far.
 *
 * So growing one end pulls the other in behind it, and the arithmetic is here
 * rather than in the method that appends because *how big does this get* is a
 * question with an answer, and the answer should be checkable without a
 * browser. `pane.test.mjs` runs this two hundred and forty times over the real
 * number from the audit and asserts the span stops growing.
 *
 * `Math.max`/`Math.min` against the near end and not a plain subtraction: a
 * sefer shorter than the ceiling is never trimmed at all, and neither is a
 * window that has not yet grown to it.
 */
export function grown(have: Drawn, where: "up" | "down", total: number): Drawn {
  if (where === "down") {
    const to = Math.min(total, have.to + STEP);
    return { from: Math.max(have.from, to - KEEP), to };
  }
  const from = Math.max(0, have.from - STEP);
  return { from, to: Math.min(have.to, from + KEEP) };
}

/**
 * The lines an extend actually **adds** — the only ones it has to paint.
 *
 * An extend moves one end out by `STEP` and, once the window is full, pulls the
 * other end in behind it. So of the thousand lines a full window holds, three
 * hundred are new and seven hundred were already on the page carrying their
 * highlights, their mefarshim class and their hover — all of which
 * `paint()` redid for the whole window on every edge the reader reached. That
 * is the cost the audit's finding 22 named and `grown` only bounded: `grown`
 * says the page stops growing, and this says the work of adding to it is
 * proportional to what was added rather than to what is held.
 *
 * A function rather than a pair of inline `[this.to, want.to]` / `[want.from,
 * this.from]` so that *how many lines does one edge cost* is a question with an
 * answer that can be checked without a browser — `pane.test.mjs` runs it over
 * the real 17,418-segment sefer and holds the total against the old whole-window
 * walk.
 */
export function added(have: Drawn, want: Drawn): Drawn {
  if (want.from < have.from) return { from: want.from, to: have.from };
  return { from: have.to, to: want.to };
}

/** Which heading a line carries, and the key a fold is remembered under. */
export function headingKey(line: Pick<Line, "id" | "above" | "kind"> | undefined): string {
  if (!line) return "";
  // A `kind: "heading"` row is the heading itself even when `above` also
  // names its section (the renderer draws both). A body line carrying a
  // hoisted heading is keyed by that heading text, not by a shifting id.
  if (line.kind === "heading") return line.above ? `above:${line.above}` : `line:${line.id}`;
  if (line.above) return `above:${line.above}`;
  return "";
}

/** One row a window should draw after headings are folded. */
export interface FoldRow {
  /** Index into the pane's `lines`. */
  index: number;
  /** Draw the containing heading above this line. */
  above: boolean;
  /** Draw the line itself (a heading stays visible when its body is folded). */
  row: boolean;
  /** The heading key, where this row is a heading or carries one. */
  key: string;
  /** Whether that heading is currently folded. */
  folded: boolean;
}

/**
 * Which rows of a loaded stretch are on the page, with folded headings hidden.
 *
 * The rule is org-mode's: a heading stays, and the lines under it go away until
 * the next heading. For a line whose heading is in `above` (the perek or siman
 * Rust hoisted out of the margin) the heading element stays and the line that
 * owns it starts the hidden body; a `kind: "heading"` line stays itself.
 *
 * Like `grown` and `added`, this is a pure question about a window rather than
 * a DOM walk, because *what does folding hide* and *does folding survive a
 * seam* are answerable without a browser — `pane.test.mjs` pins both.
 */
export function foldedRows(
  lines: readonly (Line | undefined)[],
  from: number,
  to: number,
  collapsed: ReadonlySet<string>,
): FoldRow[] {
  let said = "";
  for (let i = from; i >= 0; i -= 1) {
    const held = lines[i]?.above;
    if (held) {
      said = i === from ? "" : held;
      break;
    }
  }
  let active: string | null = null;
  for (let i = from - 1; i >= 0; i -= 1) {
    const line = lines[i];
    if (!line) continue;
    const key = headingKey(line);
    if (!key) continue;
    active = collapsed.has(key) ? key : null;
    break;
  }
  const out: FoldRow[] = [];
  for (let i = from; i < to; i += 1) {
    const line = lines[i];
    if (!line) continue;
    const hasAbove = !!line.above && line.above !== said;
    if (hasAbove) said = line.above ?? "";
    const heading = line.kind === "heading";
    if (hasAbove && !heading) {
      const key = headingKey(line);
      const folded = collapsed.has(key);
      active = folded ? key : null;
      out.push({ index: i, above: true, row: !folded, key, folded });
      continue;
    }
    if (heading) {
      const key = headingKey(line);
      const folded = collapsed.has(key);
      active = folded ? key : null;
      out.push({ index: i, above: false, row: true, key, folded });
      continue;
    }
    if (active !== null) continue;
    out.push({ index: i, above: false, row: true, key: "", folded: false });
  }
  return out;
}

/** One drawn line's place in the scroll content, measured once per DOM change. */
export interface RowSpan {
  id: string;
  address: string;
  /** From the top of the scroll content, in pixels. */
  top: number;
  /** Its bottom edge; sorted ascending across the drawn rows. */
  bottom: number;
}

/**
 * The first drawn row whose bottom edge is below `target`.
 *
 * A binary search over measured bottoms rather than a walk of the children:
 * *which line am I standing on* is asked on every scroll frame, and the old
 * version read `getBoundingClientRect()` on a probe per step, which with a
 * header mutation in the same frame forced a synchronous layout of the whole
 * page on every frame the reader moved. The positions are measured when the
 * DOM changes instead; this is the only rule applied during a scroll.
 */
export function topRowAt(rows: readonly { bottom: number }[], target: number): number {
  let low = 0;
  let high = rows.length;
  let answer = -1;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (rows[middle]!.bottom > target) {
      answer = middle;
      high = middle;
    } else {
      low = middle + 1;
    }
  }
  return answer;
}

/**
 * The reader's highlights, grouped by the line they are on.
 *
 * `paint()` has to answer *what is on this line* for every row it repaints, and
 * it answered it by looking each of the sefer's marks up with a
 * `querySelector` — so painting one line cost a walk of every highlight the
 * reader had ever made, and a reader with two hundred of them paid that on
 * every edge they scrolled to. Grouped once, when the set changes, the question
 * is a lookup and the work is proportional to the marks on the lines being
 * painted.
 *
 * Exported for the same reason `grown` is: *how many lines does painting a
 * highlight ask about* should be answerable without a browser.
 */
export function byLine(marks: readonly MarkRow[]): Map<string, MarkRow[]> {
  const grouped = new Map<string, MarkRow[]>();
  for (const mark of marks) {
    const here = grouped.get(mark.at);
    if (here) here.push(mark);
    else grouped.set(mark.at, [mark]);
  }
  return grouped;
}

/**
 * One line's words, cut where a match is and left whole where none is.
 *
 * > *"the concordance should be walkable: every instance on the page marked,
 * > not only the one the bar is standing on."*
 *
 * The bar walked a list of places and put a **blue selection** on one of them,
 * which is a browser showing that these letters are chosen — not this window
 * saying *these are the places your word is said*. A reader four hits deep in a
 * daf could not see the other three, and the third of them was the one they
 * wanted.
 *
 * So the page carries them. This is the arithmetic: the text, and the
 * half-open character ranges in it, become the same text in pieces — outside a
 * match, and inside one. Ranges are in **characters**, the same coordinate Rust
 * hands over and `charRange` walks, which is why the cut is taken by iterating
 * the string rather than by slicing indices: `from`/`to` count characters and
 * `slice` counts UTF-16 units, and the two part company at the first astral
 * one.
 *
 * Overlaps are merged rather than nested — two matches that touch are one
 * marked run, because a `<mark>` inside a `<mark>` is one background drawn on
 * another and reads as a different shade for no reason the reader can name —
 * and a range that is backwards, empty or outside the text is dropped instead
 * of clamped into a mark on the wrong letters.
 */
export function framedAt(
  text: string,
  ranges: readonly (readonly [number, number])[],
): { text: string; hit: boolean }[] {
  const letters = [...text];
  const wanted = ranges
    .filter(([from, to]) => from >= 0 && to > from && from < letters.length)
    .map(([from, to]) => [from, Math.min(to, letters.length)] as const)
    .sort((a, b) => a[0] - b[0]);
  const merged: [number, number][] = [];
  for (const [from, to] of wanted) {
    const last = merged[merged.length - 1];
    if (last && from <= last[1]) last[1] = Math.max(last[1], to);
    else merged.push([from, to]);
  }
  const pieces: { text: string; hit: boolean }[] = [];
  let at = 0;
  for (const [from, to] of merged) {
    if (from > at) pieces.push({ text: letters.slice(at, from).join(""), hit: false });
    pieces.push({ text: letters.slice(from, to).join(""), hit: true });
    at = to;
  }
  if (at < letters.length) pieces.push({ text: letters.slice(at).join(""), hit: false });
  return pieces;
}

/** One piece of one text node: its words, and whether they are a match. */
export interface Cut {
  text: string;
  hit: boolean;
  /** The piece the bar is standing on — drawn one shade stronger. */
  at: boolean;
}

/**
 * A line's text nodes, each cut where the line's matches fall in it.
 *
 * `ranges` and `current` are in characters over the **whole line**; each node
 * holds a window of them, so the node's own start is subtracted before
 * [`framedAt`] is asked. `null` for a node no match touches, which is left
 * exactly as it is.
 *
 * Two things about that subtraction, both of which were wrong when this was
 * inside the DOM walk and nothing could ask it a question:
 *
 * - **A match that began in an earlier node starts at this node's first
 *   letter.** Subtracting leaves its start negative, and `framedAt` drops a
 *   negative start — rightly, for a range handed to it about one string, where
 *   a negative number is a mistake. Here it is the ordinary case of a phrase
 *   that runs across a bold word, so it is brought to zero before it is asked.
 * - **A node that is one piece is still cut if that piece is a match.** The
 *   test was *more than one piece*, which is true of every match except the one
 *   that is the whole of its run: a dibur hamatchil that is exactly the word
 *   searched for.
 */
export function cutRuns(
  runs: readonly string[],
  ranges: readonly (readonly [number, number])[],
  current: readonly [number, number] | null,
): (Cut[] | null)[] {
  let seen = 0;
  return runs.map((said) => {
    const characters = [...said].length;
    const here = ranges
      .map(([from, to]) => [from - seen, to - seen] as const)
      .filter(([from, to]) => to > from && from < characters && to > 0)
      .map(([from, to]) => [Math.max(0, from), to] as const);
    const mine = current ? [current[0] - seen, current[1] - seen] : null;
    seen += characters;
    if (here.length === 0) return null;
    const pieces = framedAt(said, here);
    if (!pieces.some((piece) => piece.hit)) return null;
    let cursor = 0;
    return pieces.map((piece) => {
      const from = cursor;
      cursor += [...piece.text].length;
      const at = piece.hit && mine !== null && from < mine[1] && cursor > mine[0];
      return { text: piece.text, hit: piece.hit, at };
    });
  });
}

/** One place a find found: a line, and the characters of it. */
export interface Stood {
  id: string;
  from: number;
  to: number;
}

/** A find's places, as a pane keeps them: by line, with the standing one. */
export interface Held {
  byId: Map<string, [number, number][]>;
  current: { id: string; span: readonly [number, number] } | null;
}

/**
 * Who has places lit on a page.
 *
 * Two things light words and they are two questions: the find bar (*where is
 * this phrase next*) and the concordance (*every place this word is said*).
 * They shared one slot, so each wiped the other — a find made while the column
 * was open took the word off the page, and closing the bar left the page blank
 * beside a column still counting it. Each keeps its own now.
 */
export type Holder = "find" | "said";

/**
 * Whose places are on the page, of the two that may be held at once.
 *
 * The find bar's while it has any, and the word's otherwise. One at a time
 * because both are the same ink on the same words and two sets cut into one
 * line are not readable as two; the bar first because it is the question being
 * asked **now**, over the page, and it gives the page back when it closes.
 */
export function showing(holding: ReadonlyMap<Holder, Held>): Held | null {
  return holding.get("find") ?? holding.get("said") ?? null;
}

/**
 * A list of places, grouped by the line each is on.
 *
 * By line because that is how a page is painted — one line's words are cut
 * once, with all of its matches — and a list walked per place would cut a line
 * that says the word three times three times over. `null` for no places at
 * all, which is *nothing is lit* and not *an empty answer is being held*.
 */
export function heldBy(places: readonly Stood[], at: number | null): Held | null {
  if (places.length === 0) return null;
  const byId = new Map<string, [number, number][]>();
  for (const place of places) {
    const here = byId.get(place.id);
    if (here) here.push([place.from, place.to]);
    else byId.set(place.id, [[place.from, place.to]]);
  }
  const standing = at === null ? undefined : places[at];
  return {
    byId,
    current: standing ? { id: standing.id, span: [standing.from, standing.to] } : null,
  };
}

/**
 * The next place of yours to go to, from where you are standing.
 *
 * > *"a way to leave a mark in a sefer — like here is my place, so it is
 * > visible and jumpable (many should be available)."*
 *
 * The marks became visible when `paint()` stopped skipping every span-less
 * mark. **Jumpable** was still only true of the *yours* panel — a reader with
 * four places in Mishnah Berurah had to open a drawer, find the row, and click
 * it, which is not what *here is my place* is for.
 *
 * The rule: **the next one after where you are, wrapping to the first.** Wrapping
 * rather than stopping, because a reader pressing the key at the end of the
 * sefer means *the next one* and there is one — at the top — and a key that
 * silently does nothing is indistinguishable from a key that is not bound.
 *
 * `null` only when there are no places at all, which is the one case where
 * nothing is the honest answer.
 */
export function nextPlace(places: number[], from: number): number | null {
  if (places.length === 0) return null;
  const order = [...places].sort((a, b) => a - b);
  return order.find((at) => at > from) ?? order[0] ?? null;
}

/**
 * A sefer is up to eighteen thousand segments (Mishnah Berurah), and putting
 * all of them in the document makes opening one feel like waiting. So a window
 * of lines around where the reader is goes in, and it grows when they reach an
 * edge — the scrollbar tells a small lie about the length of the sefer, which
 * is the same lie every reader in the world is already used to from a book.
 *
 * # And the pane is no longer *given* the whole sefer either
 *
 * It used to be: `open_sefer` serialized every segment and the pane sliced a
 * window out of what it held. Measured, that is **7.7 MB of JSON** for Mishnah
 * Berurah — built in Rust, pushed over IPC, parsed by the webview and kept in
 * its heap — so that four hundred lines could be drawn
 * (`examples/measure-opening.rs`).
 *
 * Now `lines` is as long as the sefer and mostly **holes**. What has been loaded
 * is filled in at its true index, so every index in this file still means the
 * same thing it always did; what has not is fetched when the reader reaches it.
 * A line the pane has never seen — a search hit, a link, a mefaresh's place — is
 * found by asking Rust where it is (`sefer_index_of`) and loading that window,
 * which is one round trip on a jump and none on a scroll.
 *
 * # And the window gives lines back
 *
 * It did not. `WINDOW` bounded the *first* render and nothing else, so the
 * sentence above — *a window of lines around where the reader is* — was true of
 * the first screen and became less true with every edge they reached. The
 * measurement is finding 22: 400 lines in the document on opening, **17,418**
 * after two hundred and forty jumps, 52,618 nodes.
 *
 * Nineteen megabytes is not the reason to care, and saying so is worth the
 * sentence: for the largest sefer on the shelf that is nothing, and the audit
 * says as much. The cost that matters is that `paint()` — highlights, and the
 * mefarshim marker on every line — walks the drawn lines, and the drawn lines
 * were everything ever drawn. An unbounded page makes the work of adding to it
 * grow with how long the reader has been sitting there, which is the one shape
 * of slow that a person cannot tell from *this application gets worse*.
 *
 * `grown` bounds it. What is **loaded** is deliberately not bounded with it:
 * `lines` and `byId` stay, so turning back to a line the reader has already
 * seen is still no round trip, which is the property the previous work order
 * bought by taking the whole sefer off the wire. A cache whose worst case is
 * the size of the thing it caches is a cache; a document that never stops
 * growing is a leak.
 */
/**
 * What a pane has to say about the reader's highlight.
 *
 * A discriminated answer rather than `Selection | null`, because `null` was
 * standing for two unrelated facts — *nothing is highlighted* and *the
 * highlight is in the other pane* — and the caller could only act on one of
 * them. See {@link PaneView.selection}.
 */
export type Chosen =
  | { from: string; to: string; fromChar: number; toChar: number }
  /** Nothing is highlighted in the text. The whole-line case. */
  | "none"
  /** Something is highlighted, in a different pane. */
  | "elsewhere";

export class PaneView {
  readonly id: PaneId;
  readonly slug: string;
  readonly element: HTMLElement;
  private readonly body: HTMLElement;
  private readonly note: HTMLElement;
  /** The one sentence that replaces a marker on every line of the sefer. */
  private readonly everywhere: HTMLElement;
  private readonly title: HTMLElement;
  private readonly where: HTMLElement;
  /** The header's buttons, as one box that wraps as one — see `toolStrip`. */
  private readonly tools: HTMLElement;
  private text: Text | null = null;
  /** The sefer, as long as the sefer is, with holes where nothing is loaded. */
  private lines: (Line | undefined)[] = [];
  /** The first and last **drawn** line, as indices into `lines`. */
  private from = 0;
  private to = 0;
  /**
   * The places a find or a concordance has lit on this sefer — every one of
   * them, drawn or not.
   *
   * Held, and not only painted, because the page is a window of a few hundred
   * lines that moves: the marks were put on whatever was drawn at the moment
   * of asking, and a reader who scrolled a screen further arrived at lines
   * that had loaded since and said nothing. The answer was about the whole
   * sefer; what was kept of it was the part that happened to be on screen.
   * `paint` draws from this, so an edge that adds lines marks them.
   */
  private readonly holding = new Map<Holder, Held>();
  /** The places that are on the page — see [`showing`]. */
  private get held(): Held | null {
    return showing(this.holding);
  }
  /** Segment id → its index in `lines`, for the lines that have been loaded. */
  private byId = new Map<string, number>();
  /**
   * Segment id → where it sits in the whole sefer, for marks `byId` cannot
   * answer about.
   *
   * Only *next highlight* fills this, and only for the marks outside the lines
   * this pane is holding. `null` is a real answer — the sefer does not have
   * that segment, which a mark can honestly be after a re-import — and it is
   * kept as one so the same dead mark is not asked about again on every press.
   * Emptied by `setMarks`, which is the one thing that changes the questions.
   */
  private placeOf = new Map<string, number | null>();
  /** The newest destination asked for — see [`Navigation`]. */
  private readonly navigation = new Navigation();
  /** A fetch already in flight, so a burst of scroll events asks once. */
  private fetching: Promise<void> | null = null;
  /** Whether an extend is already waiting on that fetch.
   *
   * `fetching` makes a burst of scroll events **one request**; this makes them
   * one *append*. Without it every waiter resumes when the lines land and each
   * one appends the same three hundred lines, because they all read the same
   * unmoved `this.to`. It did not fire against the fixtures, which answer in
   * microseconds — it would fire against an IPC round trip, which is where this
   * code actually runs. */
  private extending = false;
  private highlighted: string[] = [];
  /** Your highlights in this sefer, as Rust placed them (W27). Kept so the
   * lines that scroll into view later get painted too. */
  private marks: MarkRow[] = [];
  /** The same highlights, keyed by the line they are on — see `byLine`. */
  private marksAt = new Map<string, MarkRow[]>();
  /** The lines a **ticked** mefaresh speaks on, and how many of them do (W43).
   * Rust's answer, not this one's: which lines those are is a fact about the
   * link graph. */
  private marked: Record<string, number> = {};
  /** How many stored links touch each line, when the reader asked for the
   * optional margin count (E2). Empty when the setting is off. */
  private linkCounts: Record<string, number> = {};
  /** How many mefarshim are ticked on this sefer. Nothing ticked means a click
   * on a line is just a click — the reader has not asked for anything, so the
   * pane must not start answering. */
  private ticked = 0;
  /** `marking()`'s answer, once. It is a fact about the whole sefer's ticked
   * mefarshim and the whole sefer's length, so it can only change when one of
   * those does — and both of those setters drop it. */
  private how: Marking | null = null;
  private onComments: ((at: string) => void) | null = null;
  /** Where a citation in your own writing goes when it is clicked (W19). */
  private onCiting: ((reference: string) => void) | null = null;
  /** A line clicked, so the window can move the related columns to it (#106). */
  private onPicked: ((at: string) => void) | null = null;
  /** Set while a following pane is being moved, so its own scroll handler does
   * not report the move back and start the two panes chasing each other. */
  private quiet = false;
  /** The frame a coalesced scroll is waiting for, or `null`. */
  private pending: number | null = null;
  /** Headings the reader has folded, by [`headingKey`]. */
  private readonly folded = new Set<string>();
  /** The last top line reported, so a scroll frame on the same line does not
   * rewrite the address or call the shell again. */
  private topAt = "";
  /** Where each drawn line sits in the scroll content, and how tall the content
   * and the viewport are. Filled once after a DOM change so a scroll frame
   * reads no layout except its own `scrollTop`. */
  private rows: RowSpan[] = [];
  private contentHeight = 0;
  private viewportHeight = 0;
  private measured = false;
  /** When the header address and the follower move were last reported. */
  private reportedAt = 0;
  /** A trailing report while the reader is still moving. */
  private reportTimer: number | null = null;
  /** How the line builder draws a heading's fold control. */
  private readonly foldUi: FoldUi = {
    folded: (key) => this.folded.has(key),
    toggle: (lineId, key) => this.toggleFold(lineId, key),
  };

  constructor(
    id: PaneId,
    slug: string,
    private readonly onMove: (pane: PaneId, at: string) => void,
    private readonly onFocus: (pane: PaneId) => void,
  ) {
    this.id = id;
    this.slug = slug;
    this.element = el("section", "pane");
    this.element.dataset.pane = String(id);

    const header = el("header", "pane-head");
    this.title = el("span", "pane-title");
    this.where = el("span", "pane-where");
    this.note = el("span", "pane-note");
    // The buttons are one box, so the header runs out of room by wrapping them
    // rather than by squeezing the sefer's name to nothing — see `toolStrip`.
    this.tools = toolStrip();
    header.append(this.title, this.where, this.note, this.tools);
    this.element.append(header);

    // What a marker on every line would have said, said once. Under the header
    // rather than in it, because the header is already the thing finding 5 was
    // about — and empty for every sefer where the marker does its job, which is
    // most of them. `:empty` takes the strip away with it.
    this.everywhere = el("p", "pane-everywhere");
    this.element.append(this.everywhere);

    this.body = el("div", "pane-body");
    this.body.tabIndex = 0;
    this.element.append(this.body);
    // A width change re-wraps every line, so positions measured before it are
    // no longer where the words are. Observed rather than measured here: the
    // next scroll frame or jump measures once.
    if (typeof ResizeObserver !== "undefined") {
      new ResizeObserver(() => {
        this.measured = false;
      }).observe(this.body);
    }

    // One run per frame, not one per scroll event.
    //
    // `{ passive: true }` keeps this off the scroll thread and does nothing
    // about what is inside it: `extend` writes up to 300 line elements and then
    // reads `scrollHeight` to put the reader back where they were, which is a
    // forced synchronous layout, and a trackpad fires scroll events faster than
    // the compositor draws. Coalescing to a frame does the work once for the
    // burst.
    this.body.addEventListener(
      "scroll",
      () => {
        if (this.pending !== null) return;
        this.pending = requestAnimationFrame(() => {
          this.pending = null;
          this.scrolled();
        });
      },
      { passive: true },
    );
    this.body.addEventListener("pointerdown", () => this.onFocus(this.id));
    this.body.addEventListener("focus", () => this.onFocus(this.id));
    this.body.addEventListener("click", (event) => this.clicked(event));
  }

  /** What to do when a reader clicks a line to see their mefarshim on it. */
  whenComments(fn: (at: string) => void): void {
    this.onComments = fn;
  }

  /** What to do when a reader clicks a citation in their own writing (W19). */
  whenCiting(fn: (reference: string) => void): void {
    this.onCiting = fn;
  }

  /** What to do when a reader clicks a line to place the related columns (#106). */
  whenPicked(fn: (at: string) => void): void {
    this.onPicked = fn;
  }

  /**
   * A click on a line, in the one case where it means something.
   *
   * Silent unless the reader has ticked at least one mefaresh. That is not
   * timidity — a pane where every click makes something appear is a pane you
   * cannot click, and the reader who has ticked nobody has not asked a question.
   */
  private clicked(event: MouseEvent): void {
    // A reader dragging across words is quoting, not asking. Checked before
    // the citation as well as before the comments: selecting a line that has a
    // mekor in it must not jump the pane out from under the selection.
    if (window.getSelection()?.isCollapsed === false) return;
    const target = event.target;
    if (!(target instanceof Node)) return;
    // A citation in your own writing, clicked (W19). Before the mefarshim,
    // because these words asked a narrower question than the line did — and
    // unconditionally, because unlike a comment there is nothing to tick: the
    // reader wrote the citation, which is the whole of the request.
    if (target instanceof Element) {
      const cited = target.closest<HTMLElement>(".run-cite")?.dataset.cite;
      if (cited && this.onCiting) {
        this.onCiting(cited);
        return;
      }
    }
    // Clicks inside an open comment or on a folding control belong to that
    // control, not to the line as a pick.
    if (target instanceof Element && target.closest(".line-said, button.line-fold")) return;
    const line = lineOf(target);
    const id = line?.dataset.id;
    if (!id) return;
    if (this.ticked > 0 && this.onComments) this.onComments(id);
    // A click on a line also places the corresponding line in the other
    // related column, even when shared scrolling is off (#106). It is a jump,
    // not a change of the follows relationship.
    this.onPicked?.(id);
  }

  /** The buttons a pane's header carries. Added by the caller, which owns what
   * they do. */
  addControl(control: HTMLElement): void {
    this.tools.append(control);
  }

  /** The sefer's Hebrew title, once it has been read. */
  title_he = "";

  show(text: Text, at: string | null): void {
    this.text = text;
    this.title_he = sefer(text.work);
    this.lines = new Array<Line | undefined>(text.total);
    this.byId = new Map();
    // The sefer's length is half of what `marking()` answers over, and it has
    // just changed. The held answer is dropped rather than recomputed here:
    // the paint at the end of this method asks for it.
    this.how = null;
    this.folded.clear();
    this.topAt = "";
    this.take(text.from, text.lines);
    this.title.textContent = sefer(text.work);
    // The other name a hover away, rather than gone.
    this.title.title = alsoCalled(text.work);
    // Where to stand. The caller's `at` wins — a search hit, a link, a citation
    // — and `text.at` is the fallback the shell worked out: where the reader
    // was in this sefer, or its first line.
    //
    // It used to fall back to `text.from`, which is where the **fetch** starts,
    // and the fetch starts half a window *before* the remembered place so there
    // is something above to scroll into. So a sefer with a remembered position
    // and no `at` from the caller opened three hundred segments before where
    // the reader had been: *"a totally random spot in the middle."* There is no
    // third place to land now — either the caller named one, or the shell did.
    const going = at ?? text.at ?? null;
    const start = going ? (this.byId.get(going) ?? text.from) : text.from;
    this.render(start);
    if (going) void this.goToId(going, false);
  }

  /** File a stretch of lines at its true index, and index it by id. */
  private take(from: number, lines: Line[]): void {
    lines.forEach((line, n) => {
      this.lines[from + n] = line;
      this.byId.set(line.id, from + n);
    });
  }

  /** Whether every line in a range is loaded. */
  private has(from: number, to: number): boolean {
    for (let i = Math.max(0, from); i < Math.min(to, this.lines.length); i += 1) {
      if (!this.lines[i]) return false;
    }
    return true;
  }

  /**
   * Load a stretch, once.
   *
   * Every scroll to an edge asks; `fetching` makes a burst of them one request,
   * because a trackpad fires scroll events faster than an IPC round trip
   * returns and twenty requests for the same three hundred lines is the shape of
   * slow this whole change is about.
   */
  private async load(from: number, count: number): Promise<void> {
    if (this.fetching) return this.fetching;
    const at = Math.max(0, from);
    const run = (async () => {
      try {
        const lines = await api.seferLines(this.slug, at, count);
        this.take(at, lines);
      } finally {
        this.fetching = null;
      }
    })();
    this.fetching = run;
    return run;
  }

  /** Put a window of lines centred on `index` into the document. */
  private render(index: number): void {
    this.from = Math.max(0, index - WINDOW / 2);
    this.to = Math.min(this.lines.length, this.from + WINDOW);
    this.renderWindow(this.from, this.to);
  }

  /** Draw the current window over the same indices, preserving where to come back. */
  private renderWindow(from: number, to: number): void {
    this.from = from;
    this.to = to;
    const rows = this.drawn(this.from, this.to);
    this.body.replaceChildren(...rows);
    this.paint(rows, true);
  }

  /** The elements for a range — only the lines that are actually loaded.
   *
   * A hole draws nothing rather than a placeholder: the fetch that fills it is
   * already in flight, and a row of grey boxes flickering into text is a worse
   * thing to look at than a page that arrives. Folding is the same question:
   * [`foldedRows`] decides which lines the window shows, so a hidden row is not
   * in the document to be laid out at all. */
  private drawn(from: number, to: number): HTMLElement[] {
    const out: HTMLElement[] = [];
    for (const entry of foldedRows(this.lines, from, to, this.folded)) {
      const line = this.lines[entry.index];
      if (!line) continue;
      // The heading is its own sibling element so it can own the fold control,
      // and the row below never repeats it.
      if (entry.above) {
        out.push(aboveElement(line.above ?? "", line.id, this.foldUi, entry.key));
      }
      if (!entry.row) continue;
      out.push(
        ...lineElement(
          { ...line, above: "" },
          entry.above && line.kind === "heading" ? undefined : this.foldUi,
        ),
      );
    }
    return out;
  }

  /**
   * Fold or unfold one heading, keeping the reader on the line they were on.
   *
   * A window is redrawn rather than rows being hidden in place: the hidden
   * rows then cost no layout, and `extend` sees exactly what is on the page.
   * The row at the top is scrolled back to the top, because folding a heading
   * above the fold must not move the text under the reader's eye.
   */
  private toggleFold(lineId: string, key: string): void {
    const topId = this.topHere()?.id ?? null;
    if (this.folded.has(key)) this.folded.delete(key);
    else this.folded.add(key);
    this.renderWindow(this.from, this.to);
    const anchor = topId && this.byId.has(topId) ? topId : lineId;
    if (this.byId.has(anchor)) this.scrollTo([anchor], false);
  }

  /**
   * Your highlights, drawn on the words (spec.md §11).
   *
   * **Where each one goes was decided in Rust** — `girsa_note::Mark::place`,
   * against the same string this pane was sent. Nothing here re-finds a
   * highlight's words, because that rule lives in one place
   * (`girsa_corpus::span`) and a second copy of it in TypeScript would put a
   * highlight in one place in the pane and another in the panel.
   *
   * A mark whose words have gone is **not drawn** and is not thrown away
   * either: it comes back `stale` and the שלי panel says so.
   */
  setMarks(marks: MarkRow[]): void {
    this.marks = marks;
    // Grouped by line, once, for the reason `byLine` gives: painting a line is
    // a question about that line, not about every highlight in the sefer.
    this.marksAt = byLine(marks);
    // A different set of marks is a different set of questions. Dropped rather
    // than merged: a mark that has gone takes its answer with it, and one that
    // has arrived has never been asked about.
    this.placeOf.clear();
    this.paint();
  }

  /**
   * Which lines your mefarshim speak on (W43).
   *
   * Only the ticked ones, and that is the decision the whole interaction rests
   * on: 2,749 of Berakhot's segments carry commentary from somebody, so marking
   * every line that has any would mark the daf and say nothing. Which lines those
   * are was worked out in Rust, from the link graph — this draws it.
   *
   * It draws **how many** of them speak, and sometimes draws nothing at all: a
   * targum comments on every posuk, so *one of yours is here* was true of 1,533
   * of Bereishis' 1,533 lines and the careful marker marked the whole sefer.
   * `marking` holds that decision; this asks it.
   */
  setMefarshim(
    marked: Record<string, number>,
    ticked: number,
    linkCounts: Record<string, number> = {},
  ): void {
    this.marked = marked;
    this.linkCounts = linkCounts;
    this.ticked = ticked;
    // Who is ticked changed, so what the marker says changed with it.
    this.how = null;
    // A mefaresh unticked while their comments are open: the comments are no
    // longer an answer to anything the reader is asking.
    for (const open of this.body.querySelectorAll(".line-said")) open.remove();
    this.paint();
  }

  /**
   * What the ticked mefarshim say about one line, under that line.
   *
   * Under it, and not in a panel over the page. Eleven panels in this window are
   * `position: fixed` and the reader's complaint about the first one they met was
   * *"it is weirdly over the text, so i cant see it or the text"*. A comment on a
   * line belongs beside the line — and this way the answer cannot cover the
   * question.
   *
   * Clicking the same line again closes it, so the gesture that opened it is the
   * gesture that puts the daf back.
   */
  showSaid(at: string, said: Said[], message: Nothing): void {
    const row = this.body.querySelector<HTMLElement>(`[data-id="${cssEscape(at)}"]`);
    if (!row) return;
    const already = row.nextElementSibling;
    if (already?.classList.contains("line-said")) {
      already.remove();
      this.measured = false;
      return;
    }
    const box = el("div", "line-said");
    if (message.said) {
      const none = el("p", "said-none");
      none.textContent = message.said;
      box.append(none);
    }
    if (message.mark) {
      const none = el("p", "said-none is-mark");
      none.textContent = message.mark;
      none.title = message.why;
      // A glyph is not a word, so what it means has to be readable by something
      // that cannot see it.
      none.setAttribute("aria-label", message.why);
      box.append(none);
    }
    for (const one of said) {
      // `said-one`, not `said`. `.said` is the toast at the foot of the window
      // — `position: fixed; opacity: 0` until `announce` raises it — and a
      // comment block given that class was drawn at zero opacity, off the flow,
      // from the day both were written. `collision.test.mjs` is the guard.
      const block = el("div", "said-one");
      const who = el("p", "said-who");
      const named = sefer(one);
      who.textContent = one.address ? `${named} ${one.address}` : named;
      who.title = alsoCalled(one);
      block.append(who);
      for (const line of one.lines) {
        const words = el("p", "said-line");
        words.append(...line.runs.map(runElement));
        block.append(words);
      }
      box.append(block);
    }
    // **Shut it from where you finished reading it** (A14).
    //
    // > *"a way to collapse a mefarshim block from its bottom (a little
    // > arrow)."*
    //
    // The gesture that opens a block is clicking its line, and clicking that
    // line again closes it — which is right, and is only reachable from the
    // top. A Kaf HaChayim on one se'if is longer than the window, so a reader
    // who has read to the end of it has to scroll back past everything they
    // just read to put the daf back. This is the same act, at the other end.
    const shutIt = glyph("▴", say("saidShut"), () => {
      box.remove();
      // Back to the line it was about, or the reader is left looking at
      // whatever was underneath — which on a long block is a different se'if
      // and reads as the page having jumped.
      row.scrollIntoView({ block: "nearest" });
    });
    shutIt.className = "said-shut";
    box.append(shutIt);
    row.after(box);
    this.measured = false;
  }

  /**
   * Measure where every drawn line is, once.
   *
   * Reads layout: the one place this class does so for a whole window. The
   * scroll handler used to do it — a binary search of `getBoundingClientRect`
   * probes per frame, after the address label had been rewritten — which is a
   * forced synchronous layout of hundreds of lines of Hebrew on every frame a
   * trackpad moved. The layout changes only when the DOM does; measuring there
   * leaves the scroll frame with arithmetic on numbers it already has.
   */
  private measure(): void {
    const box = this.body.getBoundingClientRect();
    const scroll = this.body.scrollTop;
    const rows: RowSpan[] = [];
    for (const node of this.body.children) {
      if (!(node instanceof HTMLElement) || !node.classList.contains("line")) continue;
      const id = node.dataset.id;
      if (id === undefined) continue;
      const rect = node.getBoundingClientRect();
      rows.push({
        id,
        address: node.dataset.address ?? "",
        top: rect.top - box.top + scroll,
        bottom: rect.bottom - box.top + scroll,
      });
    }
    this.rows = rows;
    this.contentHeight = this.body.scrollHeight;
    this.viewportHeight = this.body.clientHeight;
    this.measured = true;
  }

  private ensureMeasured(): void {
    if (!this.measured) this.measure();
  }

  /** One drawn row by its segment id, measured if the page has changed. */
  private rowOf(id: string): RowSpan | undefined {
    this.ensureMeasured();
    return this.rows.find((row) => row.id === id);
  }

  /** The line at the top of the viewport, from the measured rows. */
  private topHere(): RowSpan | null {
    this.ensureMeasured();
    const at = topRowAt(this.rows, this.body.scrollTop + 8);
    return at < 0 ? null : (this.rows[at] ?? null);
  }

  /**
   * Draw the reader's marks and the mefarshim marker on the page — **on the
   * lines just added**, when there are any.
   *
   * Two kinds of caller, and they ask two different questions. `setMarks`,
   * `setMefarshim`, `replaceLine` and `render` change something about the whole
   * page and repaint all of it. `extend` adds three hundred lines to a window
   * that already holds seven hundred painted ones, and repainting those seven
   * hundred is work with no answer at the end of it — the audit's finding 22,
   * one layer below `grown`.
   */
  private paint(rows?: readonly HTMLElement[], fresh = false): void {
    // A repaint of the whole page starts from words with no cuts in them. A
    // highlight of the reader's own is wrapped round a range of the line
    // (`paintMark`), and a range that half-covers one of these marks cannot be
    // wrapped at all — so they come off first and go back on last. Lines an
    // edge has just added (and a window just built) have none to take off.
    if (!fresh && this.held !== null) this.liftHeld();
    this.markMefarshim(rows, fresh);
    this.markLinkCounts(rows, fresh);
    this.paintMarks(rows, fresh);
    this.paintHeld(rows);
    // A mark or a bookmark can add inline content to a line; the next position
    // question measures once rather than trusting heights from before it.
    this.measured = false;
  }

  /** What the marker says about this sefer, asked once and held. */
  private marking(): Marking {
    this.how ??= marking(this.marked, this.lines.length);
    return this.how;
  }

  /**
   * Your highlights, painted on the lines they are on.
   *
   * Asked per line and answered from `marksAt`, so the work is proportional to
   * the marks on the lines being painted rather than to every mark the reader
   * has ever made. A highlight on a line that is not drawn is not painted and
   * is not forgotten: it is still in `marks`, and the edge that draws its line
   * paints it.
   */
  private paintMarks(rows?: readonly HTMLElement[], fresh = false): void {
    if (this.marksAt.size === 0 && fresh) return;
    const drawn = rows ?? this.body.querySelectorAll<HTMLElement>(".line");
    for (const row of drawn) {
      if (!row.classList.contains("line")) continue;
      const id = row.dataset.id;
      const here = id === undefined ? undefined : this.marksAt.get(id);
      if (!here) continue;
      for (const mark of here) this.paintMark(mark, row);
    }
  }

  private paintMark(mark: MarkRow, row: HTMLElement): void {
    // **A bookmark names a place, not words**, so it has no span — `MarkRow`
    // says so in as many words: *"the characters it is on — absent for a
    // bookmark"*. This loop opened with `if (!mark.span) continue`, which is
    // correct about highlighting and meant that the one function which draws
    // marks on a page skipped every bookmark ever made. A reader could put his
    // place down, and the sefer looked exactly the same afterwards; the mark
    // existed only as a row in the *yours* panel, which is the one place you
    // are not looking when you are learning.
    //
    // Drawn in the gutter beside the line rather than over the words, for the
    // same reason `.line-fix` is: there are no words it is on, and a highlight
    // covering a se'if would be a claim about the text that nobody made.
    if (!mark.span) {
      if (row.querySelector(`[data-place="${cssEscape(mark.id)}"]`)) return;
      const flag = el("span", "line-place");
      flag.dataset.place = mark.id;
      flag.textContent = "⚑";
      flag.title = mark.label ?? say("bookmark");
      row.prepend(flag);
      return;
    }
    const words = row.querySelector<HTMLElement>(".line-text");
    if (!words || words.querySelector(`[data-mark="${cssEscape(mark.id)}"]`)) return;
    const range = charRange(words, mark.span[0], mark.span[1]);
    if (!range) return;
    const painted = el("mark", "line-mark");
    painted.dataset.mark = mark.id;
    if (mark.colour) painted.style.setProperty("--mark", mark.colour);
    painted.title = mark.label ?? mark.was;
    try {
      range.surroundContents(painted);
    } catch {
      // A highlight that runs across two runs of different styling cannot be
      // wrapped in one element. Left unpainted rather than split into two
      // marks that would look like two highlights.
    }
  }

  /**
   * The mark itself: a class on the line, so the CSS owns what it looks like.
   *
   * Except where there is nothing to distinguish. `marking` answers over the
   * whole sefer's lines rather than the drawn ones, so the marker does not
   * appear and vanish as the reader scrolls into a stretch that happens to be
   * uniform — *the marker says nothing here* is a fact about the sefer, and a
   * fact about the sefer is said once, in the header, where the reader is
   * already told what they are looking at.
   */
  /** E2: the optional link-count glyph in the margin of lines with links. */
  private markLinkCounts(rows?: readonly HTMLElement[], fresh = false): void {
    if (fresh && Object.keys(this.linkCounts).length === 0) return;
    const drawn = rows ?? this.body.querySelectorAll<HTMLElement>(".line");
    for (const row of drawn) {
      if (!row.classList.contains("line")) continue;
      const n = this.linkCounts[row.dataset.id ?? ""] ?? 0;
      if (fresh && n <= 0) continue;
      const existing = row.querySelector<HTMLElement>(":scope > .line-links");
      if (n <= 0) {
        if (existing) existing.remove();
        continue;
      }
      const said = String(n);
      const why = fill("lineLinksWhy", { n });
      if (existing) {
        existing.textContent = said;
        existing.title = why;
      } else {
        const chip = el("span", "line-links");
        chip.textContent = said;
        chip.title = why;
        row.prepend(chip);
      }
    }
  }

  private markMefarshim(rows?: readonly HTMLElement[], fresh = false): void {
    const how = this.marking();
    this.element.classList.toggle("is-marked-everywhere", how.kind === "everywhere");
    this.everywhere.textContent = how.kind === "everywhere" ? everywhereSaid(how.each) : "";
    // The rows handed in are the ones `extend` or `renderWindow` just drew,
    // and that list can carry a perek heading as well as a line — a heading
    // has no mefarshim, so it is stepped over rather than marked. On a fresh
    // row with nothing to mark there is nothing to clear either: skipping it
    // is most of what makes a scroll edge cheap when no mefaresh is ticked.
    const drawn = rows ?? this.body.querySelectorAll<HTMLElement>(".line");
    for (const row of drawn) {
      if (!row.classList.contains("line")) continue;
      const n = how.kind === "some" ? (this.marked[row.dataset.id ?? ""] ?? 0) : 0;
      if (fresh && n === 0) continue;
      row.classList.toggle("has-mefarshim", n > 0);
      // The number, and only where it is a number worth reading: one ticked
      // mefaresh speaking is the diamond the reader already knows, and a `1` in
      // the margin of a page where nothing says `2` is a worse diamond.
      //
      // On the address and not on the line, because `attr()` in a
      // `::after` reads the element the pseudo-element hangs off and not its
      // ancestors — the one thing about `attr()` that is easy to write wrong and
      // impossible to see, since a `content` that cannot resolve draws nothing.
      const address = row.querySelector<HTMLElement>(".line-address");
      if (address) {
        if (n > 1) address.dataset.said = String(n);
        else delete address.dataset.said;
      }
      // Set **and cleared**, because unticking a mefaresh has to take the hover
      // with it. The old line was `if (on && !row.title)`, which wrote the title
      // once and left it there for the rest of the session.
      row.title = n > 1 ? fill("markHowMany", { n }) : n === 1 ? say("markWhy") : "";
    }
  }

  /**
   * Grow the page at the edge the reader reached, and take the far end off.
   *
   * One shape for both directions, where there were two. They were the same
   * method written twice with `from`/`to`, `prepend`/`append` and `max`/`min`
   * swapped, and the half that put the reader back after a prepend existed only
   * in the upward copy — which was correct then and would have been the bug the
   * moment the downward copy also had to move what is above the fold.
   */
  private extend(where: "up" | "down"): void {
    if (!this.text) return;
    const want = grown({ from: this.from, to: this.to }, where, this.lines.length);
    // Already there: the end of the sefer downward, the start of it upward.
    if (want.from === this.from && want.to === this.to) return;

    // **The lines this edge adds**, which is what it has to paint. Three
    // hundred of them, however many the window is holding — see `added`.
    const fresh = added({ from: this.from, to: this.to }, want);
    const [at, until] = [fresh.from, fresh.to];
    if (!this.has(at, until)) {
      // Not here yet. Fetch it and come back — one waiter, however many scroll
      // events arrived while it was in flight.
      if (this.extending) return;
      this.extending = true;
      void this.load(at, until - at).then(() => {
        this.extending = false;
        this.extend(where);
      });
      return;
    }

    const just = this.drawn(at, until);
    // One insertion and one removal, not three hundred of each: a range
    // deletes the rows that came off the far end and a fragment puts the new
    // ones in, which is a pair of DOM mutations for the browser to lay out
    // rather than six hundred.
    const fragment = document.createDocumentFragment();
    fragment.append(...just);
    if (where === "down") {
      this.to = want.to;
      if (want.from !== this.from) {
        this.holdingPlace(() => {
          this.body.append(fragment);
          this.dropAbove(want.from);
        });
        this.from = want.from;
      } else {
        this.body.append(fragment);
      }
    } else {
      this.holdingPlace(() => this.body.prepend(fragment));
      this.from = want.from;
      if (want.to !== this.to) {
        // Nothing to correct: what goes is below the fold, and the reader is at
        // the other end of a thousand lines.
        this.dropBelow(want.to);
        this.to = want.to;
      }
    }
    this.paint(just, true);
  }

  /**
   * Do something that changes how much is **above** the reader, and leave them
   * on the words they were looking at.
   *
   * Adding lines at the top pushes the page down and taking lines off the top
   * pulls it up: one correction, with the sign falling out of which happened.
   * Two `scrollHeight` reads are two forced layouts, so the callers only wrap
   * the move that actually changes anything.
   *
   * The browser's own answer to this is scroll anchoring, and this pane must
   * not have both: `.pane-body` declares `overflow-anchor: none`, because a
   * heuristic about which element to hold and an explicit correction of the
   * same shift add up to twice the shift. Nothing here noticed, which is the
   * point — the correction was written when only one end moved.
   */
  private holdingPlace(change: () => void): void {
    const before = this.body.scrollHeight;
    change();
    this.body.scrollTop += this.body.scrollHeight - before;
  }

  /** Take off every drawn line before `from`, headings and comments included.
   *
   * The old loop returned at the first `.line-above` because a heading is not a
   * `.line` — so a window whose top line carried one never trimmed at all, and
   * a heading left behind at the far end was left behind for good. This walks
   * the leading siblings, decides a heading by the line it heads, and removes
   * the contiguous run in one range deletion.
   */
  private dropAbove(from: number): void {
    const remove: HTMLElement[] = [];
    let node = this.body.firstElementChild;
    while (node instanceof HTMLElement) {
      const next = node.nextElementSibling;
      if (node.classList.contains("line-said")) {
        // A block of commentary hangs *under* its line, so one standing at the
        // top of the page is one whose line has already gone (W43).
        remove.push(node);
      } else if (node.classList.contains("line-above")) {
        const line =
          next instanceof HTMLElement && next.classList.contains("line") ? next : null;
        const at = line ? this.byId.get(line.dataset.id ?? "") : undefined;
        if (at === undefined || at >= from) break;
        remove.push(node);
      } else if (node.classList.contains("line")) {
        const at = this.byId.get(node.dataset.id ?? "");
        // A line this pane cannot place is left alone rather than thrown away:
        // `from`/`to` are indices, and removing something whose index is unknown
        // would put the two out of step with the page.
        if (at === undefined || at >= from) break;
        remove.push(node);
      } else {
        break;
      }
      node = next;
    }
    if (remove.length === 0) return;
    const range = document.createRange();
    range.setStartBefore(remove[0]!);
    range.setEndAfter(remove[remove.length - 1]!);
    range.deleteContents();
  }

  /** Take off every drawn line at or after `to`, headings and comments included. */
  private dropBelow(to: number): void {
    const remove: HTMLElement[] = [];
    let node = this.body.lastElementChild;
    while (node instanceof HTMLElement) {
      const prev = node.previousElementSibling;
      if (node.classList.contains("line-said")) {
        remove.push(node);
      } else if (node.classList.contains("line-above")) {
        // A heading with no line after it is a heading for a line that has
        // already gone — it belongs to the same cut.
        remove.push(node);
      } else if (node.classList.contains("line")) {
        const at = this.byId.get(node.dataset.id ?? "");
        if (at === undefined || at < to) break;
        remove.push(node);
        if (prev instanceof HTMLElement && prev.classList.contains("line-above")) {
          remove.push(prev);
          node = prev.previousElementSibling;
          continue;
        }
      } else {
        break;
      }
      node = prev;
    }
    if (remove.length === 0) return;
    const range = document.createRange();
    range.setStartBefore(remove[remove.length - 1]!);
    range.setEndAfter(remove[0]!);
    range.deleteContents();
  }

  private scrolled(): void {
    this.ensureMeasured();
    const top = this.body.scrollTop;
    if (top < 400) this.extend("up");
    if (this.contentHeight - top - this.viewportHeight < 600) {
      this.extend("down");
    }
    if (this.quiet) return;
    const here = this.topHere();
    const id = here?.id ?? "";
    if (!here || id === this.topAt) return;
    // **Reported on a clock, not on every line.** Writing the address label
    // dirties layout, and every following pane redraws itself from the move —
    // on a trackpad both happen faster than the reader can read a line. The
    // word under the reader is updated at most every REPORT_EVERY ms while
    // moving, and once more when the scroll settles, so the header is right
    // when they stop and the frames in between belong to the scroll.
    const now = performance.now();
    if (now - this.reportedAt >= REPORT_EVERY) {
      this.reportTop(here);
      return;
    }
    if (this.reportTimer !== null) window.clearTimeout(this.reportTimer);
    this.reportTimer = window.setTimeout(() => {
      this.reportTimer = null;
      if (this.quiet) return;
      const top = this.topHere();
      if (top && top.id !== this.topAt) this.reportTop(top);
    }, REPORT_SETTLE);
  }

  /** Put one line's address in the header and tell the window it moved. */
  private reportTop(here: RowSpan): void {
    this.topAt = here.id;
    this.reportedAt = performance.now();
    this.where.textContent = here.address;
    this.onMove(this.id, here.id);
  }

  /**
   * Go to the next place of yours in this sefer (A15).
   *
   * Indices, not ids, because *next* is a question about reading order and an
   * id does not carry one. A mark on a line this pane has never loaded is
   * looked up — the same question a search hit and a link ask — rather than
   * being skipped, which would make the key work on the places you have
   * already scrolled past and not on the ones you have not.
   *
   * **One call, and only once.** This was a `sefer_index_of` per mark, in
   * sequence, redone in full on every press: 200 highlights in Mishnah Berurah
   * meant 200 serialised round trips to answer *which is the next one*, and
   * 200 more on the next press. The ones that miss `byId` are exactly the
   * marks outside the window of lines this pane is holding, which on a long
   * sefer is most of them. `sefer_indices_of` takes the whole list, and
   * `placeOf` keeps what came back so a second press asks for nothing.
   */
  async goToNextPlace(): Promise<boolean> {
    // Index **and** id together, because the answer is chosen by index and
    // reached by id. Keeping only the indices meant looking the id up again
    // afterwards, and looking it up again is what produced a `find` over a
    // promise — always truthy, so the first mark in the list was jumped to
    // whichever one was next.
    const missing = this.marks
      .map((mark) => mark.at)
      .filter((at) => this.byId.get(at) === undefined && !this.placeOf.has(at));
    if (missing.length > 0) {
      const found = await api.seferIndicesOf(this.slug, missing);
      missing.forEach((at, n) => this.placeOf.set(at, found[n] ?? null));
    }
    const places: { at: number; id: string }[] = [];
    for (const mark of this.marks) {
      const known = this.byId.get(mark.at) ?? this.placeOf.get(mark.at);
      if (known !== null && known !== undefined) places.push({ at: known, id: mark.at });
    }
    const next = nextPlace(
      places.map((place) => place.at),
      this.lineIndex(),
    );
    if (next === null) return false;
    const going = places.find((place) => place.at === next);
    if (!going) return false;
    await this.goToId(going.id, true);
    return true;
  }

  /** How far through the sefer the reader is, 0 to 1. */
  fraction(): number {
    const total = this.text?.total ?? 0;
    return total <= 1 ? 0 : this.lineIndex() / (total - 1);
  }

  /**
   * Go to the same fraction through this sefer — the fallback for two seforim
   * nothing joins.
   *
   * **This is not a claim about the texts and it must never be mistaken for
   * one.** `Place::At` is a place the corpus can point at; this is the reader's
   * two columns keeping step, the way two windows scrolled side by side keep
   * step, and the pane's note says so while it is happening.
   */
  goToFraction(through: number): void {
    const total = this.text?.total ?? 0;
    if (total === 0) return;
    const ticket = this.navigation.begin();
    const at = Math.min(total - 1, Math.max(0, Math.round(through * (total - 1))));
    const line = this.lines[at];
    if (line) {
      this.scrollTo([line.id], false);
      return;
    }
    // Not loaded. Draw the window there and let the fetch fill it in — the same
    // path `goToId` takes, without an id to ask about. And like `goToId`, the
    // fetch is not the end of the work: `render` drew a window of holes, and a
    // pane that stopped there stayed blank for good, because nothing ever drew
    // over them. When the lines arrive, scroll to the one the fraction asked
    // for — which repaints and sets the address line in the same step.
    this.render(at);
    void this.load(Math.max(0, at - WINDOW / 2), WINDOW).then(() => {
      if (!this.navigation.current(ticket)) return;
      const line = this.lines[at];
      if (line) this.scrollTo([line.id], false);
    });
  }

  /** Move this pane because the pane it follows moved. */
  goTo(place: Place, relation: Relation): void {
    this.note.className = "pane-note";
    // **Greyed in place** (#44). The column stays exactly where it was — see
    // below for why it does not slide to the nearest comment — and that left
    // a mefaresh's last comment sitting at full strength beside a line it
    // does not speak on, with two small words in the header to say so. The
    // text is still there to read; it no longer looks like the answer.
    this.element.classList.toggle("is-nothing-here", place.kind === "no_place");
    if (place.kind === "unrelated") {
      // Nothing joins these two seforim, so there is no place to go to — and
      // the column used to sit still and say nothing at all, which is what a
      // reader reported as *"even without own scroll on, the two are not
      // linked."* They had linked them. There was simply nothing the corpus
      // could do with that.
      //
      // The caller scrolls it proportionally and this says which of the two
      // kinds of following is happening, because a column that moves is a
      // column making a claim unless it says otherwise.
      this.note.textContent = say("roughly");
      this.note.title = say("roughlyWhy");
      this.note.classList.add("is-rough");
      this.highlight([]);
      return;
    }
    if (place.kind === "no_place") {
      // The honest answer, and the reason this app does not scroll to the
      // nearest thing: there is no comment on this line, and the column stays
      // where it is rather than showing a comment on a different one.
      this.note.textContent = say("nothingHere");
      this.note.title = say("nothingHereWhy");
      this.note.classList.add("is-empty");
      this.highlight([]);
      return;
    }
    this.note.textContent =
      typeof relation === "object" ? "" : relation === "linked" ? say("linked") : "";
    const first = place.ids[0];
    if (first) void this.goToId(first, true);
  }

  /**
   * Go to a segment, loading it first if this pane has never seen it.
   *
   * The two-round-trip path, and it is the only one: *where is this segment*
   * (`sefer_index_of`) and then *give me the lines around it*. A hit in a sefer
   * the reader has open at a different place used to be a lookup in a map that
   * held the whole sefer; it is a question for the corpus now, which is where
   * every other question about the corpus goes.
   */
  private async goToId(id: string, mark: boolean): Promise<void> {
    const ticket = this.navigation.begin();
    if (this.byId.has(id)) {
      this.scrollTo([id], mark);
      return;
    }
    const at = await api.seferIndexOf(this.slug, id);
    if (!this.navigation.current(ticket)) return;
    // Not in this sefer at all. Nothing to scroll to, and nothing to say here:
    // the panel that offered the link is where a bad link is reported.
    if (at === null) return;
    // An extend fetch may already be in flight for a different edge; wait for
    // it, then ask for the destination's own window if it did not carry it.
    for (let tries = 0; tries < 3 && !this.byId.has(id); tries += 1) {
      await this.load(Math.max(0, at - WINDOW / 2), WINDOW);
      if (!this.navigation.current(ticket)) return;
    }
    if (!this.byId.has(id)) return;
    this.render(at);
    this.scrollTo([id], mark);
  }

  private scrollTo(ids: string[], mark: boolean): void {
    if (!this.text || ids.length === 0) return;
    const index = this.byId.get(ids[0]);
    if (index === undefined) return;
    if (index < this.from + 5 || index >= this.to - 5) this.render(index);

    const target = this.body.querySelector<HTMLElement>(`[data-id="${cssEscape(ids[0])}"]`);
    if (!target) return;
    this.quiet = true;
    const row = this.rowOf(ids[0] ?? "");
    if (row) this.body.scrollTop = row.top - 8;
    else {
      this.body.scrollTop +=
        target.getBoundingClientRect().top - this.body.getBoundingClientRect().top - 8;
    }
    this.where.textContent = row?.address ?? addressOf(target);
    this.topAt = target.dataset.id ?? "";
    if (this.reportTimer !== null) {
      window.clearTimeout(this.reportTimer);
      this.reportTimer = null;
    }
    if (mark) this.highlight(ids);
    // One frame is not enough on a long list; the scroll event lands after.
    window.setTimeout(() => {
      this.quiet = false;
    }, 120);
  }

  private highlight(ids: string[]): void {
    for (const id of this.highlighted) {
      this.body
        .querySelector<HTMLElement>(`[data-id="${cssEscape(id)}"]`)
        ?.classList.remove("is-here");
    }
    this.highlighted = ids;
    for (const id of ids) {
      this.body
        .querySelector<HTMLElement>(`[data-id="${cssEscape(id)}"]`)
        ?.classList.add("is-here");
    }
  }

  setFocused(on: boolean): void {
    this.element.classList.toggle("is-focused", on);
  }

  /**
   * What the reader has highlighted, as segment ids and character offsets
   * (spec.md §10.2 — *highlight part of a passage; only that goes*).
   *
   * The offsets are counted over the **text of the line as it stands in the
   * document**, which is the text Rust sent: markup already turned into runs,
   * nikud already applied. So `girsa_app::sending` can slice its own copy of
   * the same string and get the same words, without either side having to
   * describe a selection to the other.
   *
   * The address label in the margin is not part of the line's text, and is
   * deliberately excluded — a reader dragging across a se'if is not asking to
   * quote its number.
   *
   * Three answers and not two. `"none"` is the whole-line case, and it is the
   * caller's to decide, because *what is the reader standing on* is a different
   * question. `"elsewhere"` is a highlight in **another pane**, which is not
   * the same thing at all: the caller has something to say about it, and until
   * this told them apart it quietly quoted the wrong passage instead.
   */
  selection(): Chosen {
    const chosen = window.getSelection();
    if (!chosen || chosen.isCollapsed || chosen.rangeCount === 0) return "none";
    const range = chosen.getRangeAt(0);
    const from = lineOf(range.startContainer);
    const to = lineOf(range.endContainer);
    if (!from || !to) return "none";
    // **The highlight is somewhere, and it is not here.** This used to be
    // `null`, the same answer as *nothing is selected* — so the caller took the
    // whole-line branch and copied the line the reader was standing on **in the
    // focused pane**: a different passage from the one they had highlighted,
    // with a correct-looking citation on it and no error. That is the same
    // class of wrongness `sending.rs` is proudest of refusing, and it is not
    // the caller's fault, because there was no way for it to tell.
    if (!this.body.contains(from) || !this.body.contains(to)) return "elsewhere";

    const fromChar = offsetIn(from, range.startContainer, range.startOffset);
    const toChar = offsetIn(to, range.endContainer, range.endOffset);
    // Inside this pane and not inside a line — the address label in the margin,
    // or the gap between two lines. Nothing was chosen *in the text*, which is
    // the whole-line case and not a mistake.
    if (fromChar === null || toChar === null) return "none";
    return {
      from: from.dataset.id ?? "",
      to: to.dataset.id ?? "",
      fromChar,
      toChar,
    };
  }

  /** The line the reader is standing on — the whole-line case for a copy. */
  here(): string | null {
    return this.topHere()?.id ?? null;
  }

  /**
   * …and **where** that line is, counted in segments from the start of the
   * sefer (A3).
   *
   * The table of contents needs a number and not an id: *which siman am I in*
   * is *which entry began at or before me*, and an id would make the panel
   * search the sefer to find out. This pane already holds the answer —
   * `byId` is filled as lines arrive and `text.from` is where its window
   * begins — so handing it over costs a lookup rather than a scan.
   *
   * `0` when there is no line yet, which is the top of the sefer and is where
   * a pane with nothing drawn in it is.
   */
  lineIndex(): number {
    const here = this.here();
    return (here ? this.byId.get(here) : undefined) ?? 0;
  }

  /**
   * One line, redrawn — after a correction (W20).
   *
   * The line is replaced where it stands rather than the sefer being rebuilt:
   * a reader who has just fixed a typo is looking at the word, and a rebuild
   * would take the page out from under them. spec.md §7.5 is a requirement
   * about how this feels, and this is most of what it costs here.
   */
  replaceLine(line: Line): void {
    if (!this.text) return;
    const at = this.byId.get(line.id);
    if (at === undefined) return;
    this.lines[at] = line;
    const drawn = this.body.querySelector<HTMLElement>(`[data-id="${cssEscape(line.id)}"]`);
    // Its heading, where it has one, is a **sibling** and is already on the
    // page. Replacing the row with both would draw the perek twice.
    const heading = this.body.querySelector<HTMLElement>(
      `.line-above[data-head-for="${cssEscape(line.id)}"]`,
    );
    drawn?.replaceWith(...lineElement(heading ? { ...line, above: "" } : line, this.foldUi));
    // The line was redrawn from scratch, so anything painted on it went with
    // it. Where a highlight now lands is Rust's answer, not this one's — the
    // caller asks again after a correction.
    //
    // The same goes for a find's places on it: their offsets were into the
    // words as they stood, and painted back onto the corrected ones they would
    // be marks on whatever letters now sit there. This line says nothing until
    // the question is asked again.
    for (const held of this.holding.values()) held.byId.delete(line.id);
    this.paint();
  }

  /**
   * What the reader has highlighted, for a correction.
   *
   * `null` unless the highlight is inside one line: a patch names one segment
   * (spec.md §7.1), and a highlight running across three of them is not one
   * correction — it is three, and which words in which of them is a question
   * this window is not entitled to answer.
   */
  fixSelection(): {
    at: string;
    fromChar: number;
    toChar: number;
    words: string;
    fixed: FixMark[];
    printed: string | null;
  } | null {
    const chosen = this.selection();
    // A highlight in another pane is not this pane's words, and neither is no
    // highlight at all. Both are `null` here, which is right — this method is
    // asked *about this pane*.
    if (typeof chosen === "string" || chosen.from !== chosen.to || !this.text) return null;
    const at = this.byId.get(chosen.from);
    if (at === undefined) return null;
    const line = this.lines[at];
    if (!line) return null;
    const letters = Array.from(line.runs.map((run) => run.text).join(""));
    const words = letters.slice(chosen.fromChar, chosen.toChar).join("");
    if (!words.trim()) return null;
    return {
      at: chosen.from,
      fromChar: chosen.fromChar,
      toChar: chosen.toChar,
      words,
      fixed: line.fixed ?? [],
      printed: line.printed ?? null,
    };
  }

  /** The words of the line the reader is standing on, for a report bundle. */
  contextText(): string {
    const here = this.here();
    if (!here || !this.text) return "";
    const at = this.byId.get(here);
    if (at === undefined) return "";
    const line = this.lines[at];
    if (!line) return "";
    return line.runs.map((run) => run.text).join("");
  }

  /** The corrections on the line the reader is standing on. */
  fixesHere(): { at: string; fixed: FixMark[]; printed: string | null } | null {
    const here = this.here();
    if (!here || !this.text) return null;
    const at = this.byId.get(here);
    if (at === undefined) return null;
    const line = this.lines[at];
    if (!line) return null;
    return { at: here, fixed: line.fixed ?? [], printed: line.printed ?? null };
  }

  /**
   * Point at one word of one line, and say where it ended up on the screen.
   *
   * What the OCR queue needs (W21): the reader arrives at a line they have
   * never seen, and the word in question has to be the one their eye lands on.
   * The offsets are the ones Rust worked out — this only draws them.
   */
  markWord(id: string, fromChar: number, toChar: number): DOMRect | null {
    const at = this.byId.get(id);
    if (at === undefined) return null;
    if (at < this.from + 5 || at >= this.to - 5) this.render(at);
    const line = this.body.querySelector<HTMLElement>(`[data-id="${cssEscape(id)}"]`);
    const words = line?.querySelector<HTMLElement>(".line-text");
    if (!line || !words) return null;

    this.quiet = true;
    const row = this.rowOf(id);
    if (row) this.body.scrollTop = row.top - 8;
    else {
      this.body.scrollTop +=
        line.getBoundingClientRect().top - this.body.getBoundingClientRect().top - 8;
    }
    window.setTimeout(() => {
      this.quiet = false;
    }, 120);

    // A range over the characters themselves, so the mark is on the word and
    // not on the line — and so its rectangle is where the box opens.
    const range = charRange(words, fromChar, toChar);
    if (!range) return null;
    const chosen = window.getSelection();
    chosen?.removeAllRanges();
    chosen?.addRange(range);
    return range.getBoundingClientRect();
  }

  /**
   * Mark **every** place a find found, on the lines this pane is holding —
   * and on the ones it comes to hold.
   *
   * The find bar walks one place at a time and there is one of them selected;
   * this is the rest of them, so a reader can see how many there are on the daf
   * in front of them instead of counting pages. Places outside the window are
   * not loaded for the sake of being marked — the count already says how many
   * there are, and loading four hundred lines to draw a word on the last of
   * them would move the reader away from where they are standing — but they
   * are **kept**, and `paint` marks them when the reader scrolls to them.
   *
   * A line is cut where each match is and its text nodes are replaced by the
   * pieces; nothing is moved, so every character keeps the offset a mark, a
   * link and a correction were anchored against. Idempotent because the old
   * marks are lifted first: painting twice must not nest them.
   *
   * `at` is the place a bar is standing on, drawn one shade stronger; `null`
   * where nothing is standing anywhere — a word lit across a page has no
   * *current* one. `by` is who is asking ([`Holder`]): each keeps its own
   * places, and neither can take the other's off the page for good.
   */
  markHeld(places: readonly Stood[], at: number | null = 0, by: Holder = "find"): void {
    this.liftHeld();
    const held = heldBy(places, at);
    if (held) this.holding.set(by, held);
    else this.holding.delete(by);
    this.paintHeld();
  }

  /** Take one holder's marks back off the page, and forget them: lines that
   * load later are not marked for it either. What the other holder has lit,
   * if anything, is what the page shows again. */
  clearHeld(by: Holder = "find"): void {
    this.liftHeld();
    this.holding.delete(by);
    this.paintHeld();
  }

  /** The marks off the page, the places still held. */
  private liftHeld(): void {
    const marks = Array.from(this.body.querySelectorAll("mark.line-hit"));
    if (marks.length === 0) return;
    for (const mark of marks) mark.replaceWith(...Array.from(mark.childNodes));
    // The cut parents the pieces it made; joining them back is what makes the
    // next paint start from one text node per run rather than from a hundred.
    this.body.normalize();
  }

  /** The held places, on these rows — or on every drawn line. */
  private paintHeld(rows?: readonly HTMLElement[]): void {
    const held = this.held;
    if (!held) return;
    const cut = (id: string, row: Element | null): void => {
      const ranges = held.byId.get(id);
      if (!ranges) return;
      const words = row?.querySelector<HTMLElement>(".line-text");
      if (!words) return;
      cutWords(words, ranges, held.current?.id === id ? held.current.span : null);
    };
    // Both paths walk the drawn rows and ask whether each one has a place.
    // The old whole-page path walked **every held place** and queried the
    // document for each — a common word held in thousands of places cost
    // thousands of `querySelector`s to paint the four hundred lines on screen.
    const drawn = rows ?? this.body.querySelectorAll<HTMLElement>(".line");
    for (const row of drawn) {
      if (!row.classList.contains("line")) continue;
      const id = row.dataset.id;
      if (id !== undefined) cut(id, row);
    }
  }

  /**
   * Go to a place in this sefer and put the selection on the words.
   *
   * For the find bar (Ctrl+F). `markWord` already scrolls and selects and is
   * what the correction box uses; the only thing it cannot do is reach a line
   * outside the window the pane is holding, which is most of a sefer. So the
   * lines are loaded first, exactly as `goToId` does it, and then the words are
   * marked.
   */
  async goToWords(id: string, fromChar: number, toChar: number): Promise<boolean> {
    const ticket = this.navigation.begin();
    if (!this.byId.has(id)) {
      const at = await api.seferIndexOf(this.slug, id);
      if (!this.navigation.current(ticket) || at === null) return false;
      for (let tries = 0; tries < 3 && !this.byId.has(id); tries += 1) {
        await this.load(Math.max(0, at - WINDOW / 2), WINDOW);
        if (!this.navigation.current(ticket)) return false;
      }
      if (!this.byId.has(id)) return false;
    }
    return this.markWord(id, fromChar, toChar) !== null;
  }

  /** A word about who this pane is following, in its header. */
  setFollowing(label: string): void {
    let chip = this.element.querySelector<HTMLElement>(".pane-follows");
    if (!chip) {
      chip = el("span", "pane-follows");
      // Before the buttons, not after them: the chip is a word about the
      // reading and the buttons are a block that wraps as a block.
      this.tools.before(chip);
    }
    chip.textContent = label;
  }
}

// Exported for the print sheet, which draws the same lines with the same
// function on purpose: a printer path with its own idea of a line would be a
// second answer to what the sefer says, and the two would drift.
export interface FoldUi {
  folded(key: string): boolean;
  toggle(lineId: string, key: string): void;
}

export function lineElement(line: Line, fold?: FoldUi): HTMLElement[] {
  // A line of your own .ksav knows what it is — a footnote, a list item, a row
  // of a table, a block quote — and is drawn as that rather than as one more
  // paragraph. Nothing else in the corpus has these kinds, so nothing else
  // changes shape (W29).
  // A missing kind is `text`, and a missing style is `plain`: both are left off
  // the wire because nearly every line and nearly every run is one of them, and
  // opening the largest sefer on the shelf hands this window megabytes of JSON
  // before it can draw a word. See `girsa_app::view::Line::kind`.
  const kind = line.kind ?? "text";
  const row = el("p", kind === "text" ? "line" : `line is-${kind}`);
  row.dataset.id = line.id;
  row.dataset.address = line.address;
  const label = el("span", "line-address");
  label.textContent = line.address;
  const words = el("span", "line-text");
  if (kind === "row") {
    // The cells arrive tab-separated, which is what a column boundary is in
    // every plain rendering of a table. Split here rather than on the Rust
    // side: the boundary is a fact about the text and the columns are a fact
    // about the page.
    const cells = line.runs
      .map((r) => r.text)
      .join("")
      .split("	");
    for (const cell of cells) {
      const box = el("span", "line-cell");
      box.textContent = cell;
      words.append(box);
    }
  } else if (line.opens) {
    // The siman's own title, which the corpus keeps **inside** the first se'if
    // — see `girsa_app::display::opens_a_siman`. Drawn as its own block above
    // the words instead of running into them, which is what a printed Shulchan
    // Arukh does and what this window did not: siman א of Yoreh De'ah read
    // *"who is fit to shlacht, and it has 14 se'ifim: everyone may shlacht…"*
    // as one sentence.
    //
    // **Wrapped, not moved.** Every run is still here, in order, so the
    // characters a mark, a link or a correction were anchored against are
    // exactly where they were — `spanIn` counts `.line-text` from its start,
    // and lifting the title out of it would shift every offset in the se'if by
    // the length of the title.
    const title = el("span", "line-opens");
    title.append(...line.runs.slice(0, line.opens).map(runElement));
    words.append(title, ...line.runs.slice(line.opens).map(runElement));
  } else {
    words.append(...line.runs.map(runElement));
  }
  row.append(label, words);
  if (line.fixed?.length) row.append(fixMark(line));
  if (kind === "heading" && !line.above && fold) {
    row.append(foldButton(line.id, headingKey(line), fold));
  }
  if (!line.above) return [row];
  return [aboveElement(line.above, line.id, fold, headingKey(line)), row];
}

/** The triangle that folds a heading, and what it is called in both states. */
function foldButton(lineId: string, key: string, fold: FoldUi): HTMLElement {
  const folded = fold.folded(key);
  const name = say(folded ? "unfoldHeading" : "foldHeading");
  const control = glyph(folded ? "▸" : "▾", name, (event) => {
    event.stopPropagation();
    fold.toggle(lineId, key);
  });
  control.classList.add("line-fold");
  control.title = say(folded ? "unfoldHeadingWhy" : "foldHeadingWhy");
  control.setAttribute("aria-expanded", String(!folded));
  return control;
}

/**
 * What contains a line, said once, above it.
 *
 * `פרק ד'` at the head of the perek instead of in front of all six of its
 * mishnayos. Rust decides both *what* it says and *whether* it says it — see
 * `sending::printed_address_split_in` and `view::only_when_it_changes` — and
 * this only puts it on the page.
 *
 * Its own element rather than part of the row: a `.line` is a flex box with a
 * margin and words in it, and a heading inside that box is a third column
 * fighting the other two for the width. That fight is the defect this whole
 * change is about — `פרק ד משנה א` in a `3.4em` gutter, with the words starting
 * wherever it happened to end.
 */
function aboveElement(said: string, id: string, fold?: FoldUi, key?: string): HTMLElement {
  const head = el("p", "line-above");
  head.dataset.headFor = id;
  if (fold && key) head.append(foldButton(id, key, fold));
  const words = el("span", "line-above-text");
  words.textContent = said;
  head.append(words);
  return head;
}

/**
 * The mark on a line a correction touched (spec.md §7.1).
 *
 * Two shapes, because they are two different statements: a scanning error that
 * has been repaired, and a variant that is only noted. A reader has to be able
 * to tell at a glance whether the words in front of them are the printed ones.
 */
function fixMark(line: Line): HTMLElement {
  const fixed = line.fixed ?? [];
  const applied = fixed.filter((f) => f.applied);
  const mark = el("span", applied.length > 0 ? "line-fix" : "line-fix is-noted");
  mark.textContent = applied.length > 0 ? "✓" : "≠";
  const said = fixed
    .map((f) => {
      const claim = f.kind === "ocr" ? say("fixWasFixed") : say("fixKindGirsa");
      const state = f.applied ? "" : say("fixNotApplied");
      const who = f.source ? ` · ${f.source}` : f.who ? ` · ${f.who}` : "";
      return `${claim}${state}: ${f.was} ← ${f.now}${who}`;
    })
    .join("\n");
  mark.title = line.printed
    ? `${said}\n${say("fixAsPrinted")}: ${line.printed}`
    : said;
  return mark;
}

/** One run of words. Built as elements, never as a string of HTML — the text
 * comes out of a file and nothing that came out of a file is put into the
 * document as markup. */
function runElement(run: Run): Node {
  const style = run.style ?? "plain";
  if (style === "break") return document.createElement("br");
  if (style === "plain" && !run.cite) return document.createTextNode(run.text);
  const node = document.createElement("span");
  // A citation in your own writing (W19). A `<span>` and not a `<button>`: this
  // sits inside the flow of a sentence, and a button there breaks the line box,
  // takes tab focus away from the reading pane, and — the one that matters —
  // stops a reader dragging a selection across it to quote the line. `charRange`
  // walks text nodes, so wrapping words in a span leaves highlighting alone.
  if (run.cite) {
    node.classList.add("run-cite");
    node.dataset.cite = run.cite;
    node.title = run.cite;
  }
  if (style === "opening") node.classList.add("run-opening");
  if (style === "quiet") node.classList.add("run-quiet");
  node.textContent = run.text;
  return node;
}

/**
 * A range over characters `from..to` of a line's words.
 *
 * Walked over the text nodes, because a line is runs and `<br>`s rather than
 * one string — the same reason `offsetIn` asks the document rather than adding
 * up lengths.
 *
 * # Two currencies, converted at this one door
 *
 * `from` and `to` count **characters** — Rust's coordinate, what `Shown`
 * produced and what a copy counts. A DOM boundary counts **UTF-16 units**, and
 * the two are equal only while every character fits in one unit. One astral
 * character anywhere before it shifted every later highlight, correction
 * offset and copied range by one. Node lengths are converted to characters for
 * the accounting, and each boundary's within-node offset goes back through
 * [`utf16Offset`], which is what `setStart`/`setEnd` actually take.
 */
function charRange(words: HTMLElement, from: number, to: number): Range | null {
  const walker = document.createTreeWalker(words, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  let seen = 0;
  let started = false;
  let node = walker.nextNode();
  while (node) {
    const text = node.textContent ?? "";
    const characters = [...text].length;
    if (!started && seen + characters >= from) {
      range.setStart(node, utf16Offset(text, from - seen));
      started = true;
    }
    if (started && seen + characters >= to) {
      range.setEnd(node, utf16Offset(text, to - seen));
      return range;
    }
    seen += characters;
    node = walker.nextNode();
  }
  return started ? range : null;
}

/**
 * Replace one line's text nodes with the same words, cut at `ranges`.
 *
 * Walked per text node, like [`charRange`], because a line is runs and `<br>`s
 * rather than one string. Which letters of which node are marked is
 * [`cutRuns`]'s answer; this only puts the pieces where the node was.
 */
function cutWords(
  words: HTMLElement,
  ranges: readonly (readonly [number, number])[],
  current: readonly [number, number] | null,
): void {
  const walker = document.createTreeWalker(words, NodeFilter.SHOW_TEXT);
  // `globalThis.Text` and not `Text`: this file imports a `Text` of its own
  // (the wire type of a drawn run), and the one that has `replaceWith` is the
  // document's.
  const texts: globalThis.Text[] = [];
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    if (node instanceof globalThis.Text) texts.push(node);
  }
  // Collected first, then cut: `replaceWith` inside a live walk walks a tree
  // that is changing under it, and the second mark of a line would land on a
  // node the first one has already split.
  const cut = cutRuns(
    texts.map((text) => text.textContent ?? ""),
    ranges,
    current,
  );
  texts.forEach((text, i) => {
    const pieces = cut[i];
    if (!pieces) return;
    text.replaceWith(
      ...pieces.map((piece) => {
        if (!piece.hit) return document.createTextNode(piece.text);
        const mark = document.createElement("mark");
        mark.className = piece.at ? "line-hit is-at" : "line-hit";
        mark.textContent = piece.text;
        return mark;
      }),
    );
  });
}

/** The UTF-16 offset of the `characters`th character of `text`. */
function utf16Offset(text: string, characters: number): number {
  if (characters <= 0) return 0;
  let units = 0;
  let seen = 0;
  for (const ch of text) {
    if (seen >= characters) break;
    seen += 1;
    units += ch.length;
  }
  return units;
}

function addressOf(line: HTMLElement): string {
  return line.dataset.address ?? "";
}

/** The `.line` a node sits inside, if it is inside one. */
function lineOf(node: Node): HTMLElement | null {
  const element = node.nodeType === Node.TEXT_NODE ? node.parentElement : (node as HTMLElement);
  return element?.closest<HTMLElement>(".line") ?? null;
}

/**
 * How many characters into a line's words a selection boundary is.
 *
 * Measured by asking the document, rather than by walking the runs and adding
 * up lengths: a range from the start of `.line-text` to the boundary knows
 * about every node between them, including the `<br>` a break run draws, and
 * cannot drift from what is on the screen.
 */
function offsetIn(line: HTMLElement, container: Node, offset: number): number | null {
  const words = line.querySelector<HTMLElement>(".line-text");
  if (!words) return null;
  if (!words.contains(container)) {
    // The boundary is in the margin label, or on the line element itself —
    // which is what a triple-click gives. Either way it means *this end of the
    // line*, and which end is told by where the other one is.
    return container === line && offset > 0 ? [...(words.textContent ?? "")].length : 0;
  }
  const upTo = document.createRange();
  upTo.setStart(words, 0);
  upTo.setEnd(container, offset);
  // Characters, not UTF-16 units — this number goes to Rust, whose spans,
  // corrections and copy counts are all in characters. Equal until one astral
  // character shifts every offset after it by one.
  return [...upTo.toString()].length;
}

function el(tag: string, className: string): HTMLElement {
  const node = document.createElement(tag);
  node.className = className;
  return node;
}

/** A segment id carries `:` and `#`, which are CSS selector syntax.
 *
 * Exported for the chain, which finds a hop's row again when the words for it
 * arrive and has the same ids to escape. One escaper: a second one written
 * beside it is a second answer to *which characters are syntax*. */
export function cssEscape(value: string): string {
  return CSS.escape(value);
}
