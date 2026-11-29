// A word, and every place it is said (#48).
//
// # What it is
//
// The third question a reader asks about words, and the one the other two
// cannot answer. The find bar (Ctrl+F) answers *where is this next*, one place
// at a time, inside one sefer. The search answers *what is most like this*,
// ranked, a page at a time. This answers *every place this word is said*: all
// of them, in the order the shelf holds them, with a count that is the count.
//
// It opens from a word the reader has highlighted, and does two things at once
// that are one answer: the word is lit wherever it stands in the sefer in front
// of them (`PaneView.markHeld`, which `main.ts` drives), and this column lists
// the places — the whole shelf, or that one sefer.
//
// # What it does not decide
//
// Anything. What one word is, what counts as that word, how many places are
// listed, what order they come in and how much of each line is shown are all
// answered in Rust (`girsa_search::concordance`, `girsa_app::inside::said`,
// `girsa_app::enough::around`) and argued there. This draws what came back and
// says the count in the window's words.

import { api, type Concordance, type SaidPlace } from "./api.ts";
import { about, button, shut } from "./controls.ts";
import { dock, undock, wideAs } from "./dock.ts";
import { Latest } from "./latest.ts";
import { fill, say } from "./say.ts";
import { landingOf, runs } from "./search.ts";
import { clearTrouble, sayTrouble } from "./trouble.ts";

/** Where to count: the sefer the reader is in, or the whole shelf. */
export type Scope = "here" | "shelf";

/** Open a sefer at one of the places, in the tab the keys asked for. */
type Opened = (place: SaidPlace, where: "tab" | "here" | "fresh") => void;

/**
 * The count, in the window's words.
 *
 * Three numbers and none of them is `places.length`: how many places there
 * are, how many seforim they are spread over, and — only while the list is
 * shorter than the count — how many are on the page so far. A reader shown
 * `500` beside a word the shelf says nine thousand times has been told there
 * are five hundred.
 *
 * Zero is a sentence of its own rather than `0 places`, and it is a different
 * sentence in one sefer than on the shelf: *not in this sefer* sends a reader
 * to widen, *in no sefer* sends them to the search.
 */
export function countSaid(
  found: Concordance,
  scope: Scope,
  listed: number = found.places.length,
): string {
  const parts: string[] = [];
  if (found.total === 0) {
    parts.push(say(scope === "here" ? "concordanceNoneHere" : "concordanceNone"));
  } else {
    const places =
      found.total === 1
        ? say("concordanceOnePlace")
        : fill("concordancePlaces", { count: found.total.toLocaleString("he-IL") });
    const where =
      scope === "here"
        ? say("concordanceInThisSefer")
        : found.seforim === 1
          ? say("concordanceInOneSefer")
          : fill("concordanceInSeforim", { count: found.seforim.toLocaleString("he-IL") });
    parts.push(`${places} ${where}`);
  }
  // Said whether or not anything was found: *no sefer says `ויאמר`* is the
  // answer to a different question than *no sefer says `וַיֹּאמֶר`*, and a
  // reader who got zero most needs to know which was asked.
  if (!found.as_typed) parts.push(fill("concordanceIndexed", { form: found.indexed }));
  // `listed` and not the length of the last answer: the list is asked for a
  // stretch at a time and this is how many are on the page altogether.
  if (listed < found.total) {
    parts.push(fill("concordanceCut", { shown: listed.toLocaleString("he-IL") }));
  }
  return parts.join(" · ");
}

/**
 * How many places are not on the page yet — what the button at the foot of the
 * list says, and whether there is a button at all.
 *
 * Zero when the engine says there is no stretch after this one (`next` is
 * `null`), whatever the arithmetic says: an index that changed under a reader
 * can leave the count ahead of the places, and a button that asked again from
 * the same place for ever would be worse than a count that is one out.
 */
export function leftOf(found: Concordance, listed: number): number {
  if (found.next === null) return 0;
  return Math.max(0, found.total - listed);
}

/** One sefer's share of a list: its name once, and its places under it. */
export interface Group {
  work: string;
  title: string;
  places: SaidPlace[];
}

/**
 * The places, with each sefer named once.
 *
 * They arrive in the shelf's order, so one sefer's places are already together;
 * this only notices where the sefer changes. Forty rows of Berakhot that each
 * begin `ברכות` are forty rows whose first word tells a reader nothing — the
 * same finding as the links panel's seventy-eight rows of one sefer's name.
 *
 * Not sorted and not merged across a gap: a sefer that came back in two
 * stretches is drawn as two, because reordering here would be this window
 * deciding what order a concordance is in.
 */
export function bySefer(places: readonly SaidPlace[]): Group[] {
  const groups: Group[] = [];
  for (const place of places) {
    const last = groups[groups.length - 1];
    if (last && last.work === place.work) last.places.push(place);
    else groups.push({ work: place.work, title: place.title, places: [place] });
  }
  return groups;
}

export class ConcordanceView {
  readonly element: HTMLElement;
  private readonly word: HTMLElement;
  private readonly count: HTMLElement;
  private readonly note: HTMLElement;
  private readonly here: HTMLButtonElement;
  private readonly shelf: HTMLButtonElement;
  private readonly list: HTMLElement;
  /** The word being asked about, as the sefer writes it. */
  private asked: string | null = null;
  /** The sefer it was highlighted in — what *in this sefer* means. */
  private within: string | null = null;
  private scope: Scope = "shelf";
  private opened: Opened | null = null;
  private closed: (() => void) | null = null;
  /** Every place on the page so far, in reading order: the stretches the
   * engine has handed over, end to end. */
  private listed: SaidPlace[] = [];
  /** The answer the count is read from — the newest stretch's, since the
   * counts on every stretch are about the whole list. */
  private found: Concordance | null = null;
  /** Two asks can be in flight — the scope changed mid-answer — and only the
   * newest may draw. See `latest.ts`. */
  private readonly draws = new Latest();

  get isOpen(): boolean {
    return this.element.classList.contains("is-open");
  }

  /** The word this is open on, for the panes that are drawn while it is. */
  get form(): string | null {
    return this.isOpen ? this.asked : null;
  }

  constructor() {
    this.element = document.createElement("section");
    this.element.className = "concordance";
    this.element.setAttribute("aria-label", say("concordanceTitle"));

    const head = document.createElement("header");
    head.className = "concordance-head";
    const title = document.createElement("span");
    title.className = "concordance-title";
    title.textContent = say("concordanceTitle");
    this.word = document.createElement("bdi");
    this.word.className = "concordance-word";
    head.append(title, this.word, shut(() => this.close()));

    const scope = document.createElement("div");
    scope.className = "concordance-scope";
    scope.setAttribute("role", "group");
    scope.setAttribute("aria-label", say("concordanceScopeWhy"));
    this.shelf = button(say("wholeShelf"), say("concordanceScopeWhy"), () => this.countIn("shelf"));
    this.here = button(say("concordanceInThisSefer"), say("concordanceScopeWhy"), () =>
      this.countIn("here"),
    );
    scope.append(this.shelf, this.here);

    this.count = document.createElement("p");
    this.count.className = "concordance-count";
    // Announced, because the count *is* the answer and it arrives after the
    // panel does.
    this.count.setAttribute("role", "status");
    this.note = document.createElement("div");
    this.note.className = "concordance-note";
    this.list = document.createElement("div");
    this.list.className = "concordance-list";
    this.element.append(head, about(say("concordanceWhy")), scope, this.count, this.note, this.list);
  }

  /** What opening a place means — which tab is the window's business. */
  onOpen(opened: Opened): void {
    this.opened = opened;
  }

  /** What to do when this closes: the marks it had lit come off the page. */
  onClose(closed: () => void): void {
    this.closed = closed;
  }

  /**
   * Open on a word, highlighted in `within`.
   *
   * The whole shelf first, because that is the question the key asks — the
   * sefer in front of the reader is already answering for itself, lit.
   */
  async show(form: string, within: string): Promise<void> {
    this.asked = form;
    this.within = within;
    this.scope = "shelf";
    this.word.textContent = form;
    this.element.classList.add("is-open");
    // Docked, not laid over the reading: the page is half of the answer.
    dock("concordance", wideAs("--concordance-wide"));
    await this.ask();
  }

  close(): void {
    if (!this.isOpen) return;
    this.element.classList.remove("is-open");
    undock("concordance");
    // An answer still on its way is for a panel that is no longer there.
    this.draws.take();
    this.asked = null;
    this.listed = [];
    this.found = null;
    this.closed?.();
  }

  private async countIn(scope: Scope): Promise<void> {
    if (scope === this.scope) return;
    this.scope = scope;
    await this.ask();
  }

  private async ask(): Promise<void> {
    const form = this.asked;
    if (form === null) return;
    const scope = this.scope;
    this.shelf.setAttribute("aria-pressed", String(scope === "shelf"));
    this.here.setAttribute("aria-pressed", String(scope === "here"));
    this.count.textContent = say("linksReading");
    this.note.replaceChildren();
    clearTrouble(this.note);
    const ticket = this.draws.take();
    try {
      const found = await api.concordance(form, scope === "here" ? this.within : null);
      if (!ticket.current()) return;
      this.listed = found.places;
      this.took(found);
    } catch (e) {
      if (!ticket.current()) return;
      // No index, a phrase, a sefer that is not on the shelf. Said in the
      // panel, where the count would have been — a column that opened and
      // stayed empty reads as *this word is said nowhere*.
      this.count.textContent = "";
      this.listed = [];
      this.found = null;
      this.list.replaceChildren();
      sayTrouble(this.note, e, "general");
    }
  }

  /**
   * The stretch after the ones on the page.
   *
   * Where it starts is the engine's number (`next`) and not `listed.length`:
   * the engine cut the last stretch and knows where it stopped. What comes
   * back goes on the end, because the stretches are consecutive in reading
   * order — which is the whole of why a reader can get to every place.
   */
  private async more(): Promise<void> {
    const form = this.asked;
    const from = this.found?.next ?? null;
    if (form === null || from === null) return;
    const scope = this.scope;
    clearTrouble(this.note);
    // The same sequence as `ask`: a scope changed mid-answer makes this
    // stretch one of another list, and it must not be put on the end of it.
    const ticket = this.draws.take();
    try {
      const found = await api.concordance(form, scope === "here" ? this.within : null, from);
      if (!ticket.current()) return;
      this.listed = this.listed.concat(found.places);
      this.took(found);
    } catch (e) {
      if (!ticket.current()) return;
      // The places already here stay: they are still true, and the button is
      // still there to be pressed again.
      sayTrouble(this.note, e, "general");
    }
  }

  /** An answer has arrived and `listed` holds what is on the page now. */
  private took(found: Concordance): void {
    this.found = found;
    this.count.textContent = countSaid(found, this.scope, this.listed.length);
    this.count.title = found.as_typed ? "" : say("concordanceIndexedWhy");
    this.draw(leftOf(found, this.listed.length));
  }

  private draw(left: number): void {
    // Kept across a redraw: a reader who pressed *more* at the foot of the
    // list is standing there, and a list rebuilt under them would otherwise
    // be a list scrolled back to its top.
    const stood = this.list.scrollTop;
    this.list.replaceChildren();
    // From everything listed, not from the last stretch: a sefer whose places
    // run across the join is one sefer, named once.
    for (const group of bySefer(this.listed)) {
      const sefer = document.createElement("h3");
      sefer.className = "concordance-sefer";
      sefer.textContent = group.title;
      this.list.append(sefer);
      for (const place of group.places) this.list.append(this.row(place));
    }
    if (left > 0) {
      const label = fill("concordanceMore", { left: left.toLocaleString("he-IL") });
      const more = button(label, say("concordanceMoreWhy"), () => void this.more());
      more.classList.add("concordance-more");
      this.list.append(more);
    }
    this.list.scrollTop = stood;
  }

  private row(place: SaidPlace): HTMLElement {
    const row = document.createElement("button");
    row.type = "button";
    row.className = "concordance-place";
    row.title = say("findOpenWhy");
    const where = document.createElement("span");
    where.className = "concordance-where";
    where.textContent = place.address;
    const text = document.createElement("span");
    text.className = "concordance-text";
    text.append(...runs(place.runs));
    row.append(where, text);
    row.addEventListener("click", (event) => {
      this.opened?.(
        place,
        landingOf({ ctrl: event.ctrlKey || event.metaKey, shift: event.shiftKey }),
      );
    });
    return row;
  }
}
