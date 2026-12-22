// The window: tabs, panes, and the wiring between a scroll and the column
// beside it.
//
// Everything with a decision in it is one directory up, in Rust. What happens
// here is: the reader scrolls, we ask which panes have to move and where, and
// we move them. When the answer is *nowhere*, nothing moves and the pane says
// so — see `girsa_app::beside`.

import {
  api,
  connect,
  isShell,
  whenAskedToOpen,
  whenAskedToSearch,
  pickFolder,
  whenFilesDropped,
  whenFilesRead,
  type AppState,
  type Asked,
  type GedolahView,
  type Luach,
  type MarkRow,
  type Mefarshim,
  type PaneId,
  type Presence,
  type SaidPlace,
  type SuspectRow,
  type Tab,
  // Named apart from the DOM's `Text`, which is a global and would otherwise
  // win the collision silently.
  type Text as SeferText,
  type Unread,
} from "./api.ts";
import { FixBox } from "./fix.ts";
import { strip } from "./gedolah.ts";
import { build } from "./layout.ts";
import { ChainView } from "./chainview.ts";
import { BookView } from "./bookview.ts";
import { TocView } from "./tocview.ts";
import { FindHere } from "./findhere.ts";
import { ConcordanceView } from "./concordanceview.ts";
import { TimelineView } from "./timelineview.ts";
import { NavBox, intentOf } from "./navbox.ts";
import { SheetView } from "./sheetview.ts";
import { printSection } from "./printview.ts";
import { DesksView } from "./desksview.ts";
import { LinksView } from "./linksview.ts";
import { PaneView } from "./pane.ts";
import { ScanView } from "./scanview.ts";
import { Picker } from "./picker.ts";
import { SearchView } from "./search.ts";
import { duplicateWarning, landing, ShelfView, type Where } from "./shelf.ts";
import { LanePanel } from "./laneview.ts";
import { SettingsView, applyLook } from "./settingsview.ts";
import { applyRuler } from "./ruler.ts";
import { SuspectsView } from "./suspects.ts";
import { WritingView } from "./writing.ts";
import { YoursView } from "./yoursview.ts";
import { GIRSA, type Named, sefer, speak } from "./names.ts";
import { followOptions, followValue } from "./follow.ts";
import {
  fill,
  ksavAs,
  reopenAfterReload,
  say,
  speakInterface,
  switchInterfaceTo,
} from "./say.ts";
import {
  nextIn,
  POINTING_ROUND,
  pointingSaid,
  SHOWING_ROUND,
  showingSaid,
  THEME_ROUND,
  themeSaid,
} from "./toolbar.ts";
import { doorLabel, doorTitle, nothingHere } from "./mefarshim.ts";
import { route, type Caret, type Held, type Panel } from "./panel.ts";
import { presenceSaid } from "./presence.ts";
import { Latest } from "./latest.ts";
import { codeOf, sayTrouble, trouble } from "./trouble.ts";
import { whatKey, type Pressed } from "./keys.ts";
import { about, announces, ask, button, choice, field, glyph, region, shut, tap } from "./controls.ts";
import { closeOthersOrder, overflowing } from "./tabs.ts";
import { Backs, sameReturn, type ReturnPoint } from "./history.ts";
import { homeLearning, homeRecent } from "./home.ts";
import { reportText } from "./report.ts";

const root = document.querySelector<HTMLElement>("#app");
const backs = new Backs();
const picker = new Picker();
const shelf = new ShelfView();
const find = new SearchView();
const writing = new WritingView();
const fixbox = new FixBox();
const suspects = new SuspectsView();
const linksview = new LinksView();
const chainview = new ChainView();
const tocview = new TocView();
/** A sefer's own page (A4–A5, I5), opened from its shelf row or a pane header. */
const bookview = new BookView();
bookview.onChanged(() => void reload());
const yoursview = new YoursView();
/** The semantic lane's settings (spec.md §9.9, W30). Off in a fresh install,
 * and off costs nothing — so the panel is always reachable and never nags. */
const lanepanel = new LanePanel();
/** The settings panel Girsa did not have (B13). */
const settingsview = new SettingsView();
// Ctrl+F, over whichever pane the reader is standing in. One bar and not one
// per pane: the reader is looking for a phrase, not opening a tool, and two
// bars with two counts in two panes is a question nobody asked.
const findhere = new FindHere();
// A highlighted word, and every place it is said (#48). One column, like the
// bar above: the reader is asking about one word at a time.
const concordance = new ConcordanceView();
// The authors the shelf knows, in order of time (#46). A drawer, not a
// panel of settings: it is about who wrote the seforim and where to open them.
const timeline = new TimelineView();
const navbox = new NavBox();
const sheetview = new SheetView();
const desksview = new DesksView();
const views = new Map<PaneId, PaneView>();
/** Panes holding a scan (W25). A second map rather than a union: a scan has no
 * lines, so none of the questions asked of a reading pane — what is
 * highlighted, which line is this, what corrections are on it — have an answer
 * here, and `views.get` coming back empty for a scan pane is the right answer
 * to every one of them. */
const scans = new Map<PaneId, ScanView>();
let state: AppState | null = null;
/** The last position each pane reported, so a repeat scroll is not re-asked. */
const reported = new Map<PaneId, string>();
/**
 * One answer sequence per leader pane: only the newest `moved` answer draws.
 *
 * Two quick scrolls put two IPC calls in flight, and nothing about a promise
 * queue orders their *answers* — an older one resolving later would drag every
 * follower (and fraction-follower, and scan page turn) back to where the reader
 * had already left. `reported` dedupes identical positions but cannot order
 * different ones; this is the same `Latest` the other panels take.
 */
const movers = new Map<PaneId, Latest>();
/**
 * Slug → **both** of a sefer's titles, so a tab is labelled `ברכות` and not
 * `bavli/berakhot`. Filled in as seforim are opened.
 *
 * Both, and not the rendered name, because which of the two to print is a pure
 * function of data the window already holds — `titleIn`. Holding only the
 * rendered one is why switching the interface language used to **re-fetch every
 * open sefer over IPC**, an 18,000-segment Mishnah Berurah included, to change
 * which of two strings a tab prints.
 */
const named = new Map<string, Named>();

function titleOf(slug: string): string {
  const held = named.get(slug);
  return held ? sefer(held) : slug;
}

/**
 * Every panel's element, in one list, put into the document **once**.
 *
 * # The bug this shape exists to make impossible
 *
 * `main()` appended eleven panels and `draw()` then called
 * `root.replaceChildren(chrome, …)` with a hand-written list of **eight** of
 * them. So from the first redraw — which is boot — `settingsview` and `writing`
 * were no longer in the document at all, and their buttons still worked
 * perfectly: `toggle()` set `hidden = false` on a node nobody was rendering.
 *
 * The reader's fourth and thirteenth bugs, and they are one bug:
 *
 * > *"hagdaros does absolutely nothing - nothing opens."*
 * > *"ksov does nothing."*
 *
 * There was already a frozen list of the panels in this file — `PANELS`, added
 * after two panels were forgotten from the *keyboard* table, with a test that
 * sweeps this module for anything constructed here and missing from it. It knew
 * about `settingsview` and `writing`. The DOM list was a second list, three
 * lines long, that nothing checked.
 *
 * So there is one list now: `PANELS` is the panels, and this is derived from it.
 * `draw()` replaces the chrome and touches nothing else, so a panel cannot be
 * removed from the document by a redraw — and a twelfth panel is in the document
 * the moment it is in `PANELS`, which is the moment its Escape works.
 */
function panelElements(): HTMLElement[] {
  return PANELS.map((held) => held.panel.element);
}

async function main(): Promise<void> {
  if (!root) return;
  await connect();
  // The chrome is a single node that `draw()` replaces; the panels sit beside
  // it and are never rebuilt.
  const chrome = document.createElement("div");
  chrome.className = "app";
  root.append(chrome, ...panelElements());
  // C10: the page's verbs at the pointer — the same actions as the toolbar and
  // keys, put where the reader is already looking.
  root.addEventListener("contextmenu", (event) => {
    const target = event.target;
    if (!(target instanceof Element)) return;
    if (target.closest("input, textarea, select, [contenteditable='true'], .book-menu")) return;
    const paneEl = target.closest<HTMLElement>(".pane");
    if (!paneEl) return;
    const paneId = Number(paneEl.dataset.pane);
    if (!Number.isInteger(paneId)) return;
    event.preventDefault();
    void whenFocused(paneId);
    openPageMenu(event.clientX, event.clientY, paneId);
  });
  settingsview.onChanged(() => {
    // Everything on that panel can change how a sefer is drawn, so the panes are
    // rebuilt rather than patched.
    views.clear();
    scans.clear();
    backs.clear();
    void reload();
  });
  // Sitting down at another arrangement replaces every tab and every pane, so
  // nothing the window is holding about the old one is worth keeping — the
  // same clearing as a settings change, and for a stronger reason.
  desksview.onChanged(async () => {
    views.clear();
    scans.clear();
    backs.clear();
    await reload();
  });
  // The one setting that cannot be redrawn into place — see
  // `SettingsView.onInterfaceChanged`. Whatever is in the writing drawer goes to
  // disk first; everything else the window is holding is a copy of what Rust
  // holds, and comes back the same.
  //
  // This used to be `await writing.flush(); window.location.reload()`, and the
  // missing statement between them was the whole of finding 2: the reload
  // rebuilt every panel from a cache that had not been told about the switch
  // yet, so the window came back one language behind — in both directions,
  // until it was restarted. `switchInterfaceTo` is the write and the reload as
  // one act, in the module that owns the cache.
  settingsview.onInterfaceChanged(async (language) => {
    await writing.flush();
    switchInterfaceTo(language);
  });
  suspects.onOpen(openSuspect);
  concordance.onOpen((place, where) => tap(openSaid(place, where)));
  concordance.onClose(unlight);
  linksview.onOpen(openFound);
  // D3: *open all* in a class opens panes, not tabs, and lands each at its
  // linked place. Already-open seforim are not opened twice.
  linksview.onOpenAll(async (places) => {
    const open = tab();
    const focused = open?.panes.find((pane) => pane.id === open.focused)?.id ?? null;
    if (!open || focused === null) return;
    const have = new Set(open.panes.map((pane) => pane.slug));
    const fresh = places.filter(([slug]) => !have.has(slug));
    if (fresh.length === 0) {
      announce(say("linksOpenAllAlready"), false);
      return;
    }
    await openBesidePlaces(focused, fresh);
  });
  chainview.onOpen(openFound);
  timeline.onOpen((slug) => void openFound(slug, null));
  // The one box (#63, Ctrl+G) asks the same question a citation in a document
  // asks, through the same function, so that *what those words mean* has one
  // answer in this window. It says nothing itself: the reader is landed, or the
  // window has already announced what could not be read.
  navbox.onAsk(async (typed) => {
    await goToCitation(typed);
    return null;
  });
  // A row of an assembled sheet goes where the reference says, through the same
  // landing the reader's own citations use.
  sheetview.onGo(whenAskedFor);
  tocview.onOpen(openFound);
  shelf.onBook((slug) => tap(bookview.toggle(slug)));
  linksview.onHere(whereIAm);
  linksview.onPinTo(whatIsHighlighted);
  // The drawer asks the window for a source, because which pane is focused is
  // the window's business and not the drawer's.
  writing.onSourceWanted(sourceForBuffer);
  // Your own layer (W27). The drawer asks the window where to go and how to
  // ask a question again, for the same reason the links panel does: which pane
  // is focused is the window's business.
  yoursview.onOpen(openFound);
  yoursview.onAsk((typed) => find.askAgain(openFound, typed));
  yoursview.onChanged(repaintMarks);
  find.onKeep(keepQuery);
  findhere.onTabPanes(() => {
    const open = tab();
    if (!open) return [];
    return open.panes.flatMap((pane) => {
      const view = views.get(pane.id);
      return view
        ? [{ id: pane.id, slug: pane.slug, label: titleOf(pane.slug), pane: view }]
        : [];
    });
  });
  findhere.onFocusPane(async (target) => {
    await whenFocused(target.id);
  });
  document.addEventListener("keydown", shortcut);
  // **All four at once, because none of them waits on another.** Each is a
  // dynamic `import()` of the Tauri event module plus an IPC round trip to
  // register the listener (`api.ts`), and all four sat on the cold-start path
  // ahead of `reload()` — which is the call that puts anything on the screen.
  // Registered nose to tail they cost the sum; registered together they cost
  // the slowest. A few tens of milliseconds off an already-good number, not a
  // rescue: `docs/the-second-sitting.md` measures the cold start at 0.2–1.0 s
  // and calls it the best screen in the application.
  await Promise.all([
    whenFilesDropped(whenDropped),
    // …and which of them is being read, while it is (spec.md §5).
    whenFilesRead((progress) => {
      if (progress.doing === "done") return;
      shelf.say(`${say("readingFiles")} ${progress.what} — ${progress.done + 1}/${progress.of}`, false);
    }),
    // Ksav, or a citation clicked in a document, asking for a page (§10.6).
    whenAskedToOpen(whenAskedFor),
    whenAskedToSearch((phrase) => void find.showPhrase(openFound, phrase)),
    watchForKsav(),
  ]);
  await reload();
  // …and back to the panel the reader was standing in when the window reloaded
  // itself. A language switch is a reload (see `onInterfaceChanged` above), and
  // the reader who asked for it was inside the settings panel — so the reload
  // that relabelled the panel also dismissed it: *"Setting the language closes
  // settings immediately."* Read once and cleared, in `say.ts`.
  if (reopenAfterReload() === "settings") await settingsview.show();
}

/** Something asked for a place: Ksav over the loopback, or a `girsa://` link
 * clicked in a Word document or a compiled PDF. It arrives already turned into
 * a segment id, so this is the same landing a search result gets. */
async function whenAskedFor(landing: Asked): Promise<void> {
  await openFound(landing.slug, landing.id);
  announce(`${say("opened")} — ${landing.ref}`, false);
}

/** Put the section the reader is standing in onto paper, after asking for an
 * optional range and whether their marks should ride along (G12). */
async function printHere(): Promise<void> {
  const open = tab();
  const pane = open ? views.get(open.focused) : undefined;
  const at = pane?.here();
  if (!pane || !at) {
    announce(say("printNothingOpen"), true);
    return;
  }
  openPrintPanel(at, pane.slug);
}

let printPanel: HTMLElement | null = null;

function closePrintPanel(): void {
  printPanel?.remove();
  printPanel = null;
}

/** Resolve a typed place to a segment id: a full id is already one, a citation
 * asks the same command the go-to box uses. */
async function resolvePrintPlace(typed: string, fallback: string): Promise<string> {
  const clean = typed.trim();
  if (!clean || clean === fallback) return fallback;
  if (clean.startsWith("girsa:")) return clean;
  const asked = await api.citeOpen(clean);
  return asked.id;
}

function openPrintPanel(at: string, slug: string): void {
  closePrintPanel();
  closeDatePanel();
  const panel = document.createElement("div");
  panel.className = "print-panel";
  panel.setAttribute("role", "dialog");
  panel.setAttribute("aria-label", say("printRange"));
  panel.append(about(say("printRangeWhy")));
  const from = field(say("printRangeFrom"), { className: "print-from", value: at });
  const to = field(say("printRangeTo"), { className: "print-to", value: at });
  const marks = field(say("printIncludeMarks"), { type: "checkbox", className: "print-marks-box" });
  const row = document.createElement("div");
  row.className = "print-panel-row";
  row.append(from, to, marks);
  const actions = document.createElement("div");
  actions.className = "print-panel-actions";
  const go = button(say("print"), say("printWhy"), () => {
    closePrintPanel();
    tap(runPrint(at, slug, from.value, to.value, marks.checked));
  });
  actions.append(go, shut(() => closePrintPanel()));
  panel.append(row, actions);
  // Escape closes it and Enter prints, the same way the date panel beside it
  // behaves — it was the one dialogue in the window with no key handler, so
  // Escape did nothing on a panel that was covering the page, and the only way
  // out was the mouse.
  panel.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      closePrintPanel();
    }
    if (event.key === "Enter") {
      event.preventDefault();
      event.stopPropagation();
      go.click();
    }
  });
  document.body.append(panel);
  printPanel = panel;
  from.focus();
}

async function runPrint(
  at: string,
  slug: string,
  fromTyped: string,
  toTyped: string,
  includeMarks: boolean,
): Promise<void> {
  try {
    const from = await resolvePrintPlace(fromTyped, at);
    const to = await resolvePrintPlace(toTyped, at);
    const marks = includeMarks ? await api.marksIn(slug) : undefined;
    const what = await printSection(at, {
      from: from !== at || to !== at ? from : undefined,
      to: from !== at || to !== at ? to : undefined,
      marks,
    });
    // Said out loud, because a print dialogue tells the reader that something
    // happened and not what — and on a machine whose printer is a PDF writer,
    // the file lands under a name nobody chose.
    announce(`${say("printReady")} — ${what}`, false);
  } catch (e) {
    announce(trouble(e, "print").said, true, trouble(e, "print").detail);
  }
}

let datePanel: HTMLElement | null = null;

function closeDatePanel(): void {
  datePanel?.remove();
  datePanel = null;
}

/** H3: convert one date between the civil and Hebrew calendars. */
function openDatePanel(): void {
  closeDatePanel();
  closePrintPanel();
  const panel = document.createElement("div");
  panel.className = "print-panel";
  panel.setAttribute("role", "dialog");
  panel.setAttribute("aria-label", say("dateConvert"));
  panel.append(about(say("dateConvertWhy")));
  const mode = choice(say("dateModeLabel"), "date-mode");
  for (const [value, label] of [
    ["civil", say("dateModeCivil")],
    ["hebrew", say("dateModeHebrew")],
  ] as const) {
    const option = document.createElement("option");
    option.value = value;
    option.textContent = label;
    mode.append(option);
  }
  const now = new Date();
  const year = field(say("dateYear"), {
    className: "date-year",
    inputMode: "numeric",
    value: String(now.getFullYear()),
  });
  const month = field(say("dateMonth"), {
    className: "date-month",
    inputMode: "numeric",
    value: String(now.getMonth() + 1),
  });
  const day = field(say("dateDay"), {
    className: "date-day",
    inputMode: "numeric",
    value: String(now.getDate()),
  });
  const out = document.createElement("p");
  out.className = "date-out";
  out.setAttribute("role", "status");
  const run = (): void => {
    tap((async () => {
      try {
        const y = Number.parseInt(year.value, 10);
        const m = Number.parseInt(month.value, 10);
        const d = Number.parseInt(day.value, 10);
        if (!Number.isInteger(y) || !Number.isInteger(m) || !Number.isInteger(d)) {
          out.textContent = say("dateInvalid");
          return;
        }
        const answer = await api.convertDate(mode.value as "civil" | "hebrew", y, m, d);
        out.textContent = `${say("dateCivil")}: ${answer.civil.year}/${answer.civil.month}/${answer.civil.day} · ${say("dateHebrew")}: ${answer.hebrew_said} · ${answer.weekday}`;
      } catch (e) {
        out.textContent = trouble(e, "date").said;
      }
    })());
  };
  const row = document.createElement("div");
  row.className = "print-panel-row";
  row.append(mode, year, month, day);
  const actions = document.createElement("div");
  actions.className = "print-panel-actions";
  actions.append(
    button(say("dateGo"), say("dateGoWhy"), run),
    shut(() => closeDatePanel()),
  );
  panel.append(row, out, actions);
  panel.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      event.stopPropagation();
      run();
    }
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      closeDatePanel();
    }
  });
  document.body.append(panel);
  datePanel = panel;
  year.focus();
}

/**
 * Today's luach, asked with **this machine's own date**.
 *
 * `new Date()` and not a clock in Rust: `std::time` knows the seconds since
 * 1970 and nothing about which day that is where the reader is sitting, and a
 * UTC answer is the previous evening in New York.
 */
async function todaysLuach(): Promise<Luach | null> {
  const now = new Date();
  try {
    // The hour goes with the date. A daf turns over in the evening and this
    // machine's clock is the only thing that knows what time it is there;
    // which hour counts as the evening is a setting Rust holds.
    return await api.luach(
      now.getFullYear(),
      now.getMonth() + 1,
      now.getDate(),
      now.getHours(),
    );
  } catch {
    // A shelf that will not open is already said elsewhere; a toolbar button
    // is not the place to report it a second time.
    return null;
  }
}

/** Put today's daf on the button, or leave the button hidden. */
async function sayTodaysDaf(on: HTMLElement): Promise<void> {
  const luach = await todaysLuach();
  const daf = luach?.today.find((l) => l.key === "daf-yomi");
  if (!luach || !daf) return;
  on.textContent = `${say("dafYomi")} · ${daf.place}`;
  // The Hebrew date and where the cycle stands, on hover — the two facts a
  // reader wants beside the daf and neither of which is worth a second line of
  // toolbar.
  const tomorrow = luach.tomorrow.find((l) => l.key === "daf-yomi");
  const lines = [`${luach.weekday}, ${luach.hebrew}`, `${daf.day} / ${daf.of}`];
  if (tomorrow) lines.push(`${say("tomorrow")}: ${tomorrow.place}`);
  if (!daf.here) lines.push(say("dafYomiNotHere"));
  on.title = lines.join(" · ");
  on.hidden = false;
  on.classList.toggle("is-quiet", !daf.here);
}

/** Open today's daf, by the same road a citation takes. */
async function openTodaysDaf(): Promise<void> {
  const luach = await todaysLuach();
  const daf = luach?.today.find((l) => l.key === "daf-yomi");
  if (!daf) return;
  if (!daf.here) {
    announce(`${daf.place} — ${say("dafYomiNotHere")}`, true);
    return;
  }
  await goToCitation(daf.reference);
}

/**
 * Follow a citation the reader wrote themselves (W19).
 *
 * The refusal is said out loud rather than swallowed. A citation of a sefer
 * that is not on this shelf is the commonest thing that can go wrong here —
 * you can write *עיין קצות סימן ג'* whether or not you have the Ketzos — and a
 * click that silently does nothing reads as a broken window rather than as a
 * sefer you have not imported.
 */
async function goToCitation(reference: string): Promise<void> {
  try {
    // #63: read what was typed before handing it to `cite_open`, because that
    // command parses **one** citation and a comma-separated pair is two. Given
    // whole, it answers with an address that has a sefer's name in the middle
    // of it — which resolves, opens, and is the wrong page.
    const answer = await api.navAsk(reference);
    if (answer.kind === "go") {
      await whenAskedFor(answer.landing);
      return;
    }
    // **What could not be read is said, not swallowed.** Before #74 one
    // ambiguous member made the whole list *nothing matched*, which is the one
    // answer that tells a reader their words meant nothing — and it was untrue.
    // The parts that did resolve are still opened; the parts that did not are
    // named, because a partial answer that says which part is missing is a
    // different thing from a refusal.
    // **The parentheses.** `(berachos 2a, shabbos 3b)` is one page holding both
    // passages, and this is the surface that makes the flag mean something.
    const intent = intentOf(answer);
    // A name the lexicon does not hold and the shelf does (#63) is a **question**,
    // and the answer it offers is the reader's own line with the name corrected —
    // the address they typed survives, which is what makes accepting it useful.
    if (intent.what === "didYouMean" || intent.what === "which") {
      const said = intent.what === "didYouMean" ? say("didYouMean") : say("whichDidYouMean");
      if (navbox.isOpen) {
        navbox.offer(
          said,
          intent.corrected.map((line) => ({ label: line, typed: line })),
        );
      } else {
        // A citation in a document, asked from the reading rather than from the
        // box: there is nowhere to put a button, so the question is a sentence.
        announce(`${said} ${intent.corrected.join(" / ")}`, true);
      }
      return;
    }
    if (intent.what === "sheet") {
      await sheetview.show(intent.refs);
      if (intent.unread.length > 0) announce(saidUnread(intent.unread), true);
      return;
    }
    const unread = answer.kind === "several" ? answer.unread : [];
    if (answer.kind === "several" && answer.refs.length > 1) {
      // One at a time until the sheet exists (#63's remaining half), and said
      // out loud, because opening the first of three silently would read as
      // the other two not being found.
      await whenAskedFor(await api.citeOpen(answer.refs[0]));
      announce(
        `${answer.refs.length}: ${answer.refs.join(", ")}${besideUnread(unread)}`,
        unread.length > 0,
      );
      return;
    }
    if (answer.kind === "several" && answer.refs.length === 1 && unread.length > 0) {
      await whenAskedFor(await api.citeOpen(answer.refs[0]));
      announce(saidUnread(unread), true);
      return;
    }
    await whenAskedFor(await api.citeOpen(reference));
  } catch (e) {
    announce(trouble(e, "open_ref").said, true);
  }
}

/** What one unread part of a list asked for, in the window's own words. */
function saidUnread(unread: Unread[]): string {
  return unread
    .map((one) => {
      switch (one.kind) {
        case "whichSefer":
          return `${one.typed} is a place, but not inside which sefer — say the sefer`;
        case "nothing":
          return `no sefer here answers to ${one.typed}`;
        case "choice":
          return `${one.typed} could be ${one.refs.length} places`;
      }
    })
    .join("; ");
}

/** The same, appended to a line about the parts that did resolve. */
function besideUnread(unread: Unread[]): string {
  return unread.length === 0 ? "" : ` — and ${saidUnread(unread)}`;
}

/** Whether Ksav is there. Polled while the window is open, because the answer
 * changes without anything telling us: Ksav is a separate application and a
 * reader starts and stops it whenever they like. */
let ksav: Presence = { state: "not_running" };

/**
 * Ask whether Ksav is there — at boot, and **at the moment of a send**.
 *
 * # The interval is gone, and the deletion test had already been run
 *
 * `spec.md:759` says *"each app shows whether its sibling is live, so the
 * affordance is never offered when it would fail."* This half implemented it
 * with a `setInterval` every 5,000 ms for the life of the window. **The other
 * half implements nothing** — Ksav has no poller and no `girsaPresence`; with
 * Girsa installed but shut, the call goes out, fails, and lands in its error
 * vocabulary as *"גִּרְסָא אינה פועלת — פתחו אותה ונסו שוב"*.
 *
 * It works. Nobody noticed the asymmetry, which means the experiment of *not*
 * polling has been running in production, in the other application, the whole
 * time.
 *
 * What does **not** survive that is polling to decide whether to draw a button.
 * An IPC round-trip every five seconds, forever, so that a toolbar can be right
 * about something the send itself finds out in the same instant.
 *
 * What does survive is `Presence::Stale` — the endpoint file outlived its
 * listener — which is a real fact `girsa-post` computes and no error string can
 * reconstruct. `presence.ts` is right that collapsing it away *"throws away the
 * only one of the three that is actionable"*. So the **function** stays and the
 * interval goes: once at boot for the chip, and again before each send, which
 * is the only moment the answer changes anything.
 */
async function watchForKsav(): Promise<void> {
  if (!isShell()) return;
  await lookForKsav();
}

async function lookForKsav(): Promise<void> {
  if (!isShell()) return;
  const now = await api.ksavPresence();
  // Redrawn only when it changed: a toolbar that rebuilds itself takes the
  // reader's text selection with it.
  if (now.state !== ksav.state) {
    ksav = now;
    document.querySelector(".tools")?.replaceWith(toolBar());
  } else {
    ksav = now;
  }
  writing.setKsav(now);
}

/** Files dropped on the window become seforim (spec.md §5). */
async function whenDropped(paths: string[]): Promise<void> {
  if (paths.length === 0) return;
  if (!shelf.isOpen) await shelf.show(openSeferAt);
  shelf.say(`${say("readingFiles")} ${paths.length} ${say("files")}…`, false);
  try {
    const dropped = await api.addMine(paths);
    await shelf.refresh();

    const added = dropped.added.map(sefer).join(", ");
    // Both halves, always. A drop that half-worked and said nothing leaves a
    // reader believing a sefer is on the shelf when it is not.
    const refused = dropped.refused.map((r) => r.why).join(" · ");
    const duplicates = dropped.duplicates
      .map((d) => duplicateWarning(d.file, sefer(d.existing)))
      .join(" · ");
    const warning = duplicates ? ` — ${duplicates}` : "";
    if (dropped.added.length > 0 && dropped.refused.length === 0) {
      shelf.say(`${say("addedSeforim")}: ${added}${warning}`, false);
    } else if (dropped.added.length > 0) {
      shelf.say(`${say("addedSeforim")}: ${added} — ${say("refusedSeforim")}: ${refused}${warning}`, true);
    } else {
      shelf.say(refused || say("nothingAdded"), true);
    }
  } catch (e) {
    // The drop failed outright — the personal layer would not take it, the
    // command refused — and *reading N files…* used to sit on the shelf for
    // ever, a promise nothing ever kept.
    shelf.say(trouble(e).said, true);
  }
}

/**
 * A sefer the reader picked, put where they asked for it.
 *
 * # The tab was the only destination
 *
 * > *"add to that a way to open a new sefer in the same tab/workspace."*
 *
 * A tab in Girsa is not one sefer: a Gemara with its Rashi and its Tosafos is
 * **one** tab and three panes, and that is the shape the whole reading side is
 * built around. But the only way to build it was the mefarshim door, which
 * offers the seforim the link graph places on the one you are reading — so two
 * seforim a reader wants side by side, that nothing declares about each other,
 * could not be put side by side at all. Every other route opened a tab.
 *
 * `"here"` splits the focused pane, which is the same call the mefarshim door
 * makes ([`openBeside`]) and therefore the same following behaviour: the new
 * pane keeps step with the one it was opened from.
 *
 * With nothing open there is no *here*, and it opens a tab rather than refusing
 * — which is the answer to *put this beside what I am reading* when there is
 * nothing being read.
 */
async function openSeferAt(slug: string, where: Where = "tab"): Promise<void> {
  const open = tab();
  const focused = open?.panes.find((pane) => pane.id === open.focused)?.id ?? null;
  const goes = landing(where, focused);
  if (goes !== "tab") {
    await openBeside(goes.beside, [slug]);
    return;
  }
  // `＋` said *a new tab*, so it makes one — even for a sefer already open. See
  // `Workspace::open_again`: going to the open one is right for a click on a
  // shelf row and wrong for the one control named after making a tab.
  await api.openTab(slug, where === "newTab");
  await reload();
}

/** The plain click, which has always meant a tab of its own. */
async function openTab(slug: string): Promise<void> {
  await openSeferAt(slug, "tab");
}

async function reload(): Promise<void> {
  state = await api.state();
  // **A number, not a percentage.** `styles.css` scales every reading size with
  // `calc(19px * var(--reading-size) / 100)`, and `calc` cannot multiply a
  // length by a percentage — the declaration is invalid at computed-value time
  // and thrown away. So `א+`, `א−`, `Ctrl+=`, `Ctrl+-` and the size row in the
  // settings panel all worked perfectly, wrote the session, redrew the window
  // and changed nothing anybody could see. The reader's fourth bug, second half:
  // *"Same for the two font size buttons."*
  document.documentElement.style.setProperty("--reading-size", String(state.text_size));
  // And the mefarshim, which are a second setting: *"a separate control for
  // mefarshim and top level."*
  document.documentElement.style.setProperty(
    "--mefarshim-size",
    String(state.mefarshim_size),
  );
  // The language the **seforim** are named in (W41), set once from the session so
  // that every `sefer()` in every module answers the same way.
  speak(state.language);
  // …and the language the **window** speaks, which is a different setting and
  // used to be no setting at all.
  speakInterface(state.interface);
  // How the reading looks (B13): theme, the two fonts, leading and measure. On the
  // document as custom properties, so `styles.css` keeps owning the appearance.
  applyLook(state.look);
  // **What every open sefer is called, before anything is drawn.**
  //
  // `named` used to be filled only when a pane was *drawn*, so after a restart
  // every tab but the active one was labelled with its English internal id —
  // `bavli/tosafot-on-berakhot +1 | mishnah-berurah | bavli/shabbat` — as the
  // first thing on screen, every launch. A tab knew its Hebrew name only while
  // the pane that made it was in memory; a restored tab is drawn from the
  // session file, which stores the slug, and nothing asked the catalogue what
  // that slug is called.
  //
  // It costs one call and no sefer is opened.
  await nameTheOpenSeforim();
  await draw();
}

/** Fill `named` for every slug in every tab, from the catalogue. */
async function nameTheOpenSeforim(): Promise<void> {
  const wanted = [
    ...new Set(
      (state?.workspace.tabs ?? []).flatMap((open) => open.panes.map((pane) => pane.slug)),
    ),
  ].filter((slug) => !named.has(slug));
  if (wanted.length === 0) return;
  try {
    for (const card of await api.titles(wanted)) named.set(card.slug, card);
  } catch {
    // The catalogue is not there — a window with no corpus. `titleOf` falls
    // back to the slug, which is what it did before and is at least a name.
  }
}

function tab(): Tab | null {
  return state?.workspace.tabs[state.workspace.active] ?? null;
}

/** Put the freshly built chrome where the old one was, leaving the panels
 * alone — see [`panelElements`]. */
function replaceChrome(chrome: HTMLElement): void {
  const standing = root?.querySelector<HTMLElement>(":scope > .app");
  if (standing) standing.replaceWith(chrome);
  else root?.prepend(chrome);
}

async function draw(): Promise<void> {
  if (!root || !state) return;
  const chrome = document.createElement("div");
  chrome.className = "app";
  chrome.append(tabBar(), toolBar());

  const open = tab();
  if (!open) {
    chrome.append(nothingOpen());
    replaceChrome(chrome);
    return;
  }

  // The mefarshim beside the sefer, and the shelf they are kept for (#44).
  // Over the columns it is about, and only where Rust has something to say.
  if (state.gedolah) chrome.append(mefarshimStrip(state.gedolah));

  const { root: boxes, slots } = build(open.layout, state.share_bounds, {
    onRatio: (split, ratio) => void api.setRatio(split, ratio),
    // Both redraw, because both change the shape of the tree and the tree is
    // what this function walks. `setRatio` does not: the drag has already moved
    // the boxes and a redraw would rebuild every pane under a reader who is
    // still holding the mouse button down.
    onTurn: (split) => void api.turnSplit(split).then(() => reload()),
    onSwap: (split) => void api.swapSplit(split).then(() => reload()),
  });
  boxes.classList.add("panes");
  boxes.setAttribute("role", "main");
  boxes.setAttribute("aria-label", say("theReading"));
  chrome.append(boxes);
  replaceChrome(chrome);

  // Panes that are no longer open go, and the ones that stayed keep their
  // scroll position rather than being rebuilt underneath the reader.
  for (const id of [...views.keys()]) {
    if (!open.panes.some((p) => p.id === id)) views.delete(id);
  }
  for (const id of [...scans.keys()]) {
    if (!open.panes.some((p) => p.id === id)) scans.delete(id);
  }
  for (const id of [...reported.keys()]) {
    if (!open.panes.some((p) => p.id === id)) {
      reported.delete(id);
      movers.delete(id);
    }
  }

  // **Every fresh pane's reads, started together.**
  //
  // Each pane used to be three awaits in a serial loop: `openSefer` (~11 ms),
  // `marksIn` (0.07 s for Berakhot) and the mefarshim list. Three columns —
  // the picture on the front of the README — paid all nine one after another,
  // and no pane's chain depends on any other pane's.
  //
  // Only the *reads* are moved. Everything below still happens in pane order,
  // one at a time, because it writes to the DOM and to `views`/`scans`/`named`
  // — and because a pane that appears before the one to its right is not a
  // thing worth racing for.
  //
  // The promises resolve rather than reject, so a pane whose sefer will not
  // read cannot leave an unhandled rejection sitting in a queue while the loop
  // is still working through the panes ahead of it.
  const reads = new Map<PaneId, Promise<PaneRead>>();
  for (const pane of open.panes) {
    if (!slots.has(pane.id)) continue;
    if (views.has(pane.id) || scans.has(pane.id)) continue;
    reads.set(pane.id, readPane(pane.slug));
  }

  for (const pane of open.panes) {
    const slot = slots.get(pane.id);
    if (!slot) continue;
    const chosen = state?.book_fonts?.[pane.slug];
    if (chosen) slot.style.setProperty("--hebrew-chosen", chosen);
    else slot.style.removeProperty("--hebrew-chosen");
    const look = state?.book_looks?.[pane.slug];
    if (look?.paper) slot.dataset.paper = look.paper;
    else delete slot.dataset.paper;
    if (look?.column_ch && look.column_ch > 0) {
      slot.style.setProperty("--measure", `${look.column_ch}ch`);
    } else {
      slot.style.removeProperty("--measure");
    }
    const held = views.get(pane.id) ?? scans.get(pane.id);
    if (held) {
      slot.replaceChildren(held.element);
      held.setFocused(open.focused === pane.id);
      held.setFollowing(followLabel(pane.follows));
      continue;
    }

    // Which of the two reading modes this is (spec.md §6.2, §6.3). The card
    // says, because the window has to know before it builds a pane — and
    // because a PDF opened into the reading pane is a sefer of blank lines,
    // which is what this window did until W25.
    //
    // Caught, because this was the whole of *"the body below the error is black
    // and empty"*. A restored tab whose sefer will not open — the corpus is
    // gone, the slug was renamed by a re-import — threw out of the middle of
    // this loop, after the chrome had been placed and before any pane was
    // built. The reader got a toolbar over an unlabelled black rectangle, and
    // every pane after the failing one was never drawn either.
    const read = await reads.get(pane.id);
    if (!read || "trouble" in read) {
      sayTrouble(slot, read?.trouble, "read_page");
      slot.classList.add("pane-broken");
      continue;
    }
    const { text } = read;
    named.set(pane.slug, text.work);
    // The tab was drawn before the title was known.
    redrawTabs();

    if (text.work.scan) {
      const scan = new ScanView(pane.id, pane.slug, whenMoved, whenFocused, (text) => {
        void find.showPhrase(openFound, text);
      });
      scans.set(pane.id, scan);
      addScanControls(scan, pane.id);
      slot.replaceChildren(scan.element);
      scan.setFocused(open.focused === pane.id);
      scan.setFollowing(followLabel(pane.follows));
      // The same resolve-not-reject rule the sefer branch above keeps, which
      // this branch was the one place without: a PDF that has moved, or an
      // asset protocol that refuses, threw out of the middle of this loop —
      // and every pane after it went undrawn behind an unhandled rejection,
      // which is the black-rectangle incident wearing a different file.
      try {
        const opened = await api.scan(pane.slug);
        await scan.show(opened, opened.at);
      } catch (e) {
        scans.delete(pane.id);
        sayTrouble(slot, e, "read_page");
        slot.classList.add("pane-broken");
      }
      continue;
    }

    const view = new PaneView(pane.id, pane.slug, whenMoved, whenFocused);
    views.set(pane.id, view);
    addControls(view, pane.id);
    slot.replaceChildren(view.element);
    view.setFocused(open.focused === pane.id);
    view.setFollowing(followLabel(pane.follows));
    view.show(text, pane.at ?? null);
    // Your highlights, where Rust placed them against the same lines this pane
    // was just sent (W27). One call for the sefer rather than one a line —
    // asked for above, beside the sefer itself.
    //
    // `null` where the read failed. It is not fatal here and it was: the marks
    // call sat outside the `try` above, so one sefer whose layer would not read
    // threw out of the middle of this loop and every pane after it went
    // undrawn. `repaintMarks` already swallows the same failure for the same
    // reason.
    if (read.marks) view.setMarks(read.marks);
    // And which lines the mefarshim you ticked speak on (W43). Also one call:
    // `inbound.jsonl` is one file per sefer, and reading Berakhot's 21,065 rows
    // into per-line answers takes 0.07s.
    view.whenComments((at) => void openComments(view, at));
    // A citation in your own writing, clicked (W19). The same landing a
    // `girsa://` link from Ksav takes, because it is the same question.
    view.whenCiting((reference) => void goToCitation(reference));
    // #106: a click is a jump to the corresponding line in every related
    // column, even when shared scrolling is off. `pick` uses the same placement
    // algorithm but does not change which panes follow this one.
    view.whenPicked((at) => void whenPicked(pane.id, at));
    view.setMefarshim(read.mefarshim.marked, tickedCount(read.mefarshim));
    // A pane built while a word is lit is lit too (#48). The marks live on the
    // pane and a pane does not outlive its tab, so a reader who followed a
    // place to another sefer and came back would otherwise come back to a page
    // that had stopped answering the question still open beside it.
    const form = concordance.form;
    if (form !== null) tap(lightUp(view, form));
  }
  prefetchOtherScans();
}

/** C4: warm the current page of every other open scan, one at a time. */
let prefetchRun: number | null = null;
function prefetchOtherScans(): void {
  if (prefetchRun !== null || scans.size === 0) return;
  const queue = [...scans.values()];
  const step = (): void => {
    const next = queue.shift();
    if (!next) {
      prefetchRun = null;
      return;
    }
    void next
      .prefetchCurrent()
      .catch(() => {})
      .finally(() => {
        if (queue.length > 0) prefetchRun = window.setTimeout(step, 80);
        else prefetchRun = null;
      });
  };
  prefetchRun = window.setTimeout(step, 250);
}

/**
 * What one pane needs before it can be built.
 *
 * `trouble` and not a rejection, because these are started for every pane at
 * once and awaited one at a time — a rejected promise nobody has reached yet
 * is an unhandled rejection in every browser.
 */
type PaneRead =
  | { text: SeferText; marks: MarkRow[] | null; mefarshim: Mefarshim }
  | { trouble: unknown };

/** One pane's three reads: the sefer, your marks on it, and its mefarshim. */
async function readPane(slug: string): Promise<PaneRead> {
  let text: SeferText;
  try {
    text = await api.openSefer(slug);
  } catch (trouble) {
    return { trouble };
  }
  const mefarshim = mefarshimFor(slug);
  // A scan has no lines to place marks against; `ScanView` asks its own way.
  if (text.work.scan) return { text, marks: null, mefarshim: await mefarshim };
  const marks = api.marksIn(slug).catch(() => null);
  return { text, marks: await marks, mefarshim: await mefarshim };
}

/** Ask again where your highlights land, after your layer changed. */
async function repaintMarks(): Promise<void> {
  // One `marksIn` per view, all at once. Same shape as `draw` and the same
  // argument: three panes' answers do not depend on each other, and each is a
  // 0.07 s read.
  const asked = [...views.values()].map(
    async (view) =>
      [view, await api.marksIn(view.slug).catch(() => null)] as const,
  );
  for (const [view, marks] of await Promise.all(asked)) {
    // A pane whose sefer has gone — a note you just deleted — has no marks to
    // draw and is about to be closed by the reload that follows.
    if (marks) view.setMarks(marks);
  }
}

/**
 * The door, doing both jobs.
 *
 * One list: click a row and that sefer opens in the column beside this one, which
 * is the split the reader asked to keep; tick a row and its comments are marked
 * on the lines they are about. Both were asked for in the same breath, so they
 * are behind the same button.
 */
async function openMefarshim(id: PaneId): Promise<void> {
  const pane = tab()?.panes.find((p) => p.id === id);
  if (!pane) return;
  const slug = pane.slug;
  picker.openBeside({
    slug,
    title: titleOf(slug),
    mefarshim: await mefarshimFor(slug),
    chosen: async (opened) => {
      await openBeside(id, opened);
    },
    tick: (work, on) => void tickMefaresh(slug, work, on),
    pair: (work, on) => void pairAlongside(slug, work, on),
  });
}

/**
 * The strip over the columns: who is beside the sefer, and the shelf they are
 * kept for (#44).
 *
 * Everything on it comes from `state.gedolah`, and everything it does is one
 * command and a `reload` — the strip is redrawn from what Rust says the tab is
 * now, rather than patched to what this function expects it to have become.
 */
function mefarshimStrip(view: GedolahView): HTMLElement {
  const shelfSaid = (key: string): string =>
    view.shelves.find((shelf) => shelf.key === key)?.title ?? key;
  return strip(view, {
    open: (works) => openBeside(view.base, works),
    keep: async (shelf) => {
      try {
        await api.keepMefarshim(shelf);
        announce(fill("gedolahKept", { shelf: shelfSaid(shelf) }), false);
      } catch (e) {
        const t = trouble(e, "keep_mefarshim");
        announce(t.said, true, t.detail);
      }
      await reload();
    },
    forget: async (shelf) => {
      try {
        await api.forgetMefarshim(shelf);
        announce(fill("gedolahForgot", { shelf: shelfSaid(shelf) }), false);
      } catch (e) {
        const t = trouble(e, "keep_mefarshim");
        announce(t.said, true, t.detail);
      }
      await reload();
    },
    titleOf,
  });
}

/**
 * Open one or more seforim in columns beside this one.
 *
 * > *"there should be a way to open at one time multiple windows with multiple
 * > meforshim."*
 *
 * There was not: the door closed on the first click and each further mefaresh
 * cost the whole round trip again — open the door, find the row, click, watch it
 * shut. Each new column is split off the **one before it** rather than all off
 * the base, so three mefarshim beside a Gemara are three columns of even width
 * instead of one wide one and two slivers; and every one of them follows the
 * base, because that is what a reader means by putting them there.
 */
async function openBeside(id: PaneId, seforim: string[]): Promise<void> {
  let from = id;
  for (const slug of seforim) {
    const opened = await api.split(from, "vertical", slug, true);
    if (opened === null) break;
    // Each pane follows the sefer the reader is actually reading, not the
    // mefaresh that happens to be beside it — `workspace::split` follows the
    // pane it was split from, which for the second mefaresh onward is the first
    // mefaresh. Every commentary keeps step with the daf.
    if (from !== id) await api.setFollows(opened, id);
    from = opened;
  }
  await reload();
}

/** Open several seforim as panes beside one, each at a given place (D3). */
async function openBesidePlaces(id: PaneId, places: [string, string][]): Promise<void> {
  let from = id;
  const landed: [PaneId, string][] = [];
  for (const [slug, at] of places) {
    const opened = await api.split(from, "vertical", slug, true);
    if (opened === null) break;
    if (from !== id) await api.setFollows(opened, id);
    landed.push([opened, at]);
    from = opened;
  }
  await reload();
  for (const [pane, at] of landed) {
    views.get(pane)?.goTo({ kind: "at", ids: [at] }, "linked");
  }
}

/**
 * Tick one mefaresh, and redraw the markers on every pane reading this sefer.
 *
 * # Why the whole list comes back
 *
 * > *"checking off a mefarsh does not open it when its line is clicked."*
 *
 * It did not, and this is where. `choose_mefaresh` answered with the marked
 * lines and the window patched the rest of its own copy: it flipped `chosen`
 * inside `works`, and `drawMefarshim` counts that array to decide whether a
 * click on a line means anything at all (`PaneView.ticked`). But the list the
 * reader is ticking in is `listed`, which also carries the seforim running
 * alongside and every mefaresh the link graph knows and the catalogue does not.
 * Tick one of those — and on a masechta most of them are those — and `works`
 * never mentioned it, so the count stayed at zero, so the pane went on ignoring
 * clicks, so nothing opened.
 *
 * The tick-box also un-ticked itself: `listed` was not patched either, and it is
 * what the picker draws.
 *
 * Rust now answers with the whole `Mefarshim` and this holds it. One answer,
 * from the one place that builds it.
 */
async function tickMefaresh(slug: string, work: string, on: boolean): Promise<void> {
  const now = await api.chooseMefaresh(slug, work, on);
  mefarshimOf.set(slug, now);
  picker.refreshMefarshim(slug, now);
  for (const view of views.values()) {
    if (view.slug === slug) await drawMefarshim(view);
  }
}

/**
 * The reader's own claim that two seforim keep the same order (A6).
 *
 * > *"1, plus the user can add."*
 *
 * The same shape as a tick, and for the same reason: Rust answers with the
 * **whole** list, because the window patching its own copy is how a list drifts
 * from what Rust holds — which is the bug `refreshMefarshim` exists to close.
 * The row moves out of *ספרים מקושרים* and under *על סדר הספר* because Rust put
 * it there, not because this function moved it.
 */
async function pairAlongside(slug: string, work: string, on: boolean): Promise<void> {
  const now = await api.pairAlongside(slug, work, on);
  mefarshimOf.set(slug, now);
  picker.refreshMefarshim(slug, now);
  for (const view of views.values()) {
    if (view.slug === slug) await drawMefarshim(view);
  }
}

/** How many mefarshim are ticked on a sefer — over **every** group.
 *
 * `works.filter(chosen).length` counted one of the four, which is the same bug
 * as the one above wearing a different hat. */
function tickedCount(on: Mefarshim): number {
  const slugs = new Set<string>();
  for (const row of on.listed) {
    if (row.kind === "sefer" && row.choice.chosen) slugs.add(row.choice.slug);
  }
  for (const w of [...on.works, ...on.alongside]) {
    if (w.chosen) slugs.add(w.slug);
  }
  return slugs.size;
}

/**
 * Which mefarshim can be placed on which sefer, and which the reader ticked.
 *
 * Kept per sefer rather than per pane: the same masechta open in two panes has
 * one set of ticked mefarshim, because the reader ticked them on the sefer and
 * not on a column.
 */
const mefarshimOf = new Map<string, Mefarshim>();

/** Read the tick-list for a sefer, once. */
async function mefarshimFor(slug: string): Promise<Mefarshim> {
  const held = mefarshimOf.get(slug);
  if (held) return held;
  try {
    const read = await api.mefarshim(slug);
    mefarshimOf.set(slug, read);
    return read;
  } catch {
    // No link graph, or a sefer with no inbound cache. An empty tick-list is the
    // honest answer and `ticked()` says which kind of empty it is.
    return {
      works: [],
      alongside: [],
      folders: [],
      listed: [],
      marked: {},
      touched: 0,
      usual: [],
      unbuilt: null,
    };
  }
}

/** Draw the markers on a pane, for whatever is ticked now. */
async function drawMefarshim(view: PaneView): Promise<void> {
  const on = await mefarshimFor(view.slug);
  view.setMefarshim(on.marked, tickedCount(on), on.link_counts ?? {});
}

/**
 * A click on a line: what the ticked mefarshim say about it (W43).
 *
 * Otzaria's model, and the half the reader asked for that the split does not
 * answer — *of the six mefarshim I follow, which said something about **this
 * line**, and what?* The comments open under the line, not in a panel over it.
 */
async function openComments(view: PaneView, at: string): Promise<void> {
  const on = await mefarshimFor(view.slug);
  const chosen = tickedCount(on);
  try {
    const comments = await api.mefarshimAt(view.slug, at);
    view.showSaid(at, comments.said, nothingHere(comments, chosen));
  } catch (e) {
    // A read that failed is not *nobody wrote here*, and must not be shown as it.
    const t = trouble(e, "read_links");
    view.showSaid(at, [], { said: t.said, mark: "", why: "" });
  }
}

/**
 * Put the mefarshim count on a pane's beside-button.
 *
 * Failure is silent and that is deliberate: the button already works and its
 * fallback label is honest. A pane header is not the place to report that a
 * cache is cold — `linksview` already says that where it matters, in a sentence.
 */
async function nameTheDoor(control: HTMLElement, id: PaneId): Promise<void> {
  const pane = tab()?.panes.find((p) => p.id === id);
  if (!pane) return;
  try {
    const companions = await api.companions(pane.slug);
    control.textContent = doorLabel(companions);
    control.title = doorTitle(companions);
  } catch {
    // Leave `לצד` and the tooltip that came with it.
  }
}

function followLabel(leader: PaneId | undefined): string {
  if (leader === undefined) return "";
  const open = tab();
  const of = open?.panes.find((p) => p.id === leader);
  return of ? `${say("following")} ${titleOf(of.slug)}` : "";
}

/**
 * The control that ties one column's scroll to another's.
 *
 * # It was called `עוקב`
 *
 * > *"i have no clue what okev does."*
 *
 * Neither would anybody. `עוקב` is a bare participle — *following* — with no
 * object and no direction: it does not say what follows what, whether clicking
 * starts or stops it, or which of the two columns it is about. And it toggled
 * blindly: with nothing followed it grabbed `others[0]`, which on a three-way
 * split is whichever pane the layout happens to list first.
 *
 * So it is named after the thing it does — the scroll — it says which column it
 * will tie this one to, and its label is the **state it will move to**, like
 * every other control in this toolbar. The reader's eighth bug asks for exactly
 * this in so many words: *"there should be an option to link or unlink
 * scroll."*
 */
function scrollLink(id: PaneId): HTMLElement {
  const pane = tab()?.panes.find((p) => p.id === id);
  const others = tab()?.panes.filter((p) => p.id !== id) ?? [];
  const control = choice(say("scrollFollow"), "scroll-follow");
  control.title = say("scrollFollowWhy");
  control.classList.add("tool-wide", "tool-select");
  control.classList.toggle("is-on", pane?.follows !== undefined);
  control.disabled = others.length === 0;
  for (const option of followOptions(
    others.map((other) => ({ id: other.id, title: titleOf(other.slug) })),
  )) {
    const element = document.createElement("option");
    element.value = option.value;
    element.textContent = option.label;
    control.append(element);
  }
  control.value = followValue(pane?.follows);
  control.addEventListener("change", () => {
    const leader = control.value === "" ? null : Number(control.value);
    tap((async () => {
      try {
        await api.setFollows(id, leader);
        await reload();
      } catch (e) {
        announce(trouble(e, "follow").said, true);
      }
    })());
  });
  return control;
}

function addControls(view: PaneView, id: PaneId): void {
  const beside = button(say("beside"), doorTitle([]), () => {
    void openMefarshim(id);
  });
  // Named after what is behind it, once the shelf has said what that is.
  //
  // *"i have no clue how to even open mefarshim"* was this button — working,
  // opening a list that marks each declared commentary `פירוש`, and labelled
  // `לצד`: a preposition. Named after the round trip rather than before it,
  // because a header that waits on the shelf before drawing is worse than one
  // whose label sharpens a moment later.
  void nameTheDoor(beside, id);
  const links = button(say("links"), say("linksWhy"), () => {
    void showLinks();
  });
  // W28's walk, which had a library, a terminal tool and no door. A button
  // beside the links one because it asks the neighbouring question — the links
  // panel says what touches this line, this says where it went and where it
  // came from.
  const chain = button(say("chainTitle"), say("chainWhy"), () => {
    void showChain();
  });
  // The sefer's own contents (A3), beside the two panels that answer questions
  // *about* a line — this one answers where the lines are.
  const contents = button(say("tocTitle"), say("tocWhy"), () => {
    void showContents();
  });
  // The sefer's own page (A4–A5): identity, edition, credits and your note.
  const info = button(say("bookTitle"), say("bookWhy"), () => {
    showBook();
  });
  // C12: declare that this sefer always opens at the place the reader is on.
  let start!: HTMLButtonElement;
  start = button(say("bookStart"), say("bookStartWhy"), () => {
    void toggleStartPage(id, start);
  });
  start.classList.add("pane-start");
  start.classList.add("pane-start");
  // W22: base text + your patches → a file. On the pane, because what is
  // written out is the sefer this pane is reading, corrections and all — and it
  // asks **where**, which it did not.
  const save = button(say("exportSefer"), say("exportWhy"), () => {
    const pane = tab()?.panes.find((p) => p.id === id);
    if (pane) void exportSefer(pane.slug);
  });
  const close = button(say("closePane"), say("closePaneWhy"), async () => {
    try {
      await api.closePane(id);
      views.delete(id);
      scans.delete(id);
      await reload();
    } catch (e) {
      announce(trouble(e, "close_pane").said, true);
    }
  });
  view.addControl(beside);
  view.addControl(scrollLink(id));
  view.addControl(links);
  view.addControl(chain);
  view.addControl(contents);
  view.addControl(info);
  view.addControl(start);
  const move = moveToTab(id);
  if (move) view.addControl(move);
  view.addControl(save);
  view.addControl(close);
}

/**
 * The buttons a scan's header carries.
 *
 * Fewer than a reading pane's, and the missing ones are missing for a reason: a
 * scan has no lines to correct, no links on its words yet, and nothing to
 * export that is not the file the reader already has. A button that did
 * nothing would be a button that teaches the reader the buttons lie.
 */
function addScanControls(view: ScanView, id: PaneId): void {
  const beside = button(say("beside"), doorTitle([]), () => {
    void openMefarshim(id);
  });
  // A scan of a daf has mefarshim like any other copy of that daf, so it gets
  // the same name on the same button. Fixing one and not the other is how the
  // label drifts back apart.
  void nameTheDoor(beside, id);
  const info = button(say("bookTitle"), say("bookWhy"), () => {
    showBook();
  });
  // C12 applies to a scan's page as well as a text line: a scan page has a
  // permanent id, and its daf can be the place the sefer always opens at.
  let start!: HTMLButtonElement;
  start = button(say("bookStart"), say("bookStartWhy"), () => {
    void toggleStartPage(id, start);
  });
  const close = button(say("closePane"), say("closePaneWhy"), async () => {
    try {
      await api.closePane(id);
      views.delete(id);
      scans.delete(id);
      await reload();
    } catch (e) {
      announce(trouble(e, "close_pane").said, true);
    }
  });
  view.addControl(beside);
  view.addControl(scrollLink(id));
  view.addControl(info);
  view.addControl(start);
  view.addControl(close);
}

/** Set or clear the declared start page for the pane's sefer (C12). */
async function toggleStartPage(id: PaneId, btn?: HTMLButtonElement): Promise<void> {
  const pane = tab()?.panes.find((p) => p.id === id);
  if (!pane) return;
  const here = views.get(id)?.here() ?? scans.get(id)?.currentId() ?? null;
  if (here === null) {
    announce(say("bookStartNoPlace"), true);
    return;
  }
  try {
    const declared = await api.startPage(pane.slug);
    const on = declared !== here;
    if (on) await api.setStartPage(pane.slug, here);
    else await api.setStartPage(pane.slug, null);
    const target =
      btn ??
      document.querySelector<HTMLButtonElement>(
        `.pane[data-pane="${id}"] .pane-start`,
      ) ??
      undefined;
    target?.classList.toggle("is-on", on);
    if (target) target.title = on ? say("bookStartOn") : say("bookStartWhy");
    announce(say(on ? "bookStartSet" : "bookStartCleared"), false);
  } catch (e) {
    const t = trouble(e, "start_page");
    announce(t.said, true, t.detail);
  }
}

/** A pane reported a new position. Ask what has to move, and move it. */
async function whenMoved(pane: PaneId, at: string): Promise<void> {
  if (!at || reported.get(pane) === at) return;
  reported.set(pane, at);
  // …and the table of contents follows the reader down the sefer (A3). Only
  // the focused pane's: a window can hold four seforim and the contents are of
  // one, which `TocView.moved` checks by slug rather than trusting the caller.
  const here = tab();
  if (here?.focused === pane) {
    const slug = here.panes.find((p) => p.id === pane)?.slug ?? null;
    tocview.moved(slug, views.get(pane)?.lineIndex() ?? 0);
  }
  // …and the links panel follows too, unless the reader pinned it. Only from
  // the focused pane: a window holding four seforim would otherwise have the
  // links flicker between them as a follower pane is scrolled to keep up.
  if (here?.focused === pane) void linksview.follow(at);
  let latest = movers.get(pane);
  if (!latest) {
    latest = new Latest();
    movers.set(pane, latest);
  }
  await latest.run(() => api.moved(pane, at), (moves) => {
    // How far through the leader's sefer the reader is, for the followers
    // nothing joins to it. See `PaneView.goToFraction`: the window decides to
    // keep two unrelated columns in step, because that is a fact about two
    // columns and not about two seforim — which is exactly why Rust refuses to
    // answer it.
    const through = views.get(pane)?.fraction() ?? 0;
    for (const move of moves) {
      views.get(move.pane)?.goTo(move.place, move.relation);
      if (move.place.kind === "unrelated") views.get(move.pane)?.goToFraction(through);
      // A scan has no lines to scroll to: where it goes is a page, counted in
      // Rust. `undefined` is *the pane stays where it is*, which is what a daf
      // this scan does not carry has to do (W9's `NoPlace`, in a photograph).
      scans.get(move.pane)?.turnTo(move.page ?? null, move.place.kind);
    }
  });
}

/**
 * A click in a pane: move every other pane in this tab to its corresponding
 * place, without changing which panes follow it (#106).
 *
 * A click is a deliberate placement even when shared scrolling is off. The
 * focused pane's own panels follow the line it just placed; unrelated panes
 * use the same proportional fallback as linked scrolling, and scans turn to
 * the page Rust counted, exactly as in `whenMoved`.
 */
async function whenPicked(pane: PaneId, at: string): Promise<void> {
  if (!at) return;
  const here = tab();
  if (here?.focused === pane) {
    const slug = here.panes.find((p) => p.id === pane)?.slug ?? null;
    tocview.moved(slug, views.get(pane)?.lineIndex() ?? 0);
    void linksview.follow(at);
  }
  try {
    const moves = await api.pick(pane, at);
    const through = views.get(pane)?.fraction() ?? 0;
    for (const move of moves) {
      views.get(move.pane)?.goTo(move.place, move.relation);
      if (move.place.kind === "unrelated") views.get(move.pane)?.goToFraction(through);
      scans.get(move.pane)?.turnTo(move.page ?? null, move.place.kind);
    }
  } catch (e) {
    announce(trouble(e, "follow").said, true);
  }
}

async function whenFocused(pane: PaneId): Promise<void> {
  const open = tab();
  if (!open || open.focused === pane) return;
  open.focused = pane;
  for (const [id, view] of views) view.setFocused(id === pane);
  await api.focus(pane);
}

function redrawTabs(): void {
  document.querySelector(".tabs")?.replaceWith(tabBar());
}

/**
 * What a tab is called.
 *
 * **The focused pane's sefer**, not `panes[0]`'s.
 *
 * A tab is an *arrangement* — a pane tree with a sefer in each pane — which is
 * the model settled next door and written down in
 * `Ksav/decisions/2026-08-11-marking-up-the-ui-inventory.md`: *"a tab's label
 * defaults to the title of the document in its focused pane, so until a split is
 * deliberately built the strip reads and behaves exactly like ordinary tabs."*
 * Reading `panes[0]` made a tab holding a Gemara and its Rashi say `ברכות`
 * whichever of the two you were actually in, and a reader with three such tabs
 * had three labels that could not tell them apart.
 */
function tabLabel(open: Tab): string {
  // …and there is one arrangement where the focused pane is the wrong answer:
  // **the one this application is for.** A reader learning Berakhos with
  // Tosafos beside it, scroll linked, puts the cursor in the Tosafos to read it
  // — and the tab became `תוספות על ברכות +1`, with the masechta demoted to the
  // `+1`. The tab is the arrangement, and the arrangement is *Berakhos, with a
  // mefaresh*.
  //
  // The window already knows which is which without asking the shelf: a
  // commentary column **follows** its base, so the pane something else follows
  // is the one the arrangement is built around. Where nothing follows anything
  // — two unrelated seforim side by side — there is no such pane, and the
  // focused one is the right label again.
  const led = open.panes.find((p) => open.panes.some((other) => other.follows === p.id));
  const focused = open.panes.find((p) => p.id === open.focused) ?? open.panes[0];
  const named = titleOf((led ?? focused)?.slug ?? "—");
  // A split says so, because the label is now about one pane out of several.
  return open.panes.length > 1 ? `${named} +${open.panes.length - 1}` : named;
}

/**
 * Drag a tab along the strip.
 *
 * > *"Tabs should be splittable in any way and movable, like we want in ksav."*
 *
 * HTML's own drag and drop rather than pointer events, because a tab strip is
 * exactly the list this API was built for: the browser draws the ghost, tracks
 * which element is under the pointer and cancels on Escape, and none of that is
 * worth reimplementing over `pointermove`.
 *
 * `dataset.tab` is the index that was picked up. It is read off the **drop
 * target's** own dataset on arrival rather than kept in a module variable: a
 * variable would survive a redraw that happens mid-drag and name a tab that has
 * since moved.
 */
function dragTab(holder: HTMLElement, index: number): void {
  holder.draggable = true;
  holder.dataset.tab = String(index);
  holder.addEventListener("dragstart", (event) => {
    event.dataTransfer?.setData("text/plain", String(index));
    if (event.dataTransfer) event.dataTransfer.effectAllowed = "move";
    holder.classList.add("is-dragging");
  });
  holder.addEventListener("dragend", () => holder.classList.remove("is-dragging"));
  holder.addEventListener("dragover", (event) => {
    // Without this the drop never fires — the default is *refuse everything*.
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = "move";
    holder.classList.add("is-target");
  });
  holder.addEventListener("dragleave", () => holder.classList.remove("is-target"));
  holder.addEventListener("drop", (event) => {
    event.preventDefault();
    holder.classList.remove("is-target");
    const from = Number(event.dataTransfer?.getData("text/plain"));
    const to = Number(holder.dataset.tab);
    if (!Number.isInteger(from) || !Number.isInteger(to) || from === to) return;
    tap((async () => {
      await api.moveTab(from, to);
      backs.clear();
      await reload();
    })());
  });
}

function closeTabAt(open: Tab, index: number): void {
  tap((async () => {
    try {
      await api.closeTab(index);
      backs.clear();
      for (const pane of open.panes) {
        views.delete(pane.id);
        scans.delete(pane.id);
      }
      await reload();
    } catch (e) {
      announce(trouble(e, "close_tab").said, true);
    }
  })());
}

function closeOtherTabs(tabs: Tab[], active: number): void {
  tap((async () => {
    try {
      backs.clear();
      for (const at of closeOthersOrder(tabs.length, active)) {
        await api.closeTab(at);
        const closed = tabs[at];
        for (const pane of closed.panes) {
          views.delete(pane.id);
          scans.delete(pane.id);
        }
      }
      await reload();
    } catch (e) {
      announce(trouble(e, "close_tab").said, true);
      await reload().catch(() => {});
    }
  })());
}

function focusTab(tabs: Tab[], index: number): void {
  const target = tabs[index];
  if (!target) return;
  tap((async () => {
    if (state) state.workspace.active = index;
    await api.focus(target.focused);
    await reload();
  })());
}

function tabBar(): HTMLElement {
  const bar = document.createElement("nav");
  bar.className = "tabs";
  bar.setAttribute("aria-label", say("tabs"));
  const tabs = state?.workspace.tabs ?? [];
  // **One tab used to draw no strip**, on Ksav's decision: *"the tab strip must
  // therefore hide itself when only one document is open — a single tab is pure
  // noise."*
  //
  // That is a true statement about a *strip* and it took the `×` down with it,
  // because the only close affordance in this window lives inside the strip. So
  // at one tab there was no way to close the thing you were reading at all — the
  // reader found it immediately, which is the tell that it was never the strip
  // he was looking at. A tab you cannot shut is not less noise than a tab you
  // can; it is the same row of pixels with the exit removed.
  //
  // Ksav's argument still holds where Ksav made it, which was about a strip of
  // *documents in an editor*. Here the strip is the workspace, and the workspace
  // is the thing a reader rearranges all day.
  if (tabs.length > 0) {
    const strip = document.createElement("span");
    strip.className = "tab-strip";
    tabs.forEach((open, index) => {
      const named = tabLabel(open);
      const holder = document.createElement("span");
      holder.className = "tab-holder" + (index === state?.workspace.active ? " is-active" : "");
      const go = document.createElement("button");
      go.className = "tab";
      go.textContent = named;
      go.title = open.panes.map((p) => titleOf(p.slug)).join(" · ");
      go.addEventListener("click", () => {
        tap((async () => {
          if (state) state.workspace.active = index;
          // The pane that had the cursor in **this** tab, not its first pane: a
          // tab is an arrangement and returning to it means returning to where you
          // were in it.
          await api.focus(open.focused);
          await reload();
        })());
      });
      // W40: *"needs a way to close tab without going in."* Named after the
      // sefer it closes, because `×` is a glyph and a glyph is not a name — and
      // it says **close**, never delete: closing a tab closes the arrangement
      // and leaves every sefer exactly where it was.
      // Middle-click is the other universal way to close a tab; it goes to the
      // same place as `×`, names and all.
      go.addEventListener("auxclick", (event) => {
        if (event.button !== 1) return;
        event.preventDefault();
        closeTabAt(open, index);
      });
      const shut = glyph("×", `${say("closeTab")} — ${named}`, () => closeTabAt(open, index));
      shut.classList.add("tab-shut");
      holder.append(go, shut);
      dragTab(holder, index);
      strip.append(holder);
    });
    bar.append(strip);

    // C11: a strip that has grown past a quick scan also gets one menu naming
    // every open book, so a tab hidden off the end is still reachable.
    if (overflowing(tabs.length)) {
      const menu = choice(say("tabsMenu"), "tab-overflow");
      menu.title = say("tabsMenuWhy");
      const head = document.createElement("option");
      head.value = "";
      head.textContent = say("tabsMenu");
      head.selected = true;
      menu.append(head);
      tabs.forEach((open, index) => {
        const opt = document.createElement("option");
        opt.value = String(index);
        opt.textContent = tabLabel(open);
        opt.title = open.panes.map((p) => titleOf(p.slug)).join(" · ");
        menu.append(opt);
      });
      menu.addEventListener("change", () => {
        const index = Number(menu.value);
        if (!Number.isInteger(index) || menu.value === "") return;
        focusTab(tabs, index);
      });
      bar.append(menu);
    }

    // C11: close every other tab, keeping the arrangement you are reading.
    if (tabs.length > 1) {
      const active = state?.workspace.active ?? 0;
      const others = button(say("closeOthers"), say("closeOthersWhy"), () =>
        closeOtherTabs(tabs, active),
      );
      others.classList.add("tab-others");
      bar.append(others);
    }
  }
  // `＋` on the tab strip is the one control named after making a tab, so it
  // makes one — for a sefer already open too. *"There should be a way to open a
  // new window in a tab (and open whatever sefer you want)."* See
  // `Workspace::open_again`; the toolbar's *open a sefer* keeps the other
  // meaning, which is *go to it*.
  bar.append(button(say("newTab"), say("newTabWhy"), openAnother));
  bar.append(button(say("browseShelf"), say("browseShelfWhy"), browseShelf));
  bar.append(button(say("search"), say("searchWhy"), search));
  bar.append(button(say("timelineTitle"), say("timelineWhy"), () => void timeline.toggle()));
  bar.append(button(say("write"), say("writeWhy"), () => void writing.toggle()));
  // #107: clip what you highlighted into the notebook in one gesture.
  bar.append(button(say("clip"), say("clipWhy"), () => void clipHere()));
  // The semantic lane (spec.md §9.9, W30). Always here, whether or not it is
  // on: it is a setting rather than a queue, and a reader who has never met it
  // needs somewhere to meet it. Standing beside it is the sefer in the focused
  // pane, so *put this one in the lane* has something to name.
  bar.append(
    button(say("lane"), say("laneWhy"), openLane),
  );
  // The queue, where there is one. Not shown at all when the batch job has
  // never been run: a button that opens an empty list teaches the reader that
  // the feature does nothing.
  if ((state?.suspects ?? 0) > 0) {
    bar.append(
      button(
        `${say("queue")} ${state?.suspects ?? 0}`,
        say("queueWhy"),
        () => void suspects.toggle(),
      ),
    );
  }
  return bar;
}

function browseShelf(): void {
  void shelf.toggle(openSeferAt);
}

function search(): void {
  void find.toggle(openFound);
}

/** The place and panel state to restore when *back* is pressed (D6). */
function returnPoint(): ReturnPoint | null {
  const open = tab();
  if (!open || !state) return null;
  const pane = open.focused;
  const slug = open.panes.find((p) => p.id === pane)?.slug;
  if (!slug) return null;
  const at = views.get(pane)?.here() ?? scans.get(pane)?.currentId() ?? null;
  return {
    tab: state.workspace.active,
    pane,
    slug,
    at,
    linksOpen: linksview.isOpen,
    linksAt: linksview.openedAt,
  };
}

function rememberReturn(before: ReturnPoint | null): void {
  if (!before || !state) return;
  const now = returnPoint();
  if (now && sameReturn(before, now)) return;
  backs.push(state.workspace.active, before);
}

/** Return to the passage and panel the last navigation left (D6). */
async function goBack(): Promise<void> {
  const active = state?.workspace.active ?? 0;
  const point = backs.pop(active);
  if (!point) {
    announce(say("noBack"), true);
    return;
  }
  try {
    const paneExists =
      state?.workspace.tabs.some((t) => t.panes.some((p) => p.id === point.pane)) ?? false;
    if (paneExists) await api.focus(point.pane);
    else await api.openTab(point.slug, false);
    await reload();
    const open = tab();
    const pane =
      open?.panes.find((p) => p.id === point.pane) ??
      (paneExists ? undefined : open?.panes.find((p) => p.slug === point.slug));
    if (pane && point.at) views.get(pane.id)?.goTo({ kind: "at", ids: [point.at] }, "linked");
    if (point.linksOpen && point.linksAt) await linksview.show(point.linksAt);
    else if (!point.linksOpen && linksview.isOpen) linksview.close();
  } catch (e) {
    const t = trouble(e, "general");
    announce(t.said, true, t.detail);
  }
}

/// A result, opened: the sefer in a tab, at the segment that was found.
///
/// The scroll goes through the same `goTo` the commentary column uses, so a hit
/// lands on the line by its **permanent id** and not by counting lines — which
/// is the whole of W6 showing up in a place nobody would think to look.
async function openFound(
  slug: string,
  id: string | null,
  marked?: string[],
  where: "tab" | "here" | "fresh" = "tab",
): Promise<void> {
  const before = returnPoint();
  // Three landings, and the two that are not the default are the reader's:
  // *"ctrl-enter is supposed to open in the same tab"* and *"there is no way to
  // open one sefer in two tabs via search"*. See `search.ts:landingOf`.
  if (where === "here") {
    const open = tab();
    const beside = open?.panes.find((pane) => pane.id === open.focused)?.id ?? null;
    if (beside !== null) {
      await openBeside(beside, [slug]);
      if (id !== null) views.get(beside)?.goTo({ kind: "at", ids: [id] }, "linked");
      rememberReturn(before);
      return;
    }
    // Nothing open to open beside, so a tab — the same answer `shelf.ts`'s
    // `landing` gives, and for the reason it states.
  }
  await api.openTab(slug, where === "fresh");
  await reload();
  // No id is *open it where it was left*: a scan whose pages nobody has read
  // has no segment worth landing on, and the pane it opens is the one carrying
  // the control that reads it (W26).
  if (id === null) {
    rememberReturn(before);
    return;
  }
  const open = tab();
  const pane = open?.panes.find((p) => p.slug === slug);
  if (!pane) {
    rememberReturn(before);
    return;
  }
  views.get(pane.id)?.goTo({ kind: "at", ids: [id] }, "linked");
  // A hit on a page of a scan is highlighted with a rectangle on the
  // photograph rather than a span of text — spec.md §9.7's *only the highlight
  // differs*. The words come from the search that ran, not from what was typed.
  const scan = scans.get(pane.id);
  if (scan && marked?.length) scan.markWords(marked);
  rememberReturn(before);
}

function toolBar(): HTMLElement {
  // A landmark with a name, so a reader can reach the toolbar without walking the
  // tab strip first (B14).
  const bar = region("toolbar", say("tools"), "tools");

  // **What it will do, not what it is.**
  //
  // > *"im nikkud and bli nikkud are backwards."*
  //
  // They were: this printed `עם ניקוד` while the nikud was on — the state you
  // are already in — twenty lines from a language button whose own comment says
  // *"a button labelled with the state you are already in is a button nobody can
  // predict."* Two buttons, two conventions, one toolbar, and the reader read
  // the toolbar the way the toolbar's own comment says to.
  //
  // Three settings now rather than two, so it rounds: the label is the **next**
  // one, which is the one clicking gets you.
  const next = nextIn(POINTING_ROUND, state?.pointing ?? "full");
  const nikud = button(pointingSaid(next), say("pointingWhy"), async () => {
    try {
      await api.setPointing(next);
      // The words themselves change, so the panes are rebuilt.
      views.clear();
      await reload();
    } catch (e) {
      announce(trouble(e, "pointing").said, true);
    }
  });
  nikud.classList.add("tool-wide");

  // The same convention as the button beside it, which is the whole of finding
  // 12: **the label is the state clicking gets you.** This printed
  // `state.showing` — the state you were already in — twenty lines under a
  // comment explaining why its neighbour must not.
  const showingNext = nextIn(SHOWING_ROUND, state?.showing ?? "fixed");
  const showing = button(showingSaid(showingNext), say("showingWhy"), () => {
    void nextShowing();
  });
  showing.classList.add("tool-wide");
  if ((state?.fixes ?? 0) === 0) showing.classList.add("is-quiet");

  // The theme, one click from the daf (the reader: *"i dont want it stuck in
  // dark mode"*).
  //
  // There has always been a light one, it has always worked, and it was an
  // `<option>` in a `<select>` in a panel — with the default *follow the
  // system*, so a machine whose Windows is dark gives a dark daf and nothing on
  // the reading screen suggests otherwise. The settings row stays: that is where
  // you go to *set up* a window. This is where you go to change your mind about
  // the light in the room, which happens at dusk, not at setup.
  //
  // Same convention as its two neighbours — the label is the state clicking gets
  // you, which is finding 12 — and the same round the settings row now reads.
  const nextTheme = nextIn(THEME_ROUND, state?.look.theme ?? "system");
  const theme = button(themeSaid(nextTheme), say("themeWhy"), () => {
    tap((async () => {
      const look = state?.look;
      if (!look) return;
      try {
        // The whole record, because `set_look` takes the whole record — and
        // `Look::sane` clamps what it is given, so sending four fields as
        // defaults would quietly reset the reader's line height on a theme click.
        await api.setLook({ ...look, theme: nextTheme });
        await reload();
      } catch (e) {
        announce(trouble(e, "theme").said, true);
      }
    })());
  });
  theme.classList.add("tool-wide");

  // The reading ruler (C8), one click from the daf and one key away. The
  // label stays the thing it is; pressed state says whether it is drawn.
  const ruler = button(say("ruler"), say("rulerWhy"), () => void toggleRuler());
  ruler.classList.add("tool-wide", "ruler-tool");
  ruler.setAttribute("aria-pressed", String(state?.look.ruler ?? false));
  if (state?.look.ruler) ruler.classList.add("is-on");

  // **Today's daf, one click from wherever you are standing.**
  //
  // The commonest reason a person opens a Shas in the morning, and this
  // application had no concept of *today* at all — not the daf, not the Hebrew
  // date. Otzaria has had both since its first release.
  //
  // Drawn empty and filled in when the answer comes back, rather than held up
  // while the toolbar waits on a round trip: the luach is arithmetic and it is
  // fast, but a toolbar that draws late is a toolbar that flickers on every
  // reload. The button hides itself if there is no daf to name.
  const daf = button(say("dafYomi"), say("dafYomiWhy"), () => void openTodaysDaf());
  daf.classList.add("tool-wide", "is-quiet");
  daf.hidden = true;
  void sayTodaysDaf(daf);

  const smaller = button(say("smaller"), say("smallerWhy"), () => resize(-10));
  const bigger = button(say("bigger"), say("biggerWhy"), () => resize(10));

  const where = document.createElement("span");
  where.className = "tools-note";
  if (state?.trouble) {
    // Finding 19, at its narrowest: this was `textContent = state.trouble`, and
    // what landed at the top of a right-to-left Hebrew window was four lines of
    // Latin file paths with `../../corpus.` reversed into `.corpus./../..` by
    // the bidi algorithm. Every command in the shell wraps its refusals in a
    // code so that `trouble.ts` can say them in Hebrew; the one string the
    // window shows before a reader has done anything went round the outside.
    sayTrouble(where, state.trouble);
  } else {
    where.textContent = `${state?.works ?? 0} ${say("seforimCount")}`;
    if (!isShell()) where.textContent += ` · ${say("inBrowser")}`;
  }

  // B13. A panel, and a way to reach it — the reading settings that used to be
  // four buttons and nothing else. Both language settings live on it: they are
  // settings rather than gestures, and a toolbar that carried one of the two
  // taught a reader that the other did not exist.
  const setup = button(say("settings"), say("settingsWhy"), () => void settingsview.toggle());
  const dates = button(say("dateConvert"), say("dateConvertWhy"), () => openDatePanel());
  dates.classList.add("tools-advanced");
  daf.classList.add("tools-advanced");
  theme.classList.add("tools-advanced");
  ruler.classList.add("tools-advanced");
  nikud.classList.add("tools-advanced");
  showing.classList.add("tools-advanced");
  setup.classList.add("tools-advanced");
  const moreTools = button(say("moreTools"), say("moreToolsWhy"), () => {
    const open = bar.classList.toggle("is-more-open");
    moreTools.setAttribute("aria-expanded", String(open));
  });
  moreTools.classList.add("tools-more-toggle");
  moreTools.setAttribute("aria-expanded", "false");
  const activeTab = state?.workspace.active ?? 0;
  const returnTo = backs.peek(activeTab);
  if (returnTo) {
    const back = button(
      fill("backTo", { to: titleOf(returnTo.slug) }),
      say("backWhy"),
      () => void goBack(),
    );
    back.classList.add("tool-wide");
    back.dataset.back = returnTo.slug;
    bar.append(back);
  }
  bar.append(daf, theme, ruler, nikud, showing, smaller, bigger, setup, dates, moreTools, where);

  // Presence (spec.md §10.6): the affordance is never offered when it would
  // fail. Live, it is a button; not live, it is a word saying which of the two
  // reasons it is.
  if (isShell()) {
    const said = presenceSaid(ksav);
    if (said.canSend) {
      const send = button(
        fill("sendToKsavNamed", { ksav: ksavAs("ל") }),
        say("sendToKsavWhy"),
        () => void sendToKsav(),
      );
      send.classList.add("tool-wide", "tools-advanced");
      bar.append(send);
    } else {
      // Three states, three sentences, and the transport's own English behind the
      // hover rather than in the chip. `presenceSaid` decides all of it, so the
      // toolbar cannot invent a fourth wording.
      const off = document.createElement("span");
      off.className = "tools-note";
      off.textContent = said.said;
      if (said.detail) off.title = said.detail;
      if (said.trouble) off.classList.add("is-trouble");
      bar.append(off);
    }
  }
  return bar;
}

/** Round the three states (spec.md §7.1, §7.2). Everything open is redrawn,
 * because the words themselves changed.
 *
 * The toast says **what is showing now**, which is the opposite of what the
 * button says: the button is a promise about the next click, the toast is a
 * report of the last one. They used to be the same bare word — the button read
 * `מתוקן` and so did the toast, in the same second, eight pixels apart —
 * which is how one vocabulary came to mean two things. */
async function nextShowing(): Promise<void> {
  if (!state) return;
  const next = nextIn(SHOWING_ROUND, state.showing);
  await api.setShowing(next);
  views.clear();
  await reload();
  announce(fill("showingNow", { what: showingSaid(next) }), false);
}

/**
 * Correct a typo, from where you are reading (spec.md §7.5, W20).
 *
 * With something highlighted, that is what is corrected. With nothing
 * highlighted, the box opens on the line the reader is standing on, showing
 * what is already there — which is how a correction is taken back.
 */
function correct(): void {
  const open = tab();
  if (!open) return;
  const view = views.get(open.focused);
  if (!view) return;
  if (fixbox.isOpen) {
    fixbox.close();
    return;
  }

  const chosen = view.fixSelection();
  const where = window.getSelection();
  const near =
    where && where.rangeCount > 0 && !where.isCollapsed
      ? where.getRangeAt(0).getBoundingClientRect()
      : null;

  if (chosen) {
    fixbox.show(chosen, near, {
      save: (now, kind) => applyFix(view, chosen.at, chosen.fromChar, chosen.toChar, now, kind),
      revert: (patch) => revertFix(view, chosen.at, patch),
    });
    return;
  }

  // Nothing highlighted: the line the reader is on, and its corrections. There
  // is nothing to correct without a highlight, so this is the way back — and
  // it says so rather than opening an empty box.
  const here = view.fixesHere();
  if (!here || here.fixed.length === 0) {
    announce(say("highlightFirst"), false);
    return;
  }
  fixbox.show(
    { at: here.at, fromChar: 0, toChar: 0, words: "", fixed: here.fixed, printed: here.printed },
    null,
    {
      save: async () => announce(say("highlightFirst"), false),
      revert: (patch) => revertFix(view, here.at, patch),
    },
  );
}

/** The panes a word has been lit on, so closing the panel takes it off them. */
const lit = new Set<PaneView>();
/** One answer sequence per pane: a pane is lit when it is built and again when
 * a place is landed on, and only the newer of the two may paint. */
const lighting = new WeakMap<PaneView, Latest>();

/**
 * Light a word wherever it stands in one pane's sefer (#48).
 *
 * `at` is a place the reader has just been landed on: the pane goes to the
 * word there and it is drawn one shade stronger, which is the acceptance's
 * *a hit is never a bare jump to a line with no position*. Which characters
 * those are is Rust's answer (`girsa_app::inside::said`); a place the list was
 * cut before reaching is simply not standing anywhere.
 */
async function lightUp(view: PaneView, form: string, at?: string): Promise<void> {
  let draws = lighting.get(view);
  if (!draws) lighting.set(view, (draws = new Latest()));
  const ticket = draws.take();
  const said = await api.seferSaid(view.slug, form);
  if (!ticket.current()) return;
  const standing = at === undefined ? -1 : said.places.findIndex((place) => place.id === at);
  const place = said.places[standing];
  if (place) await view.goToWords(place.id, place.from, place.to);
  if (!ticket.current()) return;
  view.markHeld(said.places, place ? standing : null, "said");
  lit.add(view);
}

/** Take the word off every pane it was lit on — the panel has closed, and
 * marks that outlive the question read as *this sefer is marked here*. */
function unlight(): void {
  for (const view of lit) view.clearHeld("said");
  lit.clear();
}

/**
 * Every place the highlighted word is said (#48).
 *
 * Two things, and the page comes first: the word is lit in the sefer in front
 * of the reader, which needs no index and is the half that answers before
 * anything else can, and then the column opens beside it with the shelf.
 *
 * The word is read back **from the sefer** rather than off the page, because
 * the page is a drawing — the pointing the reader asked for, the shemos
 * rewritten — and the shelf holds neither.
 */
async function everyPlace(): Promise<void> {
  const open = tab();
  const view = open ? views.get(open.focused) : undefined;
  if (!view) {
    announce(say("findHereNothingOpen"), true);
    return;
  }
  const chosen = view.selection();
  if (chosen === "elsewhere") {
    announce(say("highlightElsewhere"), true);
    return;
  }
  // Nothing highlighted, or a highlight across lines. A word is inside one
  // line; said here because Rust would have to be asked about two segments to
  // say the same thing.
  if (chosen === "none" || chosen.from !== chosen.to) {
    announce(say("concordanceNoWord"), false);
    return;
  }
  try {
    const form = await api.seferWord(chosen.from, chosen.fromChar, chosen.toChar);
    // The word asked about before this one comes off every pane it was lit
    // on: the column is about to say something else, and a page still marked
    // for the last word would be answering a question nobody is asking.
    unlight();
    // A phrase is refused here, by name, before a column opens on it.
    await lightUp(view, form);
    // …and then every other sefer on screen. The Rashi beside the daf says
    // the word too, and a column that lists it while the pane next to it
    // stays blank is two answers to one question, side by side.
    for (const other of views.values()) {
      if (other !== view) tap(lightUp(other, form));
    }
    await concordance.show(form, view.slug);
  } catch (e) {
    const t = trouble(e, "general");
    announce(t.said, true, t.detail);
  }
}

/** A place in the list, opened — and the word lit on the page it lands on. */
async function openSaid(place: SaidPlace, where: "tab" | "here" | "fresh"): Promise<void> {
  const form = concordance.form;
  // The word goes with it for the one landing that is not a reading pane: a
  // page of a scan is marked with a rectangle on the photograph, by word.
  await openFound(place.work, place.id, form === null ? undefined : [form], where);
  if (form === null) return;
  const pane = tab()?.panes.find((p) => p.slug === place.work);
  const view = pane ? views.get(pane.id) : undefined;
  if (view) await lightUp(view, form, place.id);
}

/**
 * Open a candidate from the queue (W21).
 *
 * The place, the word marked, and the correction box on it with the common
 * spelling suggested — and **nothing applied**. The reader is looking at the
 * sefer while they decide, which is the whole reason the queue points at a
 * place rather than offering a button that says *fix*.
 */
async function openSuspect(row: SuspectRow): Promise<void> {
  if (!row.at || !row.work) return;
  await openFound(row.work, row.at);
  const open = tab();
  const view = open?.panes.find((p) => p.slug === row.work);
  if (!view) return;
  // A scan opens into a `ScanView` and never into a reading pane, so this used
  // to give up here without a word — every candidate the queue found on a
  // photograph was a row that did nothing when clicked. A photograph is
  // corrected by its ink, so it goes to the other view and the other command.
  const scan = scans.get(view.id);
  if (scan) {
    try {
      const standing = await api.suspectAt(row.id, row.at);
      if (standing.page === undefined || standing.word === undefined) return;
      await scan.correctWord(standing.page, standing.word, async () => {
        await api.suspectDecide(row.id, "fixed");
        suspects.taken(row.id);
      });
    } catch (e) {
      const t = trouble(e, "read_suspects");
      announce(t.said, true, t.detail);
    }
    return;
  }
  const pane = views.get(view.id);
  if (!pane) return;
  try {
    const standing = await api.suspectAt(row.id, row.at);
    const at = pane.markWord(standing.at, standing.from_char, standing.to_char);
    fixbox.show(
      {
        at: standing.at,
        fromChar: standing.from_char,
        toChar: standing.to_char,
        words: standing.suggestion ?? standing.printed,
        fixed: [],
        printed: standing.printed,
      },
      at,
      {
        save: async (now, kind) => {
          await applyFix(pane, standing.at, standing.from_char, standing.to_char, now, kind);
          await api.suspectDecide(row.id, "fixed");
          suspects.taken(row.id);
        },
        revert: async () => {},
      },
    );
  } catch (e) {
    const t = trouble(e, "read_suspects");
    announce(t.said, true, t.detail);
  }
}

async function applyFix(
  view: PaneView,
  at: string,
  fromChar: number,
  toChar: number,
  now: string,
  kind: "ocr" | "girsa",
): Promise<void> {
  try {
    const fixed = await api.fix(at, fromChar, toChar, now, kind);
    view.replaceLine(fixed.line);
    announce(`${kind === "ocr" ? say("fixed") : say("variantNoted")} — ${fixed.said}`, false);
    if (state) state.fixes += 1;
  } catch (e) {
    // "There is already a correction here" and "nothing is selected" are
    // different things to a reader, and that was the argument for showing
    // `String(e)` as it came. The distinction is real; the raw English was
    // never how to keep it. Both are `girsa_app::trouble::Code` refusals, so
    // `trouble()` reads them by *name* and keeps the distinction exactly —
    // `CODED` is where the two sentences live.
    const t = trouble(e, "fix");
    announce(t.said, true, t.detail);
  }
}

async function revertFix(view: PaneView, at: string, patch: string): Promise<void> {
  try {
    const fixed = await api.unfix(at, patch);
    view.replaceLine(fixed.line);
    // Said here and not in Rust. `unfix` used to return the Hebrew sentence
    // itself, which an English window would have shown in Hebrew.
    announce(say("unfixed"), false);
    if (state) state.fixes = Math.max(0, state.fixes - 1);
  } catch (e) {
    const t = trouble(e, "fix");
    announce(t.said, true, t.detail);
  }
}

/** The segment the focused pane is standing on. */
function whereIAm(): string | null {
  const open = tab();
  if (!open) return null;
  return views.get(open.focused)?.here() ?? null;
}

/**
 * What is linked to the line you are on (spec.md §8.3, W23).
 *
 * The line the reader is standing on, not a selection: a link is on a segment,
 * and asking about "the highlighted part" would be W24's question.
 */
async function showLinks(): Promise<void> {
  const open = tab();
  if (!open) return;
  const view = views.get(open.focused);
  // A highlight asks a narrower question: *which links are on these words*
  // (spec.md §8.4). With nothing highlighted it is the whole line.
  const chosen = view?.fixSelection();
  const at = chosen?.at ?? whereIAm();
  if (!at) return;
  await linksview.toggle(at, chosen ? [chosen.fromChar, chosen.toChar] : null);
}

/**
 * How the line you are standing on became halacha, and where it came from
 * (spec.md §8, W28).
 *
 * The line, not a selection — the same question `showLinks` asks, and for the
 * same reason: a chain is a walk out from a place, and *the highlighted part*
 * is W24's question about which links touch which words.
 */
async function showChain(): Promise<void> {
  const at = whereIAm();
  if (!at) return;
  await chainview.toggle(at);
}

/**
 * Go to the next place you marked in the sefer you are reading (A15).
 *
 * > *"the ability to leave a mark in a sefer — like here is my place, so it is
 * > visible and jumpable (many should be available)."*
 *
 * *Many* is why it is *next* and not *the* place: a reader with four marks in
 * Mishnah Berurah pressing the key four times walks them, and pressing it once
 * more comes back to the first. The drawer is still there for choosing one by
 * name; this is for the one thing a keyboard route is good at, which is going
 * somewhere without looking for it.
 *
 * Says so when there is nowhere to go, rather than doing nothing — a key that
 * silently does nothing is a key a reader concludes is not bound.
 */
async function goToMyPlace(): Promise<void> {
  const open = tab();
  const view = open ? views.get(open.focused) : undefined;
  if (!view) return;
  if (!(await view.goToNextPlace())) announce(say("noPlaceMarked"), false);
}

/**
 * Move this pane into another tab (A12).
 *
 * > *"make me be able to move from tab into another tab."*
 *
 * A `<select>` rather than a button, because *which tab* is a question with as
 * many answers as there are tabs, and a button that cycles through them is a
 * control a reader has to press four times while watching the window to find
 * out what it does. The tabs are named the way the strip names them, so the row
 * a reader picks is the tab they can see.
 *
 * **`null` when there is nowhere to go** — one tab holding one pane — and the
 * control is not drawn at all rather than drawn dead. A menu whose only entry
 * is *stay here* teaches a reader that the menus in this application do
 * nothing.
 */
function moveToTab(id: PaneId): HTMLElement | null {
  const tabs = state?.workspace.tabs ?? [];
  const here = tabs.findIndex((open) => open.panes.some((pane) => pane.id === id));
  if (here < 0) return null;
  const alone = tabs.length === 1 && (tabs[0]?.panes.length ?? 0) === 1;
  if (alone) return null;

  const box = choice(say("moveToTab"), "pane-move");
  // The first option is where it already is, so the control opens saying the
  // truth and a reader who opens it and changes their mind can put it back.
  const stay = document.createElement("option");
  stay.value = "";
  stay.textContent = say("moveToTab");
  box.append(stay);
  tabs.forEach((open, at) => {
    if (at === here) return;
    const row = document.createElement("option");
    row.value = String(at);
    row.textContent = tabLabel(open);
    box.append(row);
  });
  // A tab of its own — offered only when the pane is not already the whole of
  // its tab, which `Workspace::move_pane` refuses for the same reason: it would
  // close one tab and open an identical one.
  if ((tabs[here]?.panes.length ?? 0) > 1) {
    const fresh = document.createElement("option");
    fresh.value = "new";
    fresh.textContent = say("moveToNewTab");
    box.append(fresh);
  }
  box.title = say("moveToTabWhy");
  box.addEventListener("change", () => {
    const picked = box.value;
    if (picked === "") return;
    tap((async () => {
      await api.movePane(id, picked === "new" ? null : Number(picked));
      // The pane is a different pane in its new tab — `split` mints an id — so
      // the view keyed by the old one is stale. Dropped rather than moved: the
      // sefer is redrawn from Rust, which is where the arrangement now lives.
      views.delete(id);
      scans.delete(id);
      await reload();
    })());
  });
  return box;
}

/**
 * The table of contents of the sefer in front of you (A3).
 *
 * The **focused pane's** sefer and the line it is on, because a table of
 * contents is about one sefer and a window can hold four. Which is also why it
 * is handed the line index rather than working it out: `PaneView` knows where
 * it is scrolled to, and a second answer to that question in the panel would
 * drift from the first.
 */
async function showContents(): Promise<void> {
  const open = tab();
  if (!open) return;
  const pane = open.panes.find((p) => p.id === open.focused);
  const view = views.get(open.focused);
  if (!pane || !view) return;
  await tocview.toggle(pane.slug, view.lineIndex());
}

/** The sefer in the focused pane, on its own page. */
function showBook(): void {
  const open = tab();
  const pane = open?.panes.find((p) => p.id === open.focused);
  if (pane) void bookview.toggle(pane.slug);
}

/** The highlight in the focused pane, as offsets in its line. */
function whatIsHighlighted(): [number, number] | null {
  const open = tab();
  if (!open) return null;
  const chosen = views.get(open.focused)?.fixSelection();
  return chosen ? [chosen.fromChar, chosen.toChar] : null;
}

/**
 * Write the sefer out with your corrections in it (spec.md §7.4) — **into a
 * folder the reader chose**.
 *
 * > *"send to ksav and export dont let you pick a folder."*
 *
 * It did not ask: it wrote into `personal/exports/` and then said the path,
 * which is a fine way to produce a file and a poor way to hand somebody a sefer.
 * The dialog is the shell's own, and a reader who cancels it gets nothing
 * written rather than a file somewhere they did not choose.
 *
 * Outside the shell there is no dialog, so `null` comes straight back and Rust
 * falls through to where the last one went — which is also what happens on the
 * second export, so the question is asked once.
 */
async function exportSefer(slug: string): Promise<void> {
  try {
    const into = await pickFolder(say("chooseFolder"));
    if (isShell() && into === null) return;
    const written = await api.exportSefer(slug, "docx", into ?? undefined);
    // The path, because the file is the point and a reader has to be able to
    // find it — and what did *not* land, because exporting is the moment
    // somebody would otherwise never hear about a stale correction.
    const trouble = written.stale > 0 ? ` · ${written.stale} ${say("staleFixes")}` : "";
    // Composed here, from a file name, a name for which text went out, and a
    // number. The shell used to hand over the whole line — including a
    // hand-rolled Hebrew agreement for the count, three weeks after `93f4979`
    // settled that a count is said as *label: number* because agreement belongs
    // to `girsa_plain::said` and to nothing else.
    const showing = say(
      written.showing === "as-printed"
        ? "showingAsPrinted"
        : written.showing === "fixed"
          ? "showingFixed"
          : "showingVariants",
    );
    const said = `${written.file} · ${showing} · ${say("wroteFixes")}: ${written.corrections}`;
    announce(`${say("wrote")} — ${said}${trouble} · ${written.path}`, written.stale > 0);
  } catch (e) {
    const t = trouble(e, "export");
    announce(t.said, true, t.detail);
  }
}

async function resize(by: number): Promise<void> {
  if (!state) return;
  const next = Math.min(250, Math.max(60, state.text_size + by));
  await api.setTextSize(next);
  await reload();
}

function nothingOpen(): HTMLElement {
  const empty = document.createElement("div");
  empty.className = "empty";
  const title = document.createElement("p");
  title.className = "empty-title";
  // The application, as it spells its own name — `names.ts`, which is where
  // both applications' names live so a seventh site cannot spell one a third
  // way. A name is not translated.
  title.textContent = GIRSA;
  empty.append(title);

  // Two different screens, because they are two different situations and the
  // audit found only one of them handled: *nothing is open* offers the four
  // things a reader can open, and **there is nothing to open** must not, since
  // every one of those buttons leads to an empty list.
  if (codeOf(state?.trouble ?? "") === "no-shelf") {
    empty.append(...noCorpus());
    return empty;
  }

  // B1: the home surface is a door with the five-minute loop in it — search
  // first, then the recents, today's luach, and the three small steps.
  const home = document.createElement("div");
  home.className = "home";
  const lead = document.createElement("p");
  lead.className = "home-lead";
  lead.textContent = say("homeLead");

  const form = document.createElement("form");
  form.className = "home-search";
  const box = field(say("homeSearch"), {
    className: "home-search-box",
    type: "search",
    dir: "auto",
  });
  box.placeholder = say("homeSearchHint");
  const go = document.createElement("button");
  go.type = "submit";
  go.className = "tool";
  go.textContent = say("search");
  go.title = say("searchWhy");
  form.append(box, go);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const typed = box.value.trim();
    if (typed) void find.showPhrase(openFound, typed);
    else search();
  });

  const actions = document.createElement("div");
  actions.className = "home-actions";
  const open = button(say("openSefer"), say("openSeferKey"), openSomething);
  open.classList.add("empty-button");
  const browse = button(say("browseShelf"), say("browseShelfWhy"), browseShelf);
  browse.classList.add("empty-button");
  actions.append(open, browse);

  const section = (title: string): [HTMLElement, HTMLElement] => {
    const part = document.createElement("section");
    part.className = "home-part";
    const head = document.createElement("h2");
    head.className = "home-part-title";
    head.textContent = title;
    const body = document.createElement("div");
    body.className = "home-part-body";
    part.append(head, body);
    return [part, body];
  };

  const [recentPart, recentBody] = section(say("homeRecent"));
  recentPart.classList.add("home-recent");
  tap(
    api
      .recent()
      .then((cards) => {
        const shown = homeRecent(cards);
        if (shown.length === 0) {
          const none = document.createElement("p");
          none.className = "home-none";
          none.textContent = say("homeRecentNone");
          recentBody.append(none);
          return;
        }
        for (const card of shown) {
          const row = button(sefer(card), say("openSefer"), () => openFound(card.slug, null));
          row.classList.add("home-card");
          recentBody.append(row);
        }
      })
      .catch(() => {
        const none = document.createElement("p");
        none.className = "home-none";
        none.textContent = say("homeRecentNone");
        recentBody.append(none);
      }),
  );

  const [todayPart, todayBody] = section(say("homeToday"));
  todayPart.classList.add("home-today");
  tap(
    todaysLuach().then((luach) => {
      const tracks = homeLearning(luach);
      if (tracks.length === 0) {
        const none = document.createElement("p");
        none.className = "home-none";
        none.textContent = say("homeTodayNone");
        todayBody.append(none);
        return;
      }
      for (const track of tracks) {
        const row = button(`${track.said} · ${track.place}`, track.reference, () => {
          if (!track.here) {
            announce(`${track.place} — ${say("homeNotHere")}`, true);
            return;
          }
          void goToCitation(track.reference);
        });
        row.classList.add("home-card");
        if (!track.here) row.classList.add("is-quiet");
        todayBody.append(row);
      }
    }),
  );

  const [loopPart, loopBody] = section(say("homeLoop"));
  loopPart.classList.add("home-loop");
  const steps = document.createElement("ol");
  steps.className = "home-steps";
  for (const key of ["homeStepSearch", "homeStepRashi", "homeStepKsav"] as const) {
    const step = document.createElement("li");
    step.textContent = say(key);
    steps.append(step);
  }
  loopBody.append(steps);

  home.append(lead, form, actions, recentPart, todayPart, loopPart);
  empty.append(home);
  return empty;
}

/**
 * The first screen when there is no corpus at all (finding 19).
 *
 * > *"Four lines of Latin paths across the top of a right-to-left window … No
 * > Hebrew. No *there are no seforim here yet*. No button — although
 * > `tauri-plugin-dialog` is already in the build."*
 *
 * The list of directories is not deleted, and deleting it would be the wrong
 * lesson: it is the one thing that tells whoever is debugging an installation
 * that the corpus is one directory away from where they are standing. It moves
 * to a hover, behind a sentence, beside the thing a reader can actually do.
 *
 * The button is offered **only in the shell**, for the reason the presence chip
 * is: outside it there is no folder dialog, so the button would open nothing.
 * An affordance is never offered where it would fail.
 */
function noCorpus(): HTMLElement[] {
  const out: HTMLElement[] = [];
  const hint = document.createElement("p");
  hint.className = "empty-hint";
  hint.textContent = say("noCorpusHint");
  out.push(hint);

  if (isShell()) {
    const choose = button(say("chooseCorpus"), say("chooseCorpusWhy"), () => void chooseCorpus());
    choose.classList.add("empty-button");
    out.push(choose);
  }

  // And what to do when there is nothing to choose, which is the case this
  // screen is actually for.
  //
  // The picker alone was a question with no answer available: the installer
  // carries the window and the three tools, and it does not carry 11 GB of
  // Torah. Worse, one leg of the road is a download this project does not
  // automate at all — `girsa-import` refuses without an `אוצריא/` directory and
  // nothing here fetches one. A first screen that offered only a folder picker
  // left a reader hunting for a folder that does not exist on their machine and
  // never said so.
  const steps = document.createElement("ol");
  steps.className = "empty-steps";
  const title = document.createElement("p");
  title.className = "empty-hint";
  title.textContent = say("corpusStepsTitle");
  // Seven, not four. The four that were here left a reader with a shelf and no
  // link graph — see `corpusStepLinks` in say.ts — and the sixth was added when
  // a `.txt` library turned up whose commentaries nothing declares.
  for (const word of [
    "corpusStepFetch",
    "corpusStepOtzaria",
    "corpusStepImport",
    "corpusStepLinks",
    "corpusStepLinkTypes",
    "corpusStepCompanions",
    "corpusStepIndex",
  ] as const) {
    const step = document.createElement("li");
    step.textContent = say(word);
    steps.append(step);
  }
  const beside = document.createElement("p");
  beside.className = "empty-detail";
  beside.textContent = say("corpusStepsWhere");
  out.push(title, steps, beside);

  // Where it looked, for whoever is debugging an installation — as a hover on a
  // quiet line rather than as the screen.
  const where = document.createElement("p");
  where.className = "empty-detail";
  where.textContent = say("whereItLooked");
  where.title = trouble(state?.trouble ?? "").detail;
  out.push(where);
  return out;
}

/** Ask for a folder of seforim, and open it. */
async function chooseCorpus(): Promise<void> {
  const at = await pickFolder(say("chooseCorpus"));
  if (at === null) return;
  try {
    await api.chooseCorpus(at);
  } catch (e) {
    // The refusal that matters most in this whole flow — a folder with no
    // catalogue in it — and it is the only way the reader learns they picked
    // the wrong one. `not-a-corpus` says which folder to pick instead.
    const t = trouble(e);
    announce(t.said, true, t.detail);
    return;
  }
  await reload();
}

function openSomething(): void {
  picker.openTab(openTab);
}

/**
 * A **new tab**, and whatever sefer the reader wants in it.
 *
 * > *"There should bw a way to open a new window in a tab (and open whatever
 * > sefer you want)."*
 *
 * The `＋` did open the door — and the door then went to whichever tab already
 * held the sefer that was picked, which is `Workspace::open`'s ruling and is
 * right everywhere except under a control whose whole name is *new tab*. Same
 * door, different landing, which is the shape `Picker.openTab` already had for
 * `here`.
 */
function openAnother(): void {
  picker.openTab((slug, where) => void openSeferAt(slug, where), "newTab");
}

/**
 * The semantic lane, from the button or from the key (B13).
 *
 * One function, because the tooltip used to say `Ctrl+L` and nothing was wired to
 * it — the links panel had that key. A button and a shortcut that are two copies of
 * one action is how one of them stops matching the label.
 */
function openLane(): void {
  const open = tab();
  const here = open?.panes.find((pane) => pane.id === open.focused)?.slug ?? null;
  lanepanel.standing(here ? { slug: here, title: titleOf(here) } : null);
  void lanepanel.toggle();
}

/**
 * Where the caret is, relative to one panel — the DOM half of `panel.ts`.
 *
 * `on` and `typing` are different questions and the difference is finding 3: a
 * docked panel is full of buttons, one per result, and clicking a result leaves
 * the focus on it. A panel that holds the keyboard whenever focus is anywhere
 * inside it therefore holds the keyboard for the whole time the reader spends
 * reading what they clicked.
 *
 * *Typing* is the `contentEditable` question rather than the tag question: a
 * `<textarea>`, an `<input>` that takes text (not a checkbox or a button), or
 * anything the reader can put a caret into. `readOnly` is excluded — a box you
 * cannot type into does not own what is typed.
 */
function caretIn(panel: Panel, target: EventTarget | null): Caret {
  if (!(target instanceof Node) || !panel.element.contains(target)) return "away";
  const node = target instanceof HTMLElement ? target : target.parentElement;
  if (!node) return "on";
  if (node.isContentEditable) return "typing";
  if (node instanceof HTMLTextAreaElement) return node.readOnly ? "on" : "typing";
  if (node instanceof HTMLInputElement) {
    // The input types a reader types into. A checkbox is an input and a typed
    // letter in one is not text.
    const typed = new Set(["text", "search", "email", "url", "tel", "password", "number", "date"]);
    return typed.has(node.type) && !node.readOnly && !node.disabled ? "typing" : "on";
  }
  return "on";
}

/** Only the parts of a keyboard event a binding is made of. */
function asPressed(event: KeyboardEvent): Pressed {
  return {
    key: event.key,
    ctrlKey: event.ctrlKey,
    metaKey: event.metaKey,
    shiftKey: event.shiftKey,
    altKey: event.altKey,
  };
}

/**
 * Every panel, and what each does with a keypress (B13).
 *
 * In order: the first open one that wants a key gets it. This was
 * **forty-eight hand-written lines** of `if (x.isOpen && …)` — nine panels,
 * ten branches because `yoursview` needed two, and three different ways of
 * asking whether a panel was open. Add a panel and the way you found out you
 * had forgotten a line was that Escape did nothing.
 *
 * `Ctrl+F` used to be written out here, in place, above the second `find`
 * branch — so the one shortcut B13 exists to make rebindable was the one that
 * was not. It is `toggle: "search"` now and goes through the same table as
 * everything else.
 *
 * # A frozen array, not a function, and two panels that were missing from it
 *
 * The 9 August report, comparing the two applications' shells:
 *
 * > Panel registry — Girsa: a **function** in `main.ts:987` — silently omits
 * > `lanepanel` and `settingsview`, so Escape closes neither. Ksav:
 * > module-level frozen array that **throws** on an undeclared ×.
 *
 * Both halves were true. The table fixed *"add a panel and Escape does
 * nothing"* for the nine panels that were in it, and then two panels were added
 * and Escape did nothing — which is the failure the table exists to prevent,
 * arriving through the table.
 *
 * A function reads as *the panels, computed* and invites a condition; the
 * frozen array reads as *the panels*, and `panel.test.mjs` sweeps `main.ts` for
 * anything constructed here that satisfies `Panel` and is not in it. The
 * omission is now a red test rather than a key that does nothing.
 */
const PANELS: readonly Held[] = Object.freeze([
    // Its own Escape, and it must not be raced.
    { panel: picker, keyboard: "all", escape: false },
    // A text box. `Ctrl+C` in one is copy, and it closes itself.
    { panel: fixbox, keyboard: "inside", escape: false },
    // The buffer. Escape and Ctrl+E close it, and only from inside — a reader
    // pressing Escape over the daf is not closing what they are writing.
    {
      panel: writing,
      keyboard: "inside",
      escape: "inside",
      answers: (event) =>
        (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "e"
          ? (writing.close(), true)
          : false,
    },
    // Drawers over the reading: Escape closes them from anywhere, and the
    // reading shortcuts stay live behind them.
    { panel: linksview, keyboard: "reading", escape: "anywhere" },
    { panel: chainview, keyboard: "reading", escape: "anywhere" },
    // The contents of the sefer (A3). A drawer like its neighbours — but its
    // filter box owns what is typed into it, which is why it is `typing` and
    // not `reading`: a reader looking for סימן פ"ט types `פ` and would
    // otherwise turn the page under the panel.
    { panel: tocview, keyboard: "typing", escape: "anywhere" },
    // A sefer's own page (A4–A5). A drawer with a note box: like the contents
    // panel, `typing` so the note's own letters do not turn the page behind it.
    { panel: bookview, keyboard: "typing", escape: "anywhere" },
    // The find bar sits **over the pane**, so a typed letter is its and
    // Escape closes it wherever the caret is. `toggle` so a second Ctrl+F
    // reaches it while it is open, which is how a reader re-opens the box on
    // the phrase they already typed.
    {
      panel: findhere,
      keyboard: "all",
      escape: "anywhere",
      toggle: "find-here",
    },
    // The one box (#63). Over the pane like the find bar, and with all of the
    // keyboard: a reader typing `berachos 2a` is typing, not turning pages.
    { panel: navbox, keyboard: "all", escape: "anywhere" },
    // A parenthesised list assembled into a column beside the reading (#63). A
    // column and not an overlay: a sheet is read **while writing**, which means
    // the daf has to stay visible next to it.
    { panel: sheetview, keyboard: "typing", escape: "anywhere" },
    // Your own layer docks the moment it opens, so it is never over the
    // reading — the sibling of finding 3, cleared by moving it off `inside`.
    // Its boxes still own what is typed into them; its buttons do not own the
    // daf.
    { panel: yoursview, keyboard: "typing", escape: "anywhere" },
    { panel: suspects, keyboard: "reading", escape: "anywhere" },
    // A column beside the reading, and the reading is half of its answer: the
    // word is lit on the page while the list stands next to it, so the
    // shortcuts that turn the page stay the reader's.
    { panel: concordance, keyboard: "reading", escape: "anywhere" },
    // The authors are a column beside the reading too — its names open a
    // sefer, so the daf stays where it was while the list is browsed.
    { panel: timeline, keyboard: "typing", escape: "anywhere", toggle: "timeline" },
    // Places while they are over the reading — a typed letter goes into them —
    // and columns beside it once the reader has gone through them (W47, W48).
    // Docked, they own only what is typed into their own boxes: the reader is
    // reading, and `all` there is finding 3, which silently killed every
    // shortcut in the application including the send to Ksav.
    {
      panel: find,
      keyboard: () => (find.isDocked ? "typing" : "all"),
      escape: "anywhere",
      toggle: "search",
    },
    {
      panel: shelf,
      keyboard: () => (shelf.isDocked ? "typing" : "all"),
      escape: "anywhere",
      toggle: "shelf",
    },
    // The two the report found missing. Both are drawers over the reading with
    // their own × already, so `anywhere` is what their close buttons already
    // promise — Escape was the only way to close them that did not work.
    { panel: lanepanel, keyboard: "reading", escape: "anywhere" },
    { panel: settingsview, keyboard: "inside", escape: "anywhere" },
    // Its box owns what is typed into it — a desk called `סוגיית הכל שוחטין`
    // is typed, and a reader naming one would otherwise turn the page under
    // the panel with every letter.
    {
      panel: desksview,
      keyboard: "typing",
      escape: "anywhere",
      toggle: "desks",
    },
  ]);

/**
 * Turn the reading ruler on or off (C8), remembering it with the look.
 *
 * Unlike the theme it does not redraw the panes: the ruler is an overlay and
 * the text underneath it is exactly where the reader left it.
 */
async function toggleRuler(): Promise<void> {
  if (!state) return;
  const next = !state.look.ruler;
  try {
    await api.setLook({ ...state.look, ruler: next });
    state.look.ruler = next;
    applyRuler(next);
    const control = document.querySelector<HTMLButtonElement>(".ruler-tool");
    if (control) {
      control.classList.toggle("is-on", next);
      control.setAttribute("aria-pressed", String(next));
    }
    announce(`${say("ruler")} — ${say(next ? "rulerOn" : "rulerOff")}`, false);
  } catch (e) {
    announce(trouble(e, "ruler").said, true);
  }
}

function shortcut(event: KeyboardEvent): void {
  // B13. What the reader asked for, from the table in `girsa_app::keys` with
  // their own rebindings over it. It used to be eighteen comparisons against
  // letters written in place, which is why there was nothing to rebind and why
  // two tooltips could both claim Ctrl+L with only one of them wired.
  // `Ctrl++` and `Ctrl+=` are the same key to a reader and different keys to a
  // keyboard, so one is spelled as the other before the table is asked.
  const pressed = event.key === "+" ? { ...asPressed(event), key: "=" } : asPressed(event);
  const did = whatKey(state?.keys ?? {}, pressed);

  // Whoever has the keyboard gets it first. One table, in `panel.ts`, rather
  // than forty-eight lines of `if (x.isOpen && …)` here.
  const routed = route(PANELS, event, (p) => caretIn(p, event.target), did);
  if (routed === "closed" || routed === "answered") {
    event.preventDefault();
    return;
  }
  if (routed === "swallowed") return;

  switch (did) {
    case "search":
      event.preventDefault();
      search();
      return;
    case "desks":
      event.preventDefault();
      void desksview.toggle();
      return;
    case "timeline":
      event.preventDefault();
      void timeline.toggle();
      return;
    case "print": {
      event.preventDefault();
      void printHere();
      return;
    }
    case "find-here": {
      event.preventDefault();
      const open = tab();
      const pane = open ? views.get(open.focused) : undefined;
      // Nothing to find in: no pane, or a pane holding a scan, which has no
      // text to fold. Said rather than swallowed — a key that silently does
      // nothing reads as a broken window.
      if (!pane) {
        announce(say("findHereNothingOpen"), true);
        return;
      }
      findhere.openOn(pane);
      return;
    }
    case "every-place":
      event.preventDefault();
      tap(everyPlace());
      return;
    case "go-to-place": {
      event.preventDefault();
      const open = tab();
      const pane = open ? views.get(open.focused) : undefined;
      // Nothing to put it over: the reading fills the window or there is no tab.
      // Said rather than swallowed, for the same reason the find bar says it — a
      // key that silently does nothing reads as a broken window.
      if (!pane) {
        announce(say("findHereNothingOpen"), true);
        return;
      }
      navbox.show(pane.element);
      return;
    }
    case "shelf":
      event.preventDefault();
      browseShelf();
      return;
    case "open":
      event.preventDefault();
      openSomething();
      return;
    case "beside": {
      event.preventDefault();
      const open = tab();
      if (open) void openMefarshim(open.focused);
      return;
    }
    case "close-pane": {
      event.preventDefault();
      const open = tab();
      if (!open) return;
      tap((async () => {
        try {
          await api.closePane(open.focused);
          views.delete(open.focused);
          await reload();
        } catch (e) {
          announce(trouble(e, "close_pane").said, true);
        }
      })());
      return;
    }
    case "ruler":
      event.preventDefault();
      void toggleRuler();
      return;
    case "nikud":
      event.preventDefault();
      tap((async () => {
        if (!state) return;
        try {
          // The same round the toolbar button walks, and the same function that
          // labels it — one rule, so the key and the button cannot get out of
          // step about what *next* means.
          await api.setPointing(nextIn(POINTING_ROUND, state.pointing));
          views.clear();
          await reload();
        } catch (e) {
          announce(trouble(e, "pointing").said, true);
        }
      })());
      return;
    case "write":
      event.preventDefault();
      void writing.toggle();
      return;
    case "links":
      event.preventDefault();
      void showLinks();
      return;
    case "chain":
      event.preventDefault();
      void showChain();
      return;
    case "contents":
      event.preventDefault();
      void showContents();
      return;
    case "my-place":
      event.preventDefault();
      void goToMyPlace();
      return;
    case "lane":
      event.preventDefault();
      openLane();
      return;
    case "queue":
      event.preventDefault();
      void suspects.toggle();
      return;
    case "mine":
      event.preventDefault();
      void yoursview.toggle();
      return;
    case "note":
      event.preventDefault();
      void noteHere();
      return;
    case "clip":
      event.preventDefault();
      void clipHere();
      return;
    case "mark":
      event.preventDefault();
      void markHere(false);
      return;
    case "highlight":
      event.preventDefault();
      void markHere(true);
      return;
    case "showing":
      event.preventDefault();
      void nextShowing();
      return;
    case "fix":
      event.preventDefault();
      correct();
      return;
    case "send":
      event.preventDefault();
      void sendToKsav();
      return;
    case "copy":
      // **The user does nothing different** (spec.md §10.2). Ctrl+C is Ctrl+C;
      // what changes is what lands on the clipboard beside the text. The default
      // is not prevented — if this fails, the webview's own copy still happens.
      void copySource();
      return;
    case "bigger":
      event.preventDefault();
      void resize(10);
      return;
    case "smaller":
      event.preventDefault();
      void resize(-10);
      return;
    case "settings":
      event.preventDefault();
      void settingsview.toggle();
      return;
    default:
      // A press nobody bound. Left alone, because a reader typing is not asking
      // for anything.
      return;
  }
}

/**
 * Ctrl+C: the quote, the citation, and the source packet (BUILDER.md W15).
 *
 * With something highlighted, only that goes. With nothing highlighted, the
 * line the reader is standing on goes — which is what Ctrl+C does in every
 * list of things ever written, and is the same call with the offsets left off.
 */
async function copySource(): Promise<void> {
  const open = tab();
  if (!open) return;

  // A page of a scan is a **mareh makom** and not a quote: there is nothing to
  // quote off a photograph nobody has OCR'd, and the importer will not invent
  // Hebrew it cannot read. What goes down is the citation and the ref.
  const scan = scans.get(open.focused);
  if (scan) {
    try {
      const cited = await api.scanCopy(scan.slug, scan.here());
      // Read, not announced. `clipboard::put` codes all three of its failures
      // — `will-not-serialize`, `no-clipboard`, `clipboard-refused` — and this
      // was handing the coded string to a toast, so what a reader got was
      // `no-clipboard: Empty clipboard error, code = OSError(1418): Thread does
      // not have a clipboard open.` in a right-to-left window. That exact
      // sentence is quoted at the top of `trouble.ts` as the reason it exists.
      if (cited.put.trouble) {
        const t = trouble(cited.put.trouble, "copy_scan");
        announce(t.said, true, t.detail);
      } else announce(`${say("copied")} — ${cited.display}`, false);
    } catch (e) {
      const t = trouble(e, "copy_scan");
      announce(t.said, true, t.detail);
    }
    return;
  }

  const view = views.get(open.focused);
  if (!view) return;

  const chosen = view.selection();
  // Highlighted somewhere else. Said, rather than quietly copying the line the
  // reader happens to be standing on in *this* pane — a different passage, with
  // a correct-looking citation on it. See `PaneView.selection`.
  if (chosen === "elsewhere") {
    announce(say("highlightElsewhere"), true);
    return;
  }
  // **A `catch`.** This branch had none, and the caller is `void copySource()`,
  // so every refusal `girsa_app::send` can make died as an unhandled promise
  // rejection and nothing at all appeared — including `SendError::Empty`, whose
  // own doc explains that a quote is refused rather than sent empty because *"a
  // quote block with no words in it arrives in the document looking like a
  // failure of the paste"*. The refusal was made, correctly, and thrown away.
  // Highlighting punctuation and pressing Ctrl+C did nothing and said nothing.
  //
  // The default is still not prevented, so the webview's own plain-text copy
  // happens either way — which is exactly why the silence was so bad: the
  // reader got *some* clipboard content and no sign the source packet never
  // went.
  let copied;
  try {
    if (chosen === "none") {
      const here = view.here();
      if (!here) return;
      copied = await api.copy(here, here, 0, null);
    } else {
      copied = await api.copy(chosen.from, chosen.to, chosen.fromChar, chosen.toChar);
    }
  } catch (e) {
    const t = trouble(e, "copy_scan");
    announce(t.said, true, t.detail);
    return;
  }

  if (copied.put.trouble) {
    const t = trouble(copied.put.trouble, "copy_scan");
    announce(t.said, true, t.detail);
    return;
  }
  // Named, not "copied": a reader should be able to see from the confirmation
  // that they took the place they meant, without pasting it somewhere to look.
  const lines = copied.lines > 1 ? ` · ${copied.lines} ${say("copiedLines")}` : "";
  announce(`${say("copied")} — ${copied.display}${lines}`, false);
}

/**
 * Straight into the open Ksav document (spec.md §10.2).
 *
 * The clipboard path works whether or not Ksav is running. This one is the
 * AirDrop one, and it is only reachable when presence says it would land.
 */
async function sendToKsav(): Promise<void> {
  const open = tab();
  if (!open) return;
  const view = views.get(open.focused);
  if (!view) return;
  const chosen = view.selection();
  if (chosen === "elsewhere") {
    announce(say("highlightElsewhere"), true);
    return;
  }
  const here = chosen === "none" ? view.here() : null;
  if (chosen === "none" && !here) return;

  // The one moment the answer matters. Asked here rather than every five
  // seconds, and asked *before* the send so a stale endpoint file is reported
  // as itself rather than as a timeout.
  await lookForKsav();
  try {
    const sent =
      chosen === "none"
        ? await api.sendToKsav(here!, here!, 0, null)
        : await api.sendToKsav(chosen.from, chosen.to, chosen.fromChar, chosen.toChar);
    announce(fill("sentToKsavNamed", { ksav: ksavAs("ל"), what: sent.display }), false);
  } catch (e) {
    // "Ksav is not running" and "Ksav refused it" *are* different things to a
    // reader — and that was the argument for showing `String(e)` as it came,
    // which put `PostError`'s English on the first screen of a Hebrew
    // application. The distinction is real; printing the English was never how
    // to keep it. `PostError::code()` names the three, `CODED` in `trouble.ts`
    // has a sentence for each, and the transport string goes where every other
    // one goes — behind the details affordance.
    //
    // This line is the bug `presence.ts` and `trouble.ts` both cite as their
    // reason for existing, in the file neither of them reached.
    const t = trouble(e, "send_to_ksav");
    announce(t.said, true, t.detail);
  }
}

/**
 * The passage the reader has highlighted, as real Ksav markup.
 *
 * Built in Rust by `girsa-ksav` — the same writer Ksav compiles — so a quote
 * written into the buffer and a quote sent over the loopback are the same
 * markup (spec.md §10.3).
 */
async function sourceForBuffer(): Promise<string | null> {
  const open = tab();
  if (!open) return null;
  const view = views.get(open.focused);
  if (!view) return null;
  const chosen = view.selection();
  // The same three-way answer, and the same reason: this used to read a
  // highlight in the other pane as *no highlight* and put the wrong passage in
  // the reader's own document.
  if (chosen === "elsewhere") {
    announce(say("highlightElsewhere"), true);
    return null;
  }
  try {
    if (chosen !== "none") {
      return await api.sourceMarkup(chosen.from, chosen.to, chosen.fromChar, chosen.toChar);
    }
    const here = view.here();
    return here ? await api.sourceMarkup(here, here, 0, null) : null;
  } catch (e) {
    // The same missing `catch` as `copySource`, in the command that writes into
    // the drawer rather than onto the clipboard.
    const t = trouble(e, "copy_scan");
    announce(t.said, true, t.detail);
    return null;
  }
}

// ── Your own layer (spec.md §11, BUILDER.md W27) ───────────────────────────
//
// Note what is **not** here: nothing asks for "my notes on this line". That
// comes back from `showLinks` above, because a note's connection to a sugya is
// a link. What these do is the writing.

/**
 * Write a note about where you are standing (spec.md §11).
 *
 * The three-second one (§7.5's guardrail, inherited): the place is where the
 * reader already is, the title is the first words unless they give one, and
 * there is no *which notebook* to answer. With something highlighted, the note
 * is on that line and the highlight becomes a mark on the same words — which
 * is what highlighting-then-writing means everywhere else.
 */
async function noteHere(): Promise<void> {
  const open = tab();
  if (!open) return;
  const view = views.get(open.focused);
  const at = view?.here();
  if (!at) {
    announce(say("noLineHere"), true);
    return;
  }
  // Prose, so Enter is a new line and Ctrl+Enter keeps it. A note on a sugya
  // is not a filename, and the browser dialog this replaced could hold one
  // line — which is a note you write somewhere else and paste in.
  const text = await ask(say("whatDoYouSay"), { prose: true, hint: say("askNoteHint") });
  if (text === null || text.trim() === "") return;
  try {
    const note = await api.noteWrite(at, text);
    announce(`${say("written")}: ${note.title}`, false);
    // The note is a sefer now, so the shelf and the tabs know one more thing.
    await reload();
    if (linksview.isOpen) await linksview.show(at);
    await yoursview.refresh();
  } catch (e) {
    const t = trouble(e, "write_note");
    announce(t.said, true, t.detail);
  }
}

/**
 * Clip what is highlighted — or the line you are standing on — into the
 * notebook (#107): one gesture, no dialog, the note lands in the Notes tab of
 * the mine drawer with the clipped words as its body and the words lit on the
 * page.
 */
async function clipHere(): Promise<void> {
  const open = tab();
  if (!open) return;
  const view = views.get(open.focused);
  if (!view) {
    announce(say("noLineHere"), true);
    return;
  }
  const where = view.selection();
  if (where === "elsewhere") {
    announce(say("highlightElsewhere"), true);
    return;
  }
  // A passage running across lines is not one note here, and clipping the line
  // the pane happens to stand on would be a different passage than the one
  // highlighted — the same wrongness `selection()` distinguishes itself from.
  if (typeof where !== "string" && where.from !== where.to) {
    announce(say("clipOneLine"), true);
    return;
  }
  const chosen = view.fixSelection();
  const at = chosen?.at ?? view.here();
  if (!at) {
    announce(say("noLineHere"), true);
    return;
  }
  try {
    const note = await api.clipHere(at, chosen ? [chosen.fromChar, chosen.toChar] : undefined);
    announce(`${say("clipped")}: ${note.title}`, false);
    await repaintMarks();
    if (linksview.isOpen) await linksview.show(at);
    await yoursview.open("notes");
  } catch (e) {
    const t = trouble(e, "write_note");
    announce(t.said, true, t.detail);
  }
}

/** Highlight the words that are selected, or mark the line you are on. */
async function markHere(bookmark: boolean): Promise<void> {
  const open = tab();
  if (!open) return;
  const view = views.get(open.focused);
  if (!view) return;
  const chosen = bookmark ? null : view.fixSelection();
  const at = chosen?.at ?? view.here();
  if (!at) return;
  try {
    const mark = await api.markHere(
      at,
      chosen ? [chosen.fromChar, chosen.toChar] : undefined,
    );
    announce(mark.kind === "bookmark" ? say("bookmark") : `${say("marked")}: ${mark.was}`, false);
    await repaintMarks();
    await yoursview.refresh();
  } catch (e) {
    const t = trouble(e, "mark");
    announce(t.said, true, t.detail);
  }
}

/** Keep the question you just asked (spec.md §11). */
async function keepQuery(typed: string): Promise<void> {
  if (typed === "") {
    announce(say("nothingToKeep"), true);
    return;
  }
  const name = await ask(say("nameTheQuery"), { value: typed });
  if (name === null || name.trim() === "") return;
  try {
    const kept = await api.queryKeep(name.trim(), typed);
    announce(`${say("kept")}: ${kept.name}`, false);
    await yoursview.refresh();
  } catch (e) {
    const t = trouble(e, "keep_query");
    announce(t.said, true, t.detail);
  }
}

let pageMenuCleanup: (() => void) | null = null;

function closePageMenu(): void {
  document.querySelector(".page-menu")?.remove();
  pageMenuCleanup?.();
  pageMenuCleanup = null;
}

/** C10: right-click a text page for the verbs that were spread across panels. */
function openPageMenu(x: number, y: number, paneId: PaneId): void {
  closePageMenu();
  const view = views.get(paneId);
  const scan = scans.get(paneId);
  if (!view && !scan) return;
  const menu = document.createElement("div");
  menu.className = "page-menu";
  menu.setAttribute("role", "menu");
  menu.setAttribute("aria-label", say("pageMenu"));
  const item = (label: string, why: string, run: () => void): void => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "book-menu-item";
    b.setAttribute("role", "menuitem");
    b.textContent = label;
    b.title = why;
    b.addEventListener("click", (event) => {
      event.stopPropagation();
      closePageMenu();
      run();
    });
    menu.append(b);
  };
  if (view) {
    item(say("menuCopy"), say("menuCopyWhy"), () => tap(copySource()));
    item(say("menuNote"), say("menuNoteWhy"), () => tap(noteHere()));
    item(say("menuClip"), say("menuClipWhy"), () => tap(clipHere()));
    item(say("menuMark"), say("menuMarkWhy"), () => tap(markHere(false)));
    item(say("menuBookmark"), say("menuBookmarkWhy"), () => tap(markHere(true)));
    item(say("bookStart"), say("bookStartWhy"), () => tap(toggleStartPage(paneId)));
    item(say("menuCorrect"), say("menuCorrectWhy"), () => correct());
    item(say("links"), say("linksWhy"), () => tap(showLinks()));
  }
  item(say("menuReport"), say("menuReportWhy"), () => tap(reportProblem(paneId)));
  document.body.append(menu);
  menu.style.left = `${Math.max(8, Math.min(x, window.innerWidth - 240))}px`;
  menu.style.top = `${Math.max(8, Math.min(y, window.innerHeight - 230))}px`;
  const away = (event: PointerEvent): void => {
    if (!menu.contains(event.target as Node)) closePageMenu();
  };
  const key = (event: KeyboardEvent): void => {
    if (event.key === "Escape") closePageMenu();
  };
  document.addEventListener("pointerdown", away, true);
  document.addEventListener("keydown", key, true);
  pageMenuCleanup = () => {
    document.removeEventListener("pointerdown", away, true);
    document.removeEventListener("keydown", key, true);
  };
  menu.querySelector<HTMLButtonElement>("button")?.focus();
}

/** G11/I4: save a report bundle with the sefer, place, passage and last
 * refusal — a file the reader can send, never uploaded anywhere. */
async function reportProblem(paneId: PaneId): Promise<void> {
  const open = tab();
  const pane = open?.panes.find((p) => p.id === paneId);
  if (!pane) return;
  const view = views.get(paneId);
  const scan = scans.get(paneId);
  const chosen = view?.selection();
  const selected =
    chosen && chosen !== "none" && chosen !== "elsewhere"
      ? (view?.fixSelection()?.words ?? "")
      : "";
  const passage = view?.contextText() || scan?.textOfPage() || "";
  const place = scan ? `${say("page")} ${scan.here()}` : (view?.here() ?? "");
  const body = reportText({
    sefer: titleOf(pane.slug),
    slug: pane.slug,
    place,
    selected,
    passage,
    trouble: lastTrouble ?? undefined,
    window: navigator.userAgent,
    when: new Date().toISOString(),
  });
  try {
    const saved = await api.saveReport(body);
    announce(`${say("reportSaved")} — ${saved.path}`, false);
  } catch (e) {
    const said = trouble(e, "save_report");
    announce(said.said, true, said.detail);
  }
}

/**
 * A line the window says and then stops saying.
 *
 * `detail` is the machine's own string, put on `title` and never in the words —
 * the same arrangement `sayTrouble` makes for an element, for the one surface
 * that is not an element anybody hands over.
 */
let lastTrouble: string | null = null;

function announce(words: string, trouble: boolean, detail?: string): void {
  if (trouble) lastTrouble = detail ?? words;
  if (!root) return;
  let toast = root.querySelector<HTMLElement>(".said");
  if (!toast) {
    toast = document.createElement("p");
    toast.className = "said";
    // A live region, so what the window says is announced rather than only drawn.
    // Ksav's README claims *"the status bar is a live region"* and its snapshot
    // bears that out; this is the same bar in the sibling application (B14).
    announces(toast, say("messages"));
    root.append(toast);
  }
  toast.textContent = words;
  if (detail) toast.title = detail;
  else toast.removeAttribute("title");
  toast.classList.toggle("is-trouble", trouble);
  toast.classList.add("is-on");
  window.clearTimeout(Number(toast.dataset.timer ?? 0));
  toast.dataset.timer = String(
    window.setTimeout(() => toast?.classList.remove("is-on"), 4000),
  );
}

// One `button` for the whole window, in `controls.ts` (B14). There were four of
// these — here, `scanview.ts`, `linksview.ts` and `writing.ts` — which is the
// "two readers of one value" shape this project bans, applied to the thing every
// screen is made of.

void main();
