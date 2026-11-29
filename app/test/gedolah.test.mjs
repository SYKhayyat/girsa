// The strip over the columns: who is beside the sefer, and where they are kept.
//
// Issue #44. Rust decides everything on it — `girsa_app::gedolah`, held by
// `a_sefer_opens_with_the_mefarshim_kept_for_its_shelf.rs` — and what is left
// for the window is three small things a reader can see being wrong:
//
//  1. **a commentator with nothing on this sefer is still on the strip**, and
//     says why. He was asked for; a set that lost a member between two
//     masechtos reads as a window that forgot.
//  2. **only a shut column is a button.** A chip that looks pressable and does
//     nothing, or one that reopens a column already open, is the toolbar's
//     old defect on a new bar.
//  3. **the shelf box does not guess.** Seder Zeraim, Bavli and Talmud are
//     three answers to *for which seforim*; where the tab does not already
//     say, the reader does.
//
// The elements themselves are looked at in a browser, by `tools/eyes.mjs`.

import { check, ok } from "./harness.mjs";
import { chips, heading, keepsFor } from "../.tmp-test/gedolah.mjs";
import { personIn } from "../.tmp-test/names.mjs";
import { everyWord, sayIn, speakInterface } from "../.tmp-test/say.mjs";

const shelf = (key, title, kept = false) => ({ key, title, kept });
const one = (name, standing, kept, works = [], en_name = null) => ({
  class: name,
  name,
  en_name,
  works,
  standing,
  kept,
});

/** Orach Chayim, opened from a shelf that keeps the Shach and the Taz, with the
 * Mishnah Berurah opened since. The Shach wrote nothing on Orach Chayim. */
const DESK = {
  base: 1,
  kept: shelf("Halakhah/Shulchan Arukh", "שולחן ערוך", true),
  classes: [
    one("שבתי כהן", "absent", true),
    one("דוד הלוי סגל", "open", true, ["taz-oc"], "Turei Zahav"),
    one("ישראל מאיר הכהן", "open", false, ["mishnah-berurah"]),
    one("אברהם גומבינר", "shut", true, ["magen-avraham", "zayit-raanan"]),
  ],
  unnamed: [],
  shelves: [shelf("Halakhah/Shulchan Arukh", "שולחן ערוך", true), shelf("Halakhah", "הלכה")],
  keeps: 3,
};

export function run() {
  speakInterface("hebrew");

  // ------------------------------------------------------------------ the chips
  const row = chips(DESK);
  check(
    "every class is on the strip, in the order the columns stand — the absent one too",
    row.map((chip) => [chip.said, chip.standing, chip.kept]),
    [
      ["שבתי כהן", "absent", true],
      ["דוד הלוי סגל", "open", true],
      ["ישראל מאיר הכהן", "open", false],
      ["אברהם גומבינר", "shut", true],
    ],
  );
  check(
    "only a shut column opens anything, and it opens every sefer of his",
    row.map((chip) => chip.opens),
    [[], [], [], ["magen-avraham", "zayit-raanan"]],
  );
  check(
    "four ways of standing are four sentences",
    new Set(row.map((chip) => chip.why)).size,
    4,
  );
  ok("and none of them is blank", row.every((chip) => chip.why.trim().length > 0));

  // ------------------------------------------------------------------ his name
  check("a commentator is named in Hebrew in a Hebrew window", personIn("רש\"י", "Rashi", "hebrew"), "רש\"י");
  check("and in English in an English one", personIn("רש\"י", "Rashi", "english"), "Rashi");
  check(
    "one the catalogue names in Hebrew only is not left blank in English",
    personIn("ישראל מאיר הכהן", null, "english"),
    "ישראל מאיר הכהן",
  );

  // ---------------------------------------------------------------- the heading
  ok("a kept tab names the shelf it was opened from", heading(DESK).includes("שולחן ערוך"));
  const byHand = { ...DESK, kept: null };
  ok("columns nobody has kept say so, and name no shelf", !heading(byHand).includes("שולחן ערוך"));
  const stale = { ...DESK, kept: shelf("Halakhah/Shulchan Arukh", "שולחן ערוך", false) };
  ok(
    "a tab opened from a shelf that keeps nothing now does not say it is kept",
    heading(stale) !== heading(DESK) && heading(stale).includes("שולחן ערוך"),
  );
  check(
    "the three headings are three sentences",
    new Set([heading(DESK), heading(byHand), heading(stale)]).size,
    3,
  );

  // -------------------------------------------------------------- the shelf box
  check("a kept tab offers the shelf it was opened from", keepsFor(DESK), "Halakhah/Shulchan Arukh");
  check(
    "columns built by hand under one kept shelf offer that shelf",
    keepsFor(byHand),
    "Halakhah/Shulchan Arukh",
  );
  const fresh = { ...byHand, shelves: DESK.shelves.map((s) => ({ ...s, kept: false })) };
  check("with nothing kept above the sefer, the reader chooses", keepsFor(fresh), null);
  const both = { ...byHand, shelves: DESK.shelves.map((s) => ({ ...s, kept: true })) };
  check("and with two kept shelves above it, the reader chooses", keepsFor(both), null);
  const moved = { ...DESK, shelves: [shelf("Halakhah", "הלכה")] };
  check(
    "a tab whose sefer no longer stands on the shelf it was opened from is not offered that shelf",
    keepsFor(moved),
    null,
  );

  // ------------------------------------------------------- both languages say it
  const mine = everyWord().filter((word) => word.startsWith("gedolah"));
  ok("the strip has sentences", mine.length >= 15);
  const blank = mine.filter(
    (word) => !sayIn(word, "hebrew").trim() || !sayIn(word, "english").trim(),
  );
  check("and every one of them is said in both languages", blank, []);
}
