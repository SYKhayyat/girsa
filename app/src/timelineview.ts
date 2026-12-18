// The people behind the seforim, in the order time puts them (#46).
//
// The register itself is built and dated in Rust (`girsa_corpus::commentator`,
// wrapped for the window by `view::CommentatorsView`). This panel does no
// history and invents no dates: it draws the rows in the order Rust sorted
// them, with the undated people last and labelled as undated, and each base
// sefer opens through the same `openFound` the links and chain panels use.

import { api, type CommentatorRow, type CommentatorsView } from "./api.ts";
import { about, button, field, shut } from "./controls.ts";
import { dock, undock, wideAs } from "./dock.ts";
import { Latest } from "./latest.ts";
import { person, sefer } from "./names.ts";
import { fill, say } from "./say.ts";
import { clearTrouble, sayTrouble } from "./trouble.ts";

/**
 * The person's own name in the language the seforim are named in.
 *
 * The other spelling in the register is kept beside it rather than replacing
 * the chosen name: two spellings in the catalogue are one man, and both are
 * worth seeing when the corpus is what wrote them.
 */
export function timelineName(personRow: CommentatorRow): string {
  return person(personRow.name, personRow.en_name);
}

/** What the row says about when the person lived — years, era, or *no date*. */
export function timelineWhen(personRow: CommentatorRow): string {
  if (personRow.years) return personRow.years;
  if (personRow.era) return personRow.era;
  return say("chainNoDate");
}

/**
 * Where the person comments, each base sefer once and named in the window's
 * language. The order is the register's, not sorted here: a reordering would
 * be the window deciding what order the corpus lists a man's places in.
 */
export function timelineOn(personRow: CommentatorRow): string[] {
  return personRow.on.map((base) => sefer(base));
}

/**
 * What counts as a name to find in the list.
 *
 * The search folds nikud, cantillation, gershayim and case, because the corpus
 * writes the same name with and without them; it does not try to spell-correct,
 * since a name that is not in the register should return nothing rather than a
 * near match from another man.
 */
export function timelineMatches(personRow: CommentatorRow, query: string): boolean {
  const needle = query.trim();
  if (!needle) return true;
  const fold = (s: string) =>
    s.replace(/[\u0591-\u05C7]/gu, "").replace(/["'׳״]/gu, "").toLowerCase();
  const hay = [personRow.name, personRow.en_name ?? "", ...personRow.also_called].map(fold);
  return hay.some((s) => s.includes(fold(needle)));
}

/** The rows the window draws for a query, in the register's own order. */
export function shownPeople(view: CommentatorsView, query: string): CommentatorRow[] {
  return view.people.filter((row) => timelineMatches(row, query));
}

/** What the foot of the panel says about the people the rows cannot place. */
export function timelineFoot(view: CommentatorsView): string {
  const parts: string[] = [];
  if (view.anonymous > 0) parts.push(fill("timelineAnonymous", { count: view.anonymous }));
  if (view.unplaced > 0) parts.push(fill("timelineUnplaced", { count: view.unplaced }));
  return parts.join(" · ");
}

/**
 * The doubt line on one row, as written: the work, the phrase, and the name if
 * the phrase carried one.
 */
export function doubtSaid(doubt: CommentatorRow["doubted"][number]): string {
  const sep = doubt.to ? " " : "";
  return `${sefer(doubt)} — ${doubt.said}${sep}${doubt.to ?? ""}`;
}

export class TimelineView {
  readonly element: HTMLElement;
  private readonly list: HTMLElement;
  private readonly note: HTMLElement;
  private readonly foot: HTMLElement;
  private readonly query: HTMLInputElement;
  private opened: ((slug: string) => void) | null = null;
  private readonly draws = new Latest();
  private view: CommentatorsView | null = null;

  get isOpen(): boolean {
    return this.element.classList.contains("is-open");
  }

  constructor() {
    this.element = document.createElement("section");
    this.element.className = "timeline";
    this.element.setAttribute("aria-label", say("timelineTitle"));

    const head = document.createElement("header");
    head.className = "timeline-head";
    const title = document.createElement("span");
    title.className = "timeline-title";
    title.textContent = say("timelineTitle");
    this.note = document.createElement("span");
    this.note.className = "timeline-note";
    head.append(title, this.note, shut(() => this.close()));

    this.query = field(say("timelineFilter"), {
      type: "search",
      className: "timeline-filter",
      placeholder: say("timelineFilter"),
    });
    this.query.addEventListener("input", () => this.draw());

    this.list = document.createElement("div");
    this.list.className = "timeline-list";
    this.foot = document.createElement("p");
    this.foot.className = "timeline-foot";
    this.element.append(
      head,
      about(say("timelineAbout")),
      this.query,
      this.list,
      this.foot,
    );
  }

  onOpen(opened: (slug: string) => void): void {
    this.opened = opened;
  }

  async toggle(): Promise<void> {
    if (this.isOpen) {
      this.close();
      return;
    }
    await this.show();
  }

  async show(): Promise<void> {
    this.element.classList.add("is-open");
    dock("timeline", wideAs("--timeline-wide"));
    this.note.textContent = say("timelineReading");
    clearTrouble(this.note);
    await this.draws.attempt(
      () => api.commentators(),
      (answer) => {
        this.view = answer;
        this.draw();
      },
      (e) => {
        this.list.replaceChildren();
        this.foot.textContent = "";
        sayTrouble(this.note, e, "general");
      },
    );
  }

  close(): void {
    if (!this.isOpen) return;
    this.element.classList.remove("is-open");
    undock("timeline");
    this.draws.take();
  }

  private draw(): void {
    const view = this.view;
    if (!view) return;
    const query = this.query.value;
    const shown = shownPeople(view, query);
    this.list.replaceChildren();
    this.note.textContent = fill("timelineCount", { count: shown.length });
    if (shown.length === 0) {
      const empty = document.createElement("p");
      empty.className = "timeline-empty";
      empty.textContent = say(query.trim() ? "timelineNone" : "timelineEmpty");
      this.list.append(empty);
    } else {
      for (const personRow of shown) this.list.append(this.row(personRow));
    }
    this.foot.textContent = timelineFoot(view);
    this.foot.hidden = this.foot.textContent === "";
  }

  private row(personRow: CommentatorRow): HTMLElement {
    const row = document.createElement("article");
    row.className = "timeline-person";

    const top = document.createElement("div");
    top.className = "timeline-person-top";
    const name = document.createElement("h3");
    name.className = "timeline-name";
    name.textContent = timelineName(personRow);
    const when = document.createElement("span");
    when.className = "timeline-when";
    when.textContent = timelineWhen(personRow);
    when.classList.toggle("is-empty", !personRow.years && !personRow.era);
    top.append(name, when);

    const detail = document.createElement("p");
    detail.className = "timeline-detail";
    const bits = [fill("timelineWorks", { count: personRow.works })];
    if (personRow.en_name && personRow.en_name !== personRow.name) bits.push(personRow.en_name);
    detail.textContent = bits.join(" · ");
    const spellings = personRow.also_called.filter((s) => s !== personRow.name);
    if (spellings.length > 0) {
      detail.title = `${say("timelineAlsoCalled")}: ${spellings.join(", ")}`;
      const also = document.createElement("span");
      also.className = "timeline-also";
      also.textContent = ` · ${say("timelineAlsoCalled")}: ${spellings.join(", ")}`;
      detail.append(also);
    }

    row.append(top, detail);

    const on = document.createElement("div");
    on.className = "timeline-on";
    for (const base of personRow.on) {
      const open = button(sefer(base), say("timelineOpenWhy"), () => this.opened?.(base.slug));
      open.classList.add("timeline-place");
      on.append(open);
    }
    row.append(on);

    for (const doubt of personRow.doubted) {
      const note = document.createElement("p");
      note.className = "timeline-doubt";
      note.textContent = doubtSaid(doubt);
      row.append(note);
    }
    return row;
  }
}
