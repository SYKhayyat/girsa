// The links on the line you are standing on, and what you can say about them.
//
// spec.md §8.3, W23. The panel exists because the data is wrong in known ways —
// 40% of it carries no type — and the person who can see that is the one
// reading both texts. So every row **shows its work**: which end, what the
// corpus said, how it was found, how much to believe it, and which of that was
// you.
//
// Nothing here decides anything. Whether a link may be shown as a statement
// about the texts (`curated`) is answered in Rust, because it is a rule about
// evidence and not about a stylesheet.

import { api, type Cited, type Citing, type LensRow, type LinkKind, type LinkRow, type Links, type Words, type Yours } from "./api.ts";

import { sayTrouble } from "./trouble.ts";
import { about, button, choice, glyph, shut } from "./controls.ts";
import { Latest } from "./latest.ts";
import { fill, linkKind, say } from "./say.ts";
import { dock, undock, wideAs } from "./dock.ts";
import { workOf } from "./yoursview.ts";

/**
 * What a kind of link is called.
 *
 * There used to be a lookup table here with a `?? kind` fallback, so **a tenth
 * edge type printed an English slug into a Hebrew interface** and nothing said
 * so. Then it was `girsa_app::links::kinds`, which labels every key — in Hebrew
 * only, because when it was written the window spoke one language.
 *
 * `say.ts` owns what the window says in either of them, so it goes first; the
 * Rust list is the fallback, and the key itself is the fallback for that. Three
 * deep sounds like a lot for one word, and each rung answers a different way of
 * being wrong: a language this table has not been translated into, a kind
 * `say.ts` has not heard of, and a kind nothing has.
 */
export function kindSaid(kinds: LinkKind[], key: string): string {
  return linkKind(key) ?? kinds.find((kind) => kind.key === key)?.title ?? key;
}

/** One sefer's links, in the order the panel had them. */
interface Group {
  work: string;
  title: string;
  class: string;
  links: LinkRow[];
}

/** The links of one corpus class, with the sefer groups inside it. */
export interface ClassGroup {
  class: string;
  links: number;
  groups: Group[];
}

/**
 * The corpus classes, in the order the panel draws them (D2, E3).
 *
 * Commentaries first, then the canonical kinds in the order a reader learns
 * them, and `other` last so nothing disappears. The same order as
 * `girsa_corpus::taxonomy::CLASSES`, held here only as the display order.
 */
export const LINK_CLASSES = [
  "mefarshim",
  "targum",
  "tanakh",
  "mishnah",
  "tosefta",
  "talmud",
  "midrash",
  "halacha",
  "responsa",
  "kabbalah",
  "chasidut",
  "machshava",
  "mussar",
  "siddur",
  "other",
] as const;

/** The reader's word for a corpus class; an unknown key falls back to itself. */
export function classSaid(key: string): string {
  switch (key) {
    case "mefarshim":
      return say("linkClassMefarshim");
    case "targum":
      return say("linkClassTargum");
    case "tanakh":
      return say("linkClassTanakh");
    case "mishnah":
      return say("linkClassMishnah");
    case "tosefta":
      return say("linkClassTosefta");
    case "talmud":
      return say("linkClassTalmud");
    case "midrash":
      return say("linkClassMidrash");
    case "halacha":
      return say("linkClassHalacha");
    case "responsa":
      return say("linkClassResponsa");
    case "kabbalah":
      return say("linkClassKabbalah");
    case "chasidut":
      return say("linkClassChasidut");
    case "machshava":
      return say("linkClassMachshava");
    case "mussar":
      return say("linkClassMussar");
    case "siddur":
      return say("linkClassSiddur");
    case "other":
      return say("linkClassOther");
    default:
      return key;
  }
}

/** How many rows a sefer may have and still be drawn open. */
const FEW = 4;

/** At most this many seforim one *open all* gesture may open (D3). */
export const OPEN_ALL_CAP = 8;

/** At most this many lines in a peek card (D5). */
export const PEEK_LINES = 6;

/** The first lines of a passage, for the peek card (D5). */
export function peekLines(text: string, max = PEEK_LINES): string[] {
  return text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0)
    .slice(0, max);
}

/**
 * What a class's *open all* opens: each sefer once, at the first place the
 * class links to, capped so one gesture cannot tile the window with panes (D3).
 */
export function openAllOf(cls: ClassGroup, cap = OPEN_ALL_CAP): { places: [string, string][]; skipped: number } {
  const seen = new Set<string>();
  const all: [string, string][] = [];
  for (const group of cls.groups) {
    if (seen.has(group.work) || group.links.length === 0) continue;
    seen.add(group.work);
    all.push([group.work, group.links[0].at]);
  }
  return { places: all.slice(0, cap), skipped: Math.max(0, all.length - cap) };
}

/** One sefer's rows on the page, to put its words on. */
interface Drawn {
  group: Group;
  rows: HTMLElement[];
}

/**
 * What one lens keeps, in a sentence.
 *
 * Built from the lens's own four fields rather than from a table of
 * explanations, so a lens the reader edits — and every one of them is editable
 * — describes itself correctly without anybody writing a second sentence about
 * it. A lens that constrains nothing says so, which is a real answer: `שלי` is
 * *only what you have touched* and nothing else.
 */
function lensSays(lens: LensRow): string {
  const parts: string[] = [];
  if (lens.types.length > 0) {
    parts.push(lens.types.map((key) => linkKind(key) ?? key).join(", "));
  }
  if (lens.eras.length > 0) parts.push(`${say("linksLensEras")}: ${lens.eras.join(", ")}`);
  if (lens.mine) parts.push(say("linksLensMine"));
  if (lens.at_least > 0) {
    parts.push(fill("linksLensAtLeast", { n: Math.round(lens.at_least * 100) }));
  }
  return parts.length === 0 ? say("linksAllWhy") : `${say("linksLensKeeps")} ${parts.join(" · ")}`;
}

/**
 * What the *who cites this* answer has to say beyond its rows.
 *
 * `none` is true only when there are no rows **and every document was read**:
 * with one that was not, no rows means nobody knows, and *none of your
 * documents cite this place* would be said of a document nobody opened.
 *
 * `unread` is the refusals, one to a line, in the words they came in, or null.
 * Each names its own file. The document's name is not put in front, because
 * `trouble` reads whatever stands before the first colon as a code, and a
 * document may be called anything.
 */
export function whoCitesSaid(cited: Cited): { none: boolean; unread: string | null } {
  const allRead = cited.unread.length === 0;
  return {
    none: allRead && cited.by.length === 0,
    unread: allRead ? null : cited.unread.map((one) => one.why).join("\n"),
  };
}

/**
 * The links, by sefer, in the order each sefer first appeared.
 *
 * Order preserved rather than sorted: the panel already puts the links in an
 * order — the lens, then what the engine returned — and re-sorting by title
 * here would be a second opinion about which sefer matters most, made by a
 * function that knows nothing about the reader.
 */
export function grouped(links: LinkRow[]): Group[] {
  const by = new Map<string, Group>();
  for (const link of links) {
    const found = by.get(link.work);
    if (found) {
      found.links.push(link);
      continue;
    }
    by.set(link.work, {
      work: link.work,
      title: link.title,
      class: link.class || "other",
      links: [link],
    });
  }
  return [...by.values()];
}

/**
 * The links grouped first by corpus class, then by sefer within it (D2, E3).
 *
 * The class order is deliberate — that is the question *what kinds of sefer
 * are talking about this line?* — while the sefer order inside a class stays
 * the order the engine answered in. A class with no rows is not printed.
 */
export function byClass(links: LinkRow[]): ClassGroup[] {
  const groups = grouped(links);
  const by = new Map<string, ClassGroup>();
  for (const group of groups) {
    const found = by.get(group.class);
    if (found) {
      found.links += group.links.length;
      found.groups.push(group);
      continue;
    }
    by.set(group.class, {
      class: group.class,
      links: group.links.length,
      groups: [group],
    });
  }
  const order = new Map<string, number>(LINK_CLASSES.map((key, at) => [key, at]));
  return [...by.values()].sort(
    (a, b) => (order.get(a.class) ?? LINK_CLASSES.length) - (order.get(b.class) ?? LINK_CLASSES.length),
  );
}

/**
 * Whether a sefer's rows are drawn open, which is also whether its words are
 * asked for as the panel is drawn.
 *
 * A sefer with a handful of rows is not a wall of anything, and making a
 * reader click to see three lines is a click for its own sake.
 */
export function drawnOpen(group: Group): boolean {
  return group.links.length <= FEW;
}

/**
 * What one request for the words of these seforim names: each sefer once, with
 * every place the panel has a row for, in the order the rows are drawn.
 *
 * One request however many seforim (#14). A line can have dozens of seforim
 * with a row or two each, all of them drawn open, and a request for each would
 * be dozens of requests for one click on a line.
 */
export function wordsOf(groups: Group[]): [string, string[]][] {
  return groups.map((group) => [group.work, group.links.map((link) => link.at)]);
}

/** How long a scrolled line has to stay under the reader before its links are
 * read — long enough to collapse a drag into one ask, short enough not to feel
 * like a lag when the reader stops. */
const FOLLOW_SETTLED = 90;

export class LinksView {
  readonly element: HTMLElement;
  private readonly list: HTMLElement;
  private readonly note: HTMLElement;
  private at: string | null = null;
  /** Which lens is on, or none — all of them. */
  private lens: string | null = null;
  /** The highlight the panel was opened on, when it was opened on one. */
  private span: [number, number] | null = null;
  private goTo: ((work: string, at: string) => Promise<void>) | null = null;
  /** D3: open a class's seforim beside the pane the reader is in. */
  private openAll: ((places: [string, string][]) => Promise<void>) | null = null;
  /** D5: the floating peek card, made once and reused. */
  private peek: HTMLElement | null = null;
  private peekToken = 0;
  private peekAt: [number, number] = [0, 0];
  private peekLink: LinkRow | null = null;
  private peekTimer: ReturnType<typeof setTimeout> | null = null;
  private readonly peekCache = new Map<string, Words>();
  /** Where the reader is standing, for *reanchor to here* and *draw from here*. */
  private here: (() => string | null) | null = null;
  /** The *stay on this line* control, and whether it is on. */
  private readonly pinned: HTMLButtonElement;
  private stay = false;
  /** A pending follow while the reader scrolls — see `follow`. */
  private settling: ReturnType<typeof setTimeout> | null = null;

  get isOpen(): boolean {
    return this.element.classList.contains("is-open");
  }

  /** The line the panel is showing — what a return point restores (D6). */
  get openedAt(): string | null {
    return this.at;
  }

  constructor() {
    this.element = document.createElement("section");
    this.element.className = "links";

    const head = document.createElement("header");
    head.className = "links-head";
    const title = document.createElement("span");
    title.className = "links-title";
    title.textContent = say("linksTitle");
    this.note = document.createElement("span");
    this.note.className = "links-note";
    // Follow the reader, or stay put. See `follow` below for why this is a
    // control and not simply the behaviour.
    this.pinned = button(say("linksFollowing"), say("linksFollowingWhy"), () => {
      this.stay = !this.stay;
      this.drawPin();
      if (!this.stay) void this.follow(this.here?.() ?? null);
    });
    this.pinned.classList.add("links-pin");
    this.drawPin();
    const close = shut(() => this.close());
    head.append(title, this.note, this.pinned, close);

    this.list = document.createElement("div");
    this.list.className = "links-list";
    this.element.append(head, about(say("linksAbout")), this.list);
  }

  onOpen(goTo: (work: string, at: string) => Promise<void>): void {
    this.goTo = goTo;
  }

  onOpenAll(open: (places: [string, string][]) => Promise<void>): void {
    this.openAll = open;
  }

  /**
   * The reader moved. Follow them, unless they said not to.
   *
   * > *"Links is based on where you were when you opened it, and does not
   * > change."*
   *
   * It did not, and the reason is in `drawRow`'s own header: *"`from` is the
   * line this panel opened on — it does not follow the reader, which is what
   * makes the gesture possible."* Drawing a link needs two ends, and the two
   * this window can name without asking are *where the panel opened* and *where
   * you are now*. Pinning the panel is what keeps them different.
   *
   * That is a real argument for one gesture, and it was paying for it with the
   * panel's whole ordinary use — a reader scrolls down a daf and the links stay
   * on the line they left. So the pin is a **control** now: off by default,
   * which is what a panel called *the links on this line* has to do, and on
   * when the reader is about to draw one.
   *
   * A no-op when nothing has changed, because a pane reports a position on
   * every scroll frame and each one of these is a read of that work's shards.
   */
  follow(at: string | null): void {
    if (!this.isOpen || this.stay || !at || at === this.at) return;
    // **Settled, not every line.** A reader dragging the scrollbar crosses
    // dozens of lines a second; each one used to ask Rust for that line's links
    // and its folders and rebuild the whole panel, so the panel's own work
    // competed with the scroll that was asking. The address and the panels that
    // are cheap still follow immediately; this waits until the reader has been
    // on one line for a moment before reading its links.
    this.cancelFollow();
    const going = at;
    this.settling = window.setTimeout(() => {
      this.settling = null;
      if (!this.isOpen || this.stay || going === this.at) return;
      this.at = going;
      // A highlight is a narrower question about *these words on this line*, and
      // the line under it has just changed. Keeping it would filter the new
      // line's links by the old line's character offsets.
      this.span = null;
      void this.draw();
    }, FOLLOW_SETTLED);
  }

  /** What the pin reads, in both of its states. */
  private drawPin(): void {
    this.pinned.textContent = this.stay ? say("linksStaying") : say("linksFollowing");
    this.pinned.title = this.stay ? say("linksStayingWhy") : say("linksFollowingWhy");
    this.pinned.setAttribute("aria-pressed", String(this.stay));
    this.pinned.classList.toggle("is-on", this.stay);
  }

  /** The window says where the reader is, because which pane is focused is the
   * window's business. */
  onHere(here: () => string | null): void {
    this.here = here;
  }

  /** …and where they have highlighted, for pinning a link onto those words
   * (spec.md §8.4). */
  onPinTo(span: () => [number, number] | null): void {
    this.pinTo = span;
  }

  private pinTo: (() => [number, number] | null) | null = null;
  /** The commentary pinned first for the sefer this panel is open on (D4). */
  private firstFor: string | null = null;
  /** One answer at a time: a lens clicked twice used to draw whichever read
   * finished last. See `latest.ts`. */
  private readonly draws = new Latest();

  async toggle(at: string | null, span?: [number, number] | null): Promise<void> {
    if (this.isOpen) {
      this.close();
      return;
    }
    await this.show(at, span);
  }

  async show(at: string | null, span?: [number, number] | null): Promise<void> {
    if (!at) return;
    this.cancelFollow();
    this.at = at;
    this.span = span ?? null;
  // Docked, not laid over the reading. The reading is made **narrower** and this
  // stands beside it — the same answer the bookcase and the search already give,
  // and the reader's complaint that produced it was about a panel exactly like
  // this one: *"it is weirdly over the text, so i cant see it or the text."*
    this.element.classList.add("is-open");
    dock("links", wideAs("--links-wide"));
    this.note.textContent = say("linksReading");
    this.list.replaceChildren();
    await this.draw();
  }

  close(): void {
    this.element.classList.remove("is-open");
    undock("links");
    this.cancelFollow();
  }

  private cancelFollow(): void {
    if (this.settling !== null) window.clearTimeout(this.settling);
    this.settling = null;
  }

  private async draw(): Promise<void> {
    const at = this.at;
    if (!at) return;
    await this.draws.attempt(
      async () => ({
        links: await api.links(at, this.lens ?? undefined, this.span ?? undefined),
        // Which of **your** folders hold this line, which is the one thing
        // `yours` knows that nothing else in the window does: its notes come
        // back from `links` above (that is the argument at the top of
        // `api.ts`'s own-layer section) and its marks from `marksIn`, which is
        // what draws them on the page. A chaburah is a sequence of places, and
        // *is this line in one* had no answer anywhere.
        //
        // Swallowed on failure rather than allowed to blank the links: a strip
        // that could not be drawn is a strip missing, not a panel broken.
        yours: await api.yours(at).catch(() => null),
      }),
      (found) => this.drawFound(found.links, found.yours),
      (e) => sayTrouble(this.note, e, "read_links"),
    );
  }

  private drawFound(found: Links, yours: Yours | null): void {
    this.firstFor = found.pinned;
    this.hidePeek();
    this.list.replaceChildren();
    if (yours && yours.folders.length > 0) {
      const strip = document.createElement("p");
      strip.className = "links-folders";
      strip.textContent = `${say("linksInFolders")}: ${yours.folders.join(" · ")}`;
      this.list.append(strip);
    }
    const shown = found.links.filter((link) => !link.rejected);
    const words = this.span ? ` ${say("linksOnWords")}` : "";
    this.note.textContent =
      shown.length === 0
        ? `${say("linksNone")}${words}`
        : `${shown.length} ${say("links")}${words}`;
    this.list.append(this.lensRow(found));
    if (found.incoming_damaged) {
      // **Not** the sentence above. The links are all there — the index was
      // refused rather than half-believed, because a half-believed index
      // answers with *fewer* links and nothing would notice — so this is a
      // speed and not a shortfall. Same shape as the one above, different fact,
      // which is why #56 made it a different flag and not a louder `if`.
      const slow = document.createElement("p");
      slow.className = "links-warn";
      slow.textContent = say("linksInboundDamaged");
      slow.title = say("linksInboundDamagedWhy");
      this.list.append(slow);
    }
    if (found.incoming_unknown) {
      // Two different statements, and a short list says the wrong one.
      //
      // `incoming_unknown` is `!girsa_link::inbound::built(root)` — the
      // **inbound** cache, which `girsa-link-types` writes. This line named
      // `girsa-companions`, which writes `companions.jsonl` and is the shelf's
      // neighbour list: a reader who did as they were told sat through a
      // four-million-edge walk and came back to the same sentence. `search.ts`
      // reports the same cold cache and names it correctly, which is how one of
      // the two was provably wrong without running either.
      const warn = document.createElement("p");
      warn.className = "links-warn";
      warn.textContent = say("linksNoInbound");
      // The command, behind the hover. A reader cannot run it from in here and
      // whoever set the library up can — so it is not nothing, and it is not
      // the sentence either.
      warn.title = say("linksNoInboundWhy");
      this.list.append(warn);
    }
    // Every sefer drawn open wants its words now. They are asked for together,
    // in one request, after the last of them is on the page.
    const open: Drawn[] = [];
    for (const cls of byClass(found.links)) {
      const head = document.createElement("div");
      head.className = "link-class";
      head.dataset.class = cls.class;
      const label = document.createElement("span");
      label.className = "link-class-title";
      label.textContent = classSaid(cls.class);
      const total = document.createElement("span");
      total.className = "link-class-count";
      total.textContent = String(cls.links);
      const asked = openAllOf(cls);
      const all = document.createElement("button");
      all.type = "button";
      all.className = "link-class-open";
      all.textContent = say("linksOpenAll");
      all.title = say("linksOpenAllWhy");
      all.disabled = asked.places.length === 0;
      let ask: HTMLElement | null = null;
      all.addEventListener("click", () => {
        if (ask) {
          ask.remove();
          ask = null;
          return;
        }
        ask = document.createElement("div");
        ask.className = "link-class-ask";
        const line = document.createElement("span");
        line.textContent =
          asked.skipped > 0
            ? fill("linksOpenAllCapped", { count: asked.places.length, all: asked.places.length + asked.skipped })
            : fill("linksOpenAllAsk", { count: asked.places.length });
        const go = button(fill("linksOpenAllGo", { count: asked.places.length }), "", () => {
          ask?.remove();
          ask = null;
          void this.openAll?.(asked.places);
        });
        const cancel = button(say("linksOpenAllCancel"), "", () => {
          ask?.remove();
          ask = null;
        });
        ask.append(line, go, cancel);
        head.after(ask);
      });
      head.append(total, label, all);
      this.list.append(head);
      for (const group of cls.groups) {
        this.list.append(this.sefer(group, found.types, open));
      }
    }
    void this.words(open);
    // **Last, and folded.** It was directly under the lens row, and it is a
    // `<select>` of link kinds: a dropdown at the top of a list of links reads
    // as the control that filters the list, which is what a reader concluded —
    // *"Links does not seem to filter based on the dropdown."* It never did. It
    // says what kind a link **you draw** should be, and it is the one thing in
    // this panel that writes rather than reads, so it goes where a writing
    // control belongs: at the foot, behind its own name.
    const drawer = document.createElement("details");
    drawer.className = "links-drawer";
    const what = document.createElement("summary");
    what.textContent = say("linksDrawOpen");
    drawer.append(what, this.drawRow(found.types));
    this.list.append(drawer);

    // And the question the corpus's graph cannot answer because it is about
    // **your own writing**: which of your documents cite this line. Folded,
    // and read only if opened — the registry can be stale on disk and the
    // first open may pay for a read.
    const citing = document.createElement("details");
    citing.className = "links-drawer";
    const who = document.createElement("summary");
    who.textContent = say("linksWhoCitesOpen");
    who.addEventListener("click", () => {
      if (citing.dataset.read === "1" || !this.at) return;
      citing.dataset.read = "1";
      const here = this.at;
      void api
        .whoCites(here)
        .then((cited) => {
          const said = whoCitesSaid(cited);
          citing.replaceChildren(who, this.citedBy(cited.by, said.none));
          // Beside the rows that did read: the note has the sentence and the
          // hover has each refusal.
          if (said.unread !== null) sayTrouble(this.note, said.unread, "read_links");
        })
        .catch((e) => sayTrouble(this.note, e, "read_links"));
    });
    citing.append(who);
    this.list.append(citing);
  }

  /** The *who cites this* answer, as rows; `none` is {@link whoCitesSaid}'s. */
  private citedBy(rows: Citing[], none: boolean): HTMLElement {
    const box = document.createElement("div");
    if (rows.length === 0) {
      if (none) box.textContent = say("linksWhoCitesNone");
      return box;
    }
    for (const one of rows) {
      const row = document.createElement("p");
      row.className = "links-citing";
      const name = document.createElement("strong");
      name.textContent =
        one.name + (one.away ? ` ${say("linksWhoCitesAway")}` : "");
      row.append(name);
      for (const ref of one.refs) {
        const jump = button(ref, ref, () =>
          void this.goTo?.(workOf(ref), ref),
        );
        jump.classList.add("yours-where");
        row.append(jump);
      }
      box.append(row);
    }
    return box;
  }

  /**
   * One sefer's worth of rows, behind a summary that says how many there are.
   *
   * # Why grouping is the fix and not a tidy-up
   *
   * > *"why are there repeats. i just don't get it."*
   *
   * They are not repeats. On one se'if of Yoreh De'ah the Kaf HaChayim writes
   * ס״ק א׳ through ס״ק ע״ח, and the panel drew seventy-eight rows carrying the
   * same eight words and a different number. Nothing was duplicated; the
   * **sefer's name** was printed seventy-eight times down a column, which is
   * what a reader sees and reasonably calls a repeat.
   *
   * So the name is said once, with a count and the range of what it covers, and
   * the rows underneath carry the part that differs. 280 rows from 61 seforim
   * become 61 lines a person can read.
   *
   * Opening a group is what fetches the words — one sefer read, not sixty-one.
   * That is the same argument `LinkRow::preview` made for reading none of them,
   * held to the gesture that makes it affordable.
   *
   * A group that is drawn open does not ask for itself: it is added to `open`,
   * and `drawFound` asks once for all of them.
   */
  private sefer(group: Group, types: LinkKind[], open: Drawn[]): HTMLElement {
    const box = document.createElement("details");
    box.className = "link-sefer";
    const summary = document.createElement("summary");
    const title = document.createElement("span");
    title.className = "link-sefer-title";
    title.textContent = group.title;
    const count = document.createElement("span");
    count.className = "link-sefer-count";
    count.textContent = String(group.links.length);
    // The range this sefer covers, so a reader can see at a glance that the
    // seventy-eight rows are ס״ק א׳ to ס״ק ע״ח and not the same one repeated.
    const span = document.createElement("span");
    span.className = "link-sefer-span";
    const ends = [group.links[0]?.said, group.links[group.links.length - 1]?.said];
    span.textContent = ends[0] === ends[1] ? (ends[0] ?? "") : `${ends[0]} … ${ends[1]}`;
    const first = this.firstFor === group.work;
    const star = glyph(
      first ? "★" : "☆",
      say(first ? "linksUnpinBook" : "linksPinBook"),
      (event) => {
        event.preventDefault();
        event.stopPropagation();
        void this.pinFirst(group.work);
      },
    );
    star.className = "link-sefer-pin";
    star.setAttribute("aria-pressed", String(first));
    if (first) star.classList.add("is-on");
    summary.append(count, title, span, star);
    this.peekOn(summary, group.title, group.links[0] ?? null);
    box.append(summary);

    const rows = document.createElement("div");
    rows.className = "link-sefer-rows";
    const drawn = group.links.map((link) => this.row(link, types));
    rows.append(...drawn);
    box.append(rows);

    const mine: Drawn = { group, rows: drawn };
    let asked = drawnOpen(group);
    if (asked) {
      box.open = true;
      open.push(mine);
    }
    box.addEventListener("toggle", () => {
      if (asked || !box.open) return;
      asked = true;
      void this.words([mine]);
    });
    return box;
  }

  /**
   * Pin this commentary first for the base sefer, or clear the pin (D4).
   *
   * The order itself is decided in Rust and sent with the next `links`
   * answer; the panel redraws so the moved sefer and the lit star come from
   * one truth rather than an optimistic shuffle.
   */
  private async pinFirst(work: string): Promise<void> {
    if (!this.at) return;
    const next = this.firstFor === work ? null : work;
    try {
      this.firstFor = await api.pinMefaresh(this.at, next);
      await this.draw();
    } catch (e) {
      sayTrouble(this.note, e, "pin_mefaresh");
    }
  }

  /**
   * Fetch what each of these seforim says at its places, in one request, and
   * put it on the rows.
   *
   * Failure is silent and the rows keep what they had, which is the sefer and
   * the place. A panel that replaced sixty readable rows with an error because
   * one sefer would not open would be worse than the panel before this.
   */
  /** Attach the D5 hover peek: the first lines and ref, never an auto-open. */
  private peekOn(target: HTMLElement, title: string, link: LinkRow | null): void {
    if (!link || link.gone) return;
    target.addEventListener("pointerenter", (event) => {
      this.peekAt = [event.clientX, event.clientY];
      this.cancelPeekLeave();
      this.showPeek(title, link);
    });
    target.addEventListener("pointermove", (event) => {
      this.peekAt = [event.clientX, event.clientY];
      if (this.peek && !this.peek.hidden) this.movePeek();
    });
    target.addEventListener("pointerleave", () => this.leavePeek());
  }

  private peekCard(): HTMLElement {
    if (this.peek) return this.peek;
    const card = document.createElement("div");
    card.className = "link-peek";
    card.setAttribute("role", "tooltip");
    card.hidden = true;
    card.addEventListener("pointerenter", () => this.cancelPeekLeave());
    card.addEventListener("pointerleave", () => this.leavePeek());
    card.addEventListener("click", () => {
      const link = this.peekLink;
      this.hidePeek();
      if (link) void this.goTo?.(link.work, link.at);
    });
    document.body.append(card);
    this.peek = card;
    return card;
  }

  private cancelPeekLeave(): void {
    if (this.peekTimer !== null) {
      clearTimeout(this.peekTimer);
      this.peekTimer = null;
    }
  }

  private leavePeek(): void {
    this.cancelPeekLeave();
    this.peekTimer = setTimeout(() => {
      this.peekTimer = null;
      this.hidePeek();
    }, 160);
  }

  private showPeek(title: string, link: LinkRow): void {
    const token = ++this.peekToken;
    this.peekLink = link;
    const cached = this.peekCache.get(link.at);
    if (cached) {
      this.fillPeek(title, link, cached);
      return;
    }
    this.hideCard();
    void api
      .linkWords([[link.work, [link.at]]])
      .then((rows) => {
        if (token !== this.peekToken) return;
        const words = rows[0];
        if (!words) return;
        this.peekCache.set(link.at, words);
        this.fillPeek(title, link, words);
      })
      .catch(() => {});
  }

  private hideCard(): void {
    if (this.peek) this.peek.hidden = true;
  }

  private hidePeek(): void {
    this.peekToken++;
    this.hideCard();
  }

  private fillPeek(title: string, link: LinkRow, words: Words): void {
    const card = this.peekCard();
    const name = document.createElement("div");
    name.className = "link-peek-title";
    name.textContent = title;
    const ref = document.createElement("div");
    ref.className = "link-peek-ref";
    ref.textContent = placeSaid(link);
    const said = document.createElement("div");
    said.className = "link-peek-said";
    const lines = peekLines(words.said || words.opening);
    if (lines.length === 0) lines.push(words.opening);
    for (const line of lines) {
      const row = document.createElement("p");
      row.textContent = line;
      said.append(row);
    }
    const hint = document.createElement("div");
    hint.className = "link-peek-hint";
    hint.textContent = say("linksPeekOpen");
    card.replaceChildren(name, ref, said, hint);
    card.hidden = false;
    this.movePeek();
  }

  private movePeek(): void {
    if (!this.peek || this.peek.hidden) return;
    const pad = 12;
    const width = this.peek.offsetWidth;
    const height = this.peek.offsetHeight;
    const left = Math.max(pad, Math.min(this.peekAt[0] + 16, window.innerWidth - width - pad));
    const top = Math.max(pad, Math.min(this.peekAt[1] + 16, window.innerHeight - height - pad));
    this.peek.style.left = `${left}px`;
    this.peek.style.top = `${top}px`;
  }

  private async words(drawn: Drawn[]): Promise<void> {
    if (drawn.length === 0) return;
    let said: Awaited<ReturnType<typeof api.linkWords>>;
    try {
      said = await api.linkWords(wordsOf(drawn.map((one) => one.group)));
    } catch {
      return;
    }
    const by = new Map(said.map((one) => [one.at, one]));
    for (const { group, rows } of drawn) {
      for (const [nth, link] of group.links.entries()) {
        const words = by.get(link.at);
        const row = rows[nth];
        if (!words || !row) continue;
        const opening = row.querySelector<HTMLElement>(".link-preview");
        if (opening) opening.textContent = words.opening;
        const whole = row.querySelector<HTMLElement>(".link-said");
        if (whole) whole.textContent = words.said;
        row.classList.add("has-words");
      }
    }
  }

  /**
   * Draw a link of your own — the one repair this panel could make in Rust and
   * could not make in the window.
   *
   * `link_draw` has been a command since W23 and `api.linkDraw` has been wired
   * to it since; no view called either, and the comment on `onHere` above said
   * *"for reanchor to here **and draw from here**"* the whole time. A comment
   * defending a behaviour is not evidence that the behaviour exists.
   *
   * **Two ends and one question.** `from` is the line this panel opened on —
   * it does not follow the reader, which is what makes the gesture possible —
   * and `to` is the line they are standing on now. That is the same idiom
   * `linksMoveHere` uses twenty lines down, and for the same reason: those are
   * the only two segments the window can name without asking a second
   * question. Standing where the panel opened means there is no second end, so
   * the row says to move rather than drawing a link from a line to itself.
   */
  private drawRow(types: LinkKind[]): HTMLElement {
    const row = document.createElement("div");
    row.className = "link-draw";

    const kind = choice(say("linksKind"), "link-retype");
    kind.title = say("linksDrawWhy");
    const pick = document.createElement("option");
    pick.textContent = say("linksKindPick");
    pick.value = "";
    kind.append(pick);
    for (const type of types) {
      const option = document.createElement("option");
      option.value = type.key;
      option.textContent = type.title;
      kind.append(option);
    }

    row.append(
      kind,
      button(say("linksDraw"), say("linksDrawWhy"), async () => {
        const from = this.at;
        const to = this.here?.();
        if (!from) return;
        if (!to || to === from) {
          this.note.textContent = say("linksDrawFirst");
          return;
        }
        if (!kind.value) {
          this.note.textContent = say("linksDrawKindFirst");
          return;
        }
        try {
          await api.linkDraw(from, to, kind.value);
          await this.draw();
          this.note.textContent = say("linksDrew");
        } catch (e) {
          sayTrouble(this.note, e, "repair_link");
        }
      }),
    );
    return row;
  }

  /** The lenses, as a row of buttons (spec.md §8.5). They are yours: the five
   * that ship are five rows of a file, and this draws whatever is on it. */
  private lensRow(found: Links): HTMLElement {
    const row = document.createElement("div");
    row.className = "lenses";
    // What the row **is**, said once in front of it. Five bare Hebrew words in
    // a line under a panel heading are five words; a line that begins *show:*
    // is a filter. That is half of *"I also can't tell what the filters are."*
    const what = document.createElement("span");
    what.className = "lenses-what";
    what.textContent = say("linksShow");
    row.append(what, this.lensButton(null, say("linksAll"), say("linksAllWhy")));
    for (const lens of found.lenses) {
      row.append(this.lensButton(lens.key, lens.title, lensSays(lens)));
    }
    return row;
  }

  private lensButton(key: string | null, title: string, why: string): HTMLElement {
    const button = document.createElement("button");
    button.className = "lens" + (this.lens === key ? " is-on" : "");
    button.textContent = title;
    // And the other half: what this one keeps, out of the lens's own
    // definition. A lens is a saved filter and its definition is four fields —
    // nothing here is a guess at what somebody meant by `לומדות`.
    button.title = why;
    button.setAttribute("aria-label", `${title} — ${why}`);
    button.addEventListener("click", () => {
      this.lens = key;
      void this.draw();
    });
    return button;
  }

  private row(link: LinkRow, types: LinkKind[]): HTMLElement {
    const row = document.createElement("div");
    row.className = "link" + (link.rejected ? " is-rejected" : "");
    if (link.mine) row.classList.add("is-mine");

    const kind = document.createElement("span");
    kind.className = "link-kind" + (link.curated ? "" : " is-uncurated");
    kind.textContent = kindSaid(types, link.kind);
    kind.title = link.curated ? say("linksCurated") : say("linksUncurated");

    const where = document.createElement("button");
    where.type = "button";
    where.className = "link-where";
    // **The sefer, then the place.** The row used to lead with a bare arrow
    // glyph — `←` for outgoing, `→` for incoming — which is a direction nobody
    // can read without a legend, in a panel the reader described as *"hard on
    // the eyes"*. The direction is a word now, and it is quiet, because the
    // thing a reader wants first is *what does this say*.
    const arrow = document.createElement("span");
    arrow.className = "link-arrow";
    arrow.textContent = link.outgoing ? say("linksOut") : say("linksIn");
    const place = document.createElement("span");
    place.className = "link-place";
    place.textContent = placeSaid(link);
    where.append(arrow, place);
    // A place the corpus deleted cannot be opened: `at` is the name it had and
    // nothing answers to it, so the sefer would open wherever it was left and
    // the reader would take that for the quoted line.
    if (link.gone) {
      where.disabled = true;
    } else {
      where.title = say("linksOpen");
      where.addEventListener("click", () => void this.goTo?.(link.work, link.at));
      this.peekOn(where, link.title, link);
    }

    // W37. *"kishuri i cant tell what is going on. it is hard to read."*
    //
    // It was all there and all at once: a badge, an arrow, a citation, a
    // confidence percentage, the method that found it, the corpus's own label in
    // quotes, what the type used to be, what you had changed, who you are — and
    // five controls. Every one of those is worth having and none of them is what
    // a reader wants first, which is **what does this say**.
    const head = document.createElement("div");
    head.className = "link-head";
    head.append(kind, where);
    row.append(head);

    // **The words, on the row.** This used to be drawn only when the other sefer
    // was already open, which is the case where the reader could see the words
    // anyway. The element is always here now and is filled when the group it is
    // in is opened — see `LinksView.sefer` for why that is what makes reading
    // one sefer per gesture affordable.
    const words = document.createElement("p");
    words.className = "link-preview";
    words.textContent = link.preview ?? "";
    row.append(words);

    // And the whole line, one click down. A quote that is cut at ninety
    // characters answers *is this the comment I want*; it does not answer
    // *what does it say*, and the answer to that was five gestures away —
    // open the sefer, find the place, come back.
    const whole = document.createElement("details");
    whole.className = "link-open";
    const open = document.createElement("summary");
    open.textContent = say("linksReadHere");
    open.title = say("linksReadHereWhy");
    const said = document.createElement("p");
    said.className = "link-said";
    whole.append(open, said);
    row.append(whole);

    // Its work, and the five repair controls: kept, and out of the way. W23's
    // point is that a link layer has to show its work; one click away is showing
    // it, and in front of the text is not.
    const shown = document.createElement("details");
    shown.className = "link-shown";
    const summary = document.createElement("summary");
    summary.textContent = provenanceSaid(link);
    summary.title = say("linksShowWork");
    const work = document.createElement("span");
    work.className = "link-work";
    work.textContent = provenance(link, types).join(" · ");
    shown.append(summary, work, this.actions(link, types));
    row.append(shown);
    return row;
  }

  private actions(link: LinkRow, types: LinkKind[]): HTMLElement {
    const box = document.createElement("span");
    box.className = "link-actions";

    if (link.rejected) {
      box.append(button(say("linksUnreject"), say("linksUnrejectWhy"), () => this.repair(link, "undo")));
      return box;
    }

    if (!link.confirmed) {
      box.append(
        button(say("linksConfirm"), say("linksConfirmWhy"), () => this.repair(link, "confirm")),
      );
    }
    box.append(button(say("linksReject"), say("linksRejectWhy"), () => this.repair(link, "reject")));

    const retype = choice(say("linksKind"));
    retype.className = "link-retype";
    retype.title = say("linksKindWhy");
    const keep = document.createElement("option");
    keep.textContent = say("linksKindPick");
    keep.value = "";
    retype.append(keep);
    for (const type of types) {
      const option = document.createElement("option");
      option.value = type.key;
      option.textContent = type.title;
      option.selected = type.key === link.kind;
      retype.append(option);
    }
    retype.addEventListener("change", () => {
      if (retype.value) void this.repair(link, "retype", retype.value);
    });
    box.append(retype);

    // Reanchoring: onto the line the reader is standing on, which is the only
    // segment the window can name without asking a second question.
    box.append(
      button(say("linksMoveHere"), say("linksMoveHereWhy"), async () => {
        const here = this.here?.();
        if (!here) return;
        try {
          await api.linkReanchor(link.edge, link.outgoing ? "to" : "from", here);
          await this.draw();
        } catch (e) {
          sayTrouble(this.note, e, "repair_link");
        }
      }),
    );
    // Pinning: onto the words the reader has highlighted right now, which is
    // the only span the window can name without asking a second question.
    box.append(
      button(say("linksPin"), say("linksPinWhy"), async () => {
        const span = this.pinTo?.();
        if (!span || !this.at) {
          this.note.textContent = say("linksPinFirst");
          return;
        }
        try {
          await api.linkPin(link.edge, this.at, span[0], span[1]);
          await this.draw();
        } catch (e) {
          sayTrouble(this.note, e, "repair_link");
        }
      }),
    );
    if (link.changed.length > 0 && !link.mine) {
      box.append(button(say("linksUndo"), say("linksUndoWhy"), () => this.repair(link, "undo")));
    }
    return box;
  }

  private async repair(link: LinkRow, does: string, value?: string): Promise<void> {
    try {
      await api.linkRepair(link.edge, does, value);
      await this.draw();
    } catch (e) {
      sayTrouble(this.note, e, "repair_link");
    }
  }

}

/**
 * Everything the corpus and your layer say about a link (W23), as a list.
 *
 * Behind a disclosure since W37, and unchanged in content: a link layer that
 * cannot show its work is a link layer you have to take on faith.
 */
/** What a row prints for the other end: the citation, or that there is none.
 *
 * A link whose far place the corpus deleted is still a link somebody made, so
 * it stays in the list and says what became of it. */
export function placeSaid(link: LinkRow): string {
  return link.gone ? `${link.said} — ${say("concordanceNoneHere")}` : link.said;
}

export function provenance(link: LinkRow, kinds: LinkKind[]): string[] {
  const bits = [`${Math.round(link.confidence * 100)}%`, link.method];
  // Which way the arrow points, and whether anybody said so. `undeclared`
  // means the direction is the order of two CSV columns — the one fact that
  // makes a −0.15 confidence dent legible, which is why it is said here and
  // not left inside the number.
  if (link.direction === "undeclared") bits.push(say("linkUndeclared"));
  else if (link.direction === "declared") bits.push(say("linkDeclared"));
  // Which words, and who says so — the dibur hamatchil the commentary itself
  // declares, or a span you pinned (spec.md §8.4).
  if (link.span_from) bits.push(link.span_from === "pinned" ? say("onWordsYours") : say("onWords"));
  // Pinned on words this line no longer has. Unsaid, the row reads as a link
  // on the whole line, which is a different claim from the one the reader made.
  if (link.lost) bits.push(say("yoursStale"));
  if (link.label) bits.push(`"${link.label}"`);
  if (link.was && link.was !== link.kind) bits.push(`${say("wasKind")}: ${kindSaid(kinds, link.was)}`);
  if (link.changed.length > 0) bits.push(link.changed.join(", "));
  if (link.who) bits.push(link.who);
  return bits;
}

/**
 * What the closed disclosure says.
 *
 * The two things worth seeing without opening it: whether **you** have touched
 * this link, and how sure the corpus was. A summary that only said `פרטים` would
 * make a reader open all twenty rows to find the one they had rejected.
 */
function provenanceSaid(link: LinkRow): string {
  const mine = link.changed.length > 0 ? `${link.changed.join(", ")} · ` : "";
  return `${mine}${Math.round(link.confidence * 100)}%`;
}
