// The window into a sefer stops growing.
//
// > *"Mishnah Berurah, 17,418 segments, scrolled to its end in rounds of sixty
// > jumps: 400 lines in the document on opening, 6,100 after 60, **17,418**
// > after 240 — 52,618 nodes. `pane.ts` bounds only the first render."*
//
// The header of `pane.ts` said, and had said since it was written, that a
// *window of lines around where the reader is* goes into the document. It was
// true of the first screen. `extend()` appended and prepended and nothing ever
// removed a line, so the sentence described the opening moment of a reading
// session and nothing after it.
//
// Which is why the arithmetic is a function now rather than four `Math.min`s
// spread through a method that also touches the DOM. **How big does this get**
// has an answer, the answer is checkable without a browser, and the way this
// went unnoticed for as long as it did is that nothing could ask.
//
// The assertions below name no ceiling. The finding is not *the number should
// be a thousand* — it is that there is a number at all, so what is tested is
// that the span after two hundred and forty edges is the span after twenty,
// which is false for any window that only ever grows and true for every
// bounded one whatever the bound.

import { readFileSync } from "node:fs";

import { check, ok } from "./harness.mjs";
import {
  Navigation,
  added,
  byLine,
  cutRuns,
  foldedRows,
  framedAt,
  grown,
  headingKey,
  nextPlace,
  topRowAt,
} from "../.tmp-test/pane.mjs";

/** Mishnah Berurah, which is the sefer the audit sat with. */
const MISHNAH_BERURAH = 17_418;

const span = (w) => w.to - w.from;

export function run() {
  // ----------------------------------------- the scroll frame reads no layout
  //
  // The bug the arithmetic above exists for: `scrolled()` called
  // `getBoundingClientRect()` on a probe per binary-search step after the
  // address label had been rewritten, forcing a layout of hundreds of lines of
  // Hebrew on every frame a trackpad moved. A guard reads the method itself, so
  // a later edit that reaches for layout mid-scroll is red before it ships.
  const pane = readFileSync(new URL("../src/pane.ts", import.meta.url), "utf8");
  const from = pane.indexOf("private scrolled(): void {");
  const to = pane.indexOf("  /** Put one line's address in the header", from);
  const scrolled = from >= 0 && to > from ? pane.slice(from, to) : "";
  ok("scrolled() is still the method this guard reads", scrolled.length > 0);
  check(
    "the scroll frame reads no layout",
    ["getBoundingClientRect", "scrollHeight", "clientHeight"].filter((word) => scrolled.includes(word)),
    [],
  );

  // ----------------------------------------- which line the reader is on
  //
  // The scroll frame used to read `getBoundingClientRect()` on a probe per
  // binary-search step, so every scroll frame forced a layout of the whole
  // pane. The positions are measured when the DOM changes and the frame asks
  // this pure question of them.
  const rowSpans = [
    { bottom: 40 },
    { bottom: 90 },
    { bottom: 140 },
    { bottom: 190 },
  ];
  check("the first line whose bottom is in view is the answer", topRowAt(rowSpans, 0), 0);
  check("a target inside the second line finds the second", topRowAt(rowSpans, 60), 1);
  check("a target on a boundary belongs to the line below it", topRowAt(rowSpans, 90), 2);
  check("past the end there is no answer", topRowAt(rowSpans, 200), -1);
  check("no rows is no answer", topRowAt([], 0), -1);

  // ------------------------------------------------ folding headings (#104)
  const page = [
    { id: "1", address: "א", kind: "heading" },
    { id: "2", address: "ב" },
    { id: "3", address: "ג" },
    { id: "4", address: "ד", kind: "heading" },
    { id: "5", address: "ה" },
  ];
  check("an unfolded heading leaves every line on the page", foldedRows(page, 0, 5, new Set()).map((r) => r.row), [true, true, true, true, true]);
  check("a folded heading stays and its body goes", foldedRows(page, 0, 5, new Set(["line:1"])).map((r) => [r.index, r.row]), [[0, true], [3, true], [4, true]]);
  const above = [
    { id: "1", address: "1", above: "פרק ד" },
    { id: "2", address: "2" },
    { id: "3", address: "3", above: "פרק ה" },
    { id: "4", address: "4" },
  ];
  const folded = foldedRows(above, 0, 4, new Set([headingKey(above[0])]));
  check("folding an above heading keeps its heading and hides its body", folded.map((r) => [r.index, r.above, r.row]), [[0, true, false], [2, true, true], [3, false, true]]);
  check("a seam alone knows whether the heading above is folded", foldedRows(above, 1, 4, new Set(["above:פרק ד"])).map((r) => r.index), [2, 3]);
  const headingAbove = [
    { id: "1", address: "1", above: "פרק ד", kind: "heading" },
    { id: "2", address: "2" },
  ];
  check(
    "a heading with text above stays an anchor even while folded",
    foldedRows(headingAbove, 0, 2, new Set([headingKey(headingAbove[0])])).map((r) => [r.index, r.above, r.row]),
    [[0, false, true]],
  );
  check("folding a heading keeps every following section until the next heading", foldedRows(above, 2, 4, new Set(["above:פרק ד"])).map((r) => [r.index, r.above, r.row]), [[2, true, true], [3, false, true]]);
  check("a folded heading is remembered by its readable title across a seam", headingKey(above[0]), "above:פרק ד");


  // ------------------------------------------------ it stops (the finding)
  //
  // Two hundred and forty edges, which is what the sitting did.
  let at = { from: 0, to: 400 };
  const spans = [];
  for (let i = 0; i < 240; i += 1) {
    at = grown(at, "down", MISHNAH_BERURAH);
    spans.push(span(at));
  }
  check("the page after 240 edges is the page after 20", spans[239], spans[19]);
  ok("and it is a fraction of the sefer", spans[239] < MISHNAH_BERURAH / 10);
  ok(
    "the span never exceeded that anywhere on the way",
    spans.every((n) => n <= spans[239]),
  );

  // The reader can still reach the end of it. A bound that stops the scroll is
  // not a bound, it is a wall.
  check("the end of the sefer is still reachable", at.to, MISHNAH_BERURAH);
  // And once there, asking again changes nothing — `extend` leans on this to
  // stop, so a reader parked on the last line is not re-rendering every frame.
  check("at the end it asks for the same page", grown(at, "down", MISHNAH_BERURAH), at);

  // ------------------------------------------ the newest destination wins (#98)
  //
  // Opening a sefer starts a lookup for the remembered place; clicking the
  // table of contents starts another before the first answer arrives. The pane
  // used to draw whichever answer landed last, which put the old place back
  // over the click. A ticket makes every older answer drop.
  {
    const nav = new Navigation();
    const open = nav.begin();
    const click = nav.begin();
    check("a table-of-contents click supersedes the remembered-place lookup", nav.current(click), true);
    check("and the older lookup is dropped when it answers", nav.current(open), false);
    check("a second click supersedes the first", nav.current(nav.begin()), true);
    check("and the first click is then dropped", nav.current(click), false);
  }

  // ---------------------------------------------- it never eats what it drew
  //
  // The property that makes the ceiling safe rather than merely small. Growing
  // down draws `[have.to, want.to]` and trims to `want.from`; if the ceiling
  // were tight enough that `want.from` landed past `have.to`, an edge would
  // append three hundred lines and immediately take them off again.
  let walking = { from: 0, to: 400 };
  let ate = 0;
  for (let i = 0; i < 240; i += 1) {
    const next = grown(walking, "down", MISHNAH_BERURAH);
    if (next.from > walking.to) ate += 1;
    walking = next;
  }
  check("no edge trims into the lines it has just drawn", ate, 0);

  let back = { from: MISHNAH_BERURAH - 400, to: MISHNAH_BERURAH };
  ate = 0;
  for (let i = 0; i < 240; i += 1) {
    const next = grown(back, "up", MISHNAH_BERURAH);
    if (next.to < back.from) ate += 1;
    back = next;
  }
  check("nor going the other way", ate, 0);
  check("and the start of the sefer is reachable", back.from, 0);
  check("at the start it asks for the same page", grown(back, "up", MISHNAH_BERURAH), back);
  check("turning back holds the same span", span(back), spans[239]);

  // ------------------------------------------------- and a small sefer is left alone
  //
  // `Math.max(have.from, to - KEEP)` rather than a subtraction, so a sefer that
  // fits under the ceiling is never trimmed — Eichah is 154 segments and its
  // first line must still be on the page when the reader reaches its last.
  let small = { from: 0, to: 154 };
  for (let i = 0; i < 10; i += 1) small = grown(small, "down", 154);
  check("a sefer shorter than the ceiling keeps its first line", small.from, 0);
  check("and its last", small.to, 154);

  // ------------------------------- and an edge only paints what it added
  //
  // The finding one layer below the one above. The page stopped growing, and
  // `paint()` — highlights, and the mefarshim marker on every line — still
  // walked **every line drawn so far** on every edge, so the work of adding to
  // the page grew with how long the reader had been sitting there. `grown` says
  // how much page there is; this says how much of it an edge has to touch.
  let held = { from: 0, to: 400 };
  let wholeWindow = 400; // what the old paint() walked, over the whole sitting
  let onlyAdded = 400; // and what the scoped one walks
  let wrong = null;
  for (let i = 0; i < 240 && wrong === null; i += 1) {
    const next = grown(held, "down", MISHNAH_BERURAH);
    const fresh = added(held, next);
    // A step, or what is left of the sefer — and never the window it is
    // standing in. It begins where the page ended, so an edge cannot re-do the
    // seven hundred lines it was already holding.
    if (span(fresh) > 300) wrong = `edge ${i + 1} painted ${span(fresh)} lines`;
    else if (fresh.from !== held.to) {
      wrong = `edge ${i + 1} began at ${fresh.from}, where the page ended at ${held.to}`;
    }
    onlyAdded += span(fresh);
    held = next;
    wholeWindow += span(held);
  }
  check("an edge paints the step it added, and nothing it was already holding", wrong, null);
  ok(`240 edges cost ${onlyAdded} row visits, not ${wholeWindow}`, onlyAdded * 3 <= wholeWindow);
  // The lines past the first window are reached exactly once between them,
  // which is the whole claim: an edge costs what it adds.
  check("every line after the first window is painted once", onlyAdded - 400, MISHNAH_BERURAH - 400);

  // The same going the other way, because `added` reads a different end of the
  // window there.
  let turning = { from: MISHNAH_BERURAH - 400, to: MISHNAH_BERURAH };
  let up = 0;
  wrong = null;
  for (let i = 0; i < 240; i += 1) {
    const next = grown(turning, "up", MISHNAH_BERURAH);
    // The start of the sefer, where `extend` returns without drawing anything.
    if (next.from === turning.from && next.to === turning.to) break;
    const fresh = added(turning, next);
    if (fresh.to !== turning.from) wrong = `back edge ${i + 1} drew past where the page began`;
    else if (span(fresh) > 300) wrong = `back edge ${i + 1} drew ${span(fresh)} lines`;
    up += span(fresh);
    turning = next;
  }
  check("turning back draws the lines above it and no others", wrong, null);
  check("and reaches all of them", up, MISHNAH_BERURAH - 400);
  // An edge that changes nothing adds nothing, which is what makes a reader
  // parked at an end cheap rather than the opposite.
  check(
    "a window that cannot move adds no lines",
    added(held, held),
    { from: held.to, to: held.to },
  );

  // ------------------------ and two hundred highlights are grouped once
  //
  // The old paint asked `querySelector` about **one id per mark**, so repainting
  // one line cost a walk of every highlight the reader had ever made. Grouped,
  // asking about two lines out of twenty is a lookup of two keys.
  const marks = [];
  for (let i = 0; i < 200; i += 1) {
    marks.push({ id: `m${i}`, at: `seg-${i % 20}`, span: [i, i + 3], was: "" });
  }
  const grouped = byLine(marks);
  check("twenty lines hold two hundred highlights", grouped.size, 20);
  check("and each line answers with its own", grouped.get("seg-0").length, 10);
  check("none of them lost", [...grouped.values()].flat().length, 200);
  ok(
    "a line nobody marked answers with nothing rather than a walk",
    grouped.get("seg-999") === undefined,
  );

  // A window that has not yet grown to the ceiling is not trimmed either: the
  // first edge a reader reaches must widen the page, not slide it.
  const first = grown({ from: 0, to: 400 }, "down", MISHNAH_BERURAH);
  check("the first edge widens the page rather than sliding it", first.from, 0);
  ok("which means it drew more than it had", span(first) > 400);

  // --- the next place of yours to go to (A15) --------------------------------
  //
  // > *"a way to leave a mark in a sefer — like here is my place, so it is
  // > visible and jumpable (many should be available)."*
  //
  // *Many* is the whole shape of this: the answer is **next**, not *the* place,
  // so four marks in Mishnah Berurah are four presses. And it wraps, because a
  // reader at the end of the sefer pressing it means *the next one* and there is
  // one — at the top. A key that silently does nothing is a key they conclude is
  // not bound.
  check("the next mark after where you are", nextPlace([4, 90, 300], 4), 90);
  check("…and standing before all of them, the first", nextPlace([4, 90, 300], 0), 4);
  check("…past the last of them, back to the first", nextPlace([4, 90, 300], 900), 4);
  check("exactly on one is not that one again", nextPlace([4, 90, 300], 90), 300);
  // The marks arrive in whatever order the panel holds them; *next* is a
  // question about reading order, so they are sorted here rather than trusted.
  check("out of order is still in order", nextPlace([300, 4, 90], 5), 90);
  check("one mark, and you are on it: it wraps to itself", nextPlace([7], 7), 7);
  check("no marks at all is the one honest nothing", nextPlace([], 3), null);

  // --- every place on the page, not only the one the bar stands on (#48) -----
  //
  // The bar walked a list and put a browser selection on one place at a time,
  // which is *these letters are chosen* and not *these are the places your word
  // is said*. Four hits on a daf and the reader could see one of them.
  //
  // The cut is in **characters**, because that is the coordinate Rust hands over
  // (`Shown` counts characters, `Marker::marks` returns byte spans into the
  // indexed text, and the two are different numbers); a version that sliced by
  // index would move every mark after the first astral character.
  const word = "אבג";
  const said = `${word} דהו ${word} זחט`;
  const hit = (text) => ({ text, hit: true });
  const rest = (text) => ({ text, hit: false });
  check("no matches: the line is the line", framedAt(said, []), [rest(said)]);
  check(
    "two matches cut the line into five",
    framedAt(said, [
      [0, 3],
      [8, 11],
    ]),
    [hit(word), rest(" דהו "), hit(word), rest(" זחט")],
  );
  check(
    "a match at the start",
    framedAt(said, [[0, 3]]),
    [hit(word), rest(" דהו אבג זחט")],
  );
  check("a match to the very last letter", framedAt(word, [[0, 3]]), [hit(word)]);
  // Touching ranges are one run: a `<mark>` inside a `<mark>` is one background
  // on another and reads as a shade nobody chose.
  check("two ranges that touch are one mark", framedAt(word, [[0, 1], [1, 3]]), [
    hit(word),
  ]);
  check(
    "…and overlapping ones extend it rather than nesting",
    framedAt("אבגדה", [
      [0, 3],
      [2, 5],
    ]),
    [hit("אבגדה")],
  );
  // A range that is backwards, empty, or off the end of the text is not a mark
  // on the wrong letters: it is not a mark.
  check("backwards, empty and past the end are dropped", framedAt(word, [
    [2, 1],
    [1, 1],
    [9, 12],
  ]), [rest(word)]);
  check("a range that runs past the end stops at the end", framedAt(word, [[1, 99]]), [
    rest("א"),
    hit("בג"),
  ]);
  // Characters, not UTF-16 units: `𝄞` is two units and one character, and a cut
  // that counted units would mark `בא` where the match is `𝄞`.
  const strange = `𝄞${word}`;
  check("an astral character shifts nothing", framedAt(strange, [[1, 2]]), [
    rest("𝄞"),
    hit("א"),
    rest("בג"),
  ]);

  // --- …on a line that is more than one run (#48) ---------------------------
  //
  // A line is not one string. The dibur hamatchil is a run of its own, a quiet
  // aside is another, and each is a text node holding a window of the line's
  // characters. `framedAt` was tested on one string and the walk that feeds it
  // one node at a time was not tested at all, which is where both of these
  // were: a reader who searched for the word a Rashi opens with saw every
  // place marked except the ones that were the dibur hamatchil itself.
  const marked = (text) => ({ text, hit: true, at: false });
  const plain = (text) => ({ text, hit: false, at: false });
  check(
    "a match that is the whole of a run is marked",
    cutRuns(["ברישא", " תני דערבית"], [[0, 5]], null),
    [[marked("ברישא")], null],
  );
  check(
    "a line that is nothing but the word is marked",
    cutRuns(["ברישא"], [[0, 5]], null),
    [[marked("ברישא")]],
  );
  // `מאימתי קו|רין את שמע`: the match is `קורין`, characters 7..12, and the run
  // boundary falls after its second letter.
  check(
    "a match that crosses two runs is marked in both",
    cutRuns(["מאימתי קו", "רין את שמע"], [[7, 12]], null),
    [
      [plain("מאימתי "), marked("קו")],
      [marked("רין"), plain(" את שמע")],
    ],
  );
  check(
    "…and across three, the middle one whole",
    cutRuns(["אב", "גד", "הו"], [[1, 5]], null),
    [[plain("א"), marked("ב")], [marked("גד")], [marked("ה"), plain("ו")]],
  );
  check(
    "a run no match touches is left exactly as it is",
    cutRuns(["אבג ", "דהו"], [[0, 3]], null),
    [[marked("אבג"), plain(" ")], null],
  );
  // The place the bar is standing on is one shade stronger, and it is told
  // apart by where it is on the line rather than by which node it is in.
  const standing = (text) => ({ text, hit: true, at: true });
  check(
    "the bar's own place is the one marked as standing",
    cutRuns(["אבג דהו ", "אבג"], [[0, 3], [8, 11]], [8, 11]),
    [[marked("אבג"), plain(" דהו ")], [standing("אבג")]],
  );
  check(
    "…in every run it crosses",
    cutRuns(["מאימתי קו", "רין"], [[7, 12]], [7, 12]),
    [[plain("מאימתי "), standing("קו")], [standing("רין")]],
  );
}
