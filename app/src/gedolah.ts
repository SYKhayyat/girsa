// The mefarshim beside what you are reading, and the shelf they are kept for.
//
// Issue #44. A Gemara with Rashi and Tosfos beside it was something a reader
// built on one masechta and then built again on the next one, out of a list of
// forty. The columns can be **kept for a shelf** now — `girsa_app::gedolah` —
// and a sefer on that shelf opens with them.
//
// This is the strip over the columns that says so. One line: who is beside the
// sefer, who was kept and has nothing on *this* one, and where what is open
// could be kept.
//
// # It decides nothing
//
// Which columns are mefarshim, whose they are, how each one stands, which
// shelves the sefer is on and whether there is anything to keep all arrive in
// `GedolahView`. What is here is words and furniture, and the one rule a row of
// chips needs: **a commentator with nothing on this sefer is still on the
// strip**. The reader kept the Ran for Shas; on Shabbos he is greyed and said,
// not missing — a set that quietly lost a member between two masechtos would
// read as a window that forgot what it was asked for.
//
// # Why a strip and not a column
//
// AlHaTorah greys a *lane*, because its page is one unit wide and every
// commentator has a slot on it. A column here is a pane with a sefer in it, and
// a pane with no sefer — a quarter of the window, empty, for as long as the tab
// is open — is furniture nobody can read. What a lane is greyed *for* is the
// line that has nothing on it, and that is the pane's own business
// (`PaneView.goTo`): the column stays where it is and dims.

import type { ColumnStanding, GedolahClass, GedolahView } from "./api.ts";
import { button, choice, region } from "./controls.ts";
import { person } from "./names.ts";
import { fill, say } from "./say.ts";

/** One commentator on the strip. */
export interface Chip {
  /** His key, for the document and for a test to find him by. */
  class: string;
  /** His name, in the language the seforim are named in. */
  said: string;
  standing: ColumnStanding;
  /** `false` for a column opened since, or on a tab nobody has kept. */
  kept: boolean;
  /** The sentence behind the chip. */
  why: string;
  /** What a click opens: his seforim, where he has some and they are shut. */
  opens: string[];
}

/** What the hover says about how a commentator stands. */
function why(one: GedolahClass): string {
  if (one.standing === "absent") return say("gedolahAbsentWhy");
  if (one.standing === "shut") return say("gedolahShutWhy");
  return one.kept ? say("gedolahOpenWhy") : say("gedolahNewWhy");
}

/** The chips, in the order the columns stand. */
export function chips(view: GedolahView): Chip[] {
  return view.classes.map((one) => ({
    class: one.class,
    said: person(one.name, one.en_name),
    standing: one.standing,
    kept: one.kept,
    why: why(one),
    opens: one.standing === "shut" ? one.works : [],
  }));
}

/**
 * The sentence at the head of the strip.
 *
 * Three states, and the third is the one that would otherwise be a lie: a tab
 * opened from a shelf that has since stopped keeping anything — it travelled in
 * a named arrangement, or the shelf was forgotten from another window — says
 * *was*, because *kept for בבלי* over a shelf that keeps nothing is a claim
 * about the next masechta that is no longer true.
 */
export function heading(view: GedolahView): string {
  if (!view.kept) return say("gedolahNotKept");
  return fill(view.kept.kept ? "gedolahKeptFor" : "gedolahWasKeptFor", {
    shelf: view.kept.title,
  });
}

/**
 * The shelf the *keep for* box starts on, or `null` for *choose one*.
 *
 * The shelf this tab was opened from, and otherwise the one shelf above the
 * sefer that has anything kept. Where there is neither — or more than one —
 * the reader says. Seder Zeraim, Bavli and Talmud are three different answers
 * to *for which seforim*, and a default would be this window deciding how
 * much of the bookcase a person reads with Rashi.
 */
export function keepsFor(view: GedolahView): string | null {
  if (view.kept && view.shelves.some((shelf) => shelf.key === view.kept?.key)) {
    return view.kept.key;
  }
  const kept = view.shelves.filter((shelf) => shelf.kept);
  return kept.length === 1 && kept[0] ? kept[0].key : null;
}

/** What the strip can do, handed in so that this module calls nothing. */
export interface Doing {
  /** Open these seforim beside the base. */
  open: (works: string[]) => void | Promise<void>;
  /** Keep what is open for this shelf. */
  keep: (shelf: string) => void | Promise<void>;
  /** Stop keeping anything for this shelf. */
  forget: (shelf: string) => void | Promise<void>;
  /** What a sefer is called — for the ones that cannot be kept. */
  titleOf: (slug: string) => string;
}

/** One chip, as an element. A shut one is a button; the rest are words. */
function chipElement(chip: Chip, doing: Doing): HTMLElement {
  const state = chip.kept ? chip.standing : "new";
  if (chip.opens.length > 0) {
    const out = button(chip.said, chip.why, () => doing.open(chip.opens));
    out.className = `gedolah-chip is-${state}`;
    out.dataset.class = chip.class;
    return out;
  }
  const out = document.createElement("span");
  out.className = `gedolah-chip is-${state}`;
  out.dataset.class = chip.class;
  out.textContent = chip.said;
  out.title = chip.why;
  return out;
}

/** The strip. */
export function strip(view: GedolahView, doing: Doing): HTMLElement {
  const out = region("group", say("gedolah"), "gedolah");

  const head = document.createElement("span");
  head.className = "gedolah-head";
  head.textContent = heading(view);
  out.append(head);

  const row = document.createElement("span");
  row.className = "gedolah-chips";
  for (const chip of chips(view)) row.append(chipElement(chip, doing));
  out.append(row);

  if (view.unnamed.length > 0) {
    const unnamed = document.createElement("span");
    unnamed.className = "gedolah-unnamed";
    unnamed.textContent = fill("gedolahUnnamed", {
      seforim: view.unnamed.map(doing.titleOf).join(" · "),
    });
    unnamed.title = say("gedolahUnnamedWhy");
    out.append(unnamed);
  }

  // Nothing above this sefer keeps anything and nothing here can be kept: the
  // strip is the one sentence about the columns that have no author, and a
  // box of shelves beside a button that could never be pressed is not help.
  if (view.keeps === 0 && !view.shelves.some((shelf) => shelf.kept)) return out;

  const tools = document.createElement("span");
  tools.className = "gedolah-tools";
  const shelves = choice(say("gedolahShelf"), "gedolah-shelf");
  const none = document.createElement("option");
  none.value = "";
  none.textContent = say("gedolahChooseShelf");
  shelves.append(none);
  for (const shelf of view.shelves) {
    const option = document.createElement("option");
    option.value = shelf.key;
    option.textContent = shelf.kept
      ? fill("gedolahShelfKept", { shelf: shelf.title })
      : shelf.title;
    shelves.append(option);
  }
  shelves.value = keepsFor(view) ?? "";

  const keep = button(say("gedolahKeep"), say("gedolahKeepWhy"), () => doing.keep(shelves.value));
  keep.classList.add("gedolah-keep");
  const forget = button(say("gedolahForget"), say("gedolahForgetWhy"), () =>
    doing.forget(shelves.value),
  );
  forget.classList.add("gedolah-forget");

  // A button that cannot do anything on the shelf that is chosen is off, and
  // says nothing it would not do: *keep* with no shelf chosen or nothing to
  // keep, *forget* on a shelf that keeps nothing.
  const settle = (): void => {
    const chosen = view.shelves.find((shelf) => shelf.key === shelves.value);
    keep.disabled = !chosen || view.keeps === 0;
    forget.disabled = !chosen?.kept;
  };
  shelves.addEventListener("change", settle);
  settle();

  tools.append(shelves, keep, forget);
  out.append(tools);
  return out;
}
