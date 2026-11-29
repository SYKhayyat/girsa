// The chip row, and the one thing on it that must never be translated.
//
// `chips.ts` was extracted so a second search bar could exist without a second
// idea of what the options are, and it shipped with nothing under `app/test/`.
// What it holds is not markup — the markup is four `createElement` calls — it is
// **the table between the engine's keys and the reader's words**, and a table
// has exactly two ways of being wrong: a row that says the wrong thing, and a
// row that is not there.
//
// The second one is the one that gets you, because it fails soft. `chipSaid`
// ends `return choice.label`, and `label` is the engine's own English — so a
// mode added in Rust and forgotten here does not throw, does not blank, and does
// not look broken. It draws `Instruments ▾` in a fully Hebrew window, which is
// finding 7 all over again: *opening the search in a Hebrew window greeted them
// with `torat emet ▾ | whole shelf ▾`*. That fallback is right for the one chip
// whose labels are data, and it is a silent hole for the four whose labels are
// interface.
//
// So the last test in this file reads `crates/girsa-search` and asserts the
// table covers it. Same shape as `styles.test.mjs` reading the stylesheet and
// `check-card.sh` reading the Rust: the guard is only worth having if it reads
// the source of truth rather than a copy somebody kept in step by hand.

import { readFileSync } from "node:fs";
import path from "node:path";
import { check, ok } from "./harness.mjs";
import {
  chipName,
  chipSaid,
  instrumentSaid,
  landingSaid,
  nearSaid,
  noteSaid,
  rungSaid,
  unpricedSaid,
} from "../.tmp-test/chips.mjs";
import { say } from "../.tmp-test/say.mjs";
import { trouble } from "../.tmp-test/trouble.mjs";
import { ROOT } from "../tools/paths.mjs";

/** A choice off the wire, with only the fields these functions read. */
function choice(key, label, sigil = null) {
  return { key, label, sigil, chosen: false };
}

/**
 * Every variant of a `spelled!` table, read out of the Rust that declares it.
 *
 * `girsa_corpus::spelled!(Mode { ToratEmet => "ToratEmet", … })` is the macro
 * that decides what a key is on the wire, so it is what this asks. Reading the
 * enum's `pub enum` body instead would find the variants and not the spellings,
 * and the spellings are the protocol.
 */
function spelled(file, name) {
  const source = readFileSync(path.join(ROOT, file), "utf8");
  const table = new RegExp(`spelled!\\(${name}\\s*\\{([^}]*)\\}`, "u").exec(source);
  if (!table) throw new Error(`no spelled!(${name}) table in ${file}`);
  return [...table[1].matchAll(/=>\s*"([^"]+)"/gu)].map((m) => m[1]);
}

export function run() {
  // --- the chip whose labels are the corpus's own words ----------------------
  //
  // The scope chip's labels are **the names of shelves and seforim**, written by
  // whoever wrote the sefer, in whatever language they wrote it. Translating one
  // would be the window renaming a work.
  check("a shelf keeps the name the corpus gave it", chipSaid("where", choice("x", "ברכות")), "ברכות");
  check(
    "and an English one is not turned into Hebrew either",
    chipSaid("where", choice("x", "Mishneh Torah")),
    "Mishneh Torah",
  );
  // Empty is the one case that is not data: no scope set is *the whole shelf*,
  // which is the interface's sentence and not the corpus's.
  ok("no scope set says so in the reader's language", chipSaid("where", choice("x", "")) !== "");

  // --- the four chips whose labels are interface -----------------------------
  //
  // Every one of these arrives off the wire carrying an English `label`, and the
  // test is that the label is **not** what comes out.
  for (const [chip, key] of [
    ["mode", "ToratEmet"],
    ["match", "Word"],
    ["together", "Phrase"],
    ["instrument", "Gematria"],
  ]) {
    const said = chipSaid(chip, choice(key, "THE WIRE'S OWN ENGLISH"));
    ok(`${chip}/${key} is said in the reader's words, not the wire's`, said !== "THE WIRE'S OWN ENGLISH");
    ok(`${chip}/${key} is said as something`, said.length > 0);
  }

  // --- the number the reader set ---------------------------------------------
  //
  // `Near` carries its number in the key, because `Near5` and `Near12` are two
  // chip choices rather than one chip with a setting. So the label is a sentence
  // with a number in it and the number comes out of the key.
  const near = chipSaid("together", choice("Near12", "within 12 words"));
  ok("the distance the reader set is in what the chip says", near.includes("12"));
  ok("and it is not the wire's sentence", !near.includes("within"));
  check(
    "a different distance is a different sentence",
    chipSaid("together", choice("Near5", "x")) === chipSaid("together", choice("Near12", "x")),
    false,
  );

  // `Near` with no number and `Near` with something that is not one are both
  // refused in Rust — `chips.rs` asserts `Nearbanana` and bare `Near` are
  // errors. Nothing should be inventing a distance here either.
  for (const bad of ["Near", "Nearbanana"]) {
    check(
      `${bad} is not read as a distance`,
      chipSaid("together", choice(bad, "off the wire")),
      "off the wire",
    );
  }

  // --- a chip this window has not been taught --------------------------------
  //
  // Its own key is a worse label than a translation and a better one than
  // nothing, and it must never be silently blank — a chip with no face is a
  // control a reader cannot see.
  check("an unknown chip is named by its key", chipName("mizrach"), "mizrach");
  ok("every chip this window knows has a name", ["mode", "where", "match", "together", "instrument"].every((k) => chipName(k) !== k));

  // --- and the hole the fallback leaves --------------------------------------
  //
  // The whole point of this file. Every key `girsa-search` can put on the wire
  // has to have a word here, or it reaches a Hebrew window in English and
  // nothing anywhere says so.
  const tables = [
    ["mode", "crates/girsa-search/src/lib.rs", "Mode"],
    ["match", "crates/girsa-search/src/torat_emet.rs", "Match"],
    ["instrument", "crates/girsa-search/src/chips.rs", "Sounding"],
  ];
  for (const [chip, file, name] of tables) {
    const keys = spelled(file, name);
    ok(`${name} has variants to check`, keys.length > 0);
    for (const key of keys) {
      const label = `${name}::${key} — off the wire`;
      ok(
        `${chip}/${key} has a word in this window`,
        chipSaid(chip, choice(key, label)) !== label,
      );
    }
  }
  // `Together` is not a `spelled!` table — the spelling *is* the number for
  // `Near` — so its two fixed keys are named here and its third is the pair of
  // assertions above.
  for (const key of ["Anywhere", "Phrase"]) {
    const label = `Together::${key} — off the wire`;
    ok(`together/${key} has a word in this window`, chipSaid("together", choice(key, label)) !== label);
  }

  // --- the ladder's rungs -----------------------------------------------------
  //
  // The same hole, one table over. A rung added in Rust and forgotten here
  // falls back to the wire's English on its offer chip, in a Hebrew window.
  // `Rung::name` is a `match`, not a `spelled!` table, so it is read as one.
  const ladder = readFileSync(path.join(ROOT, "crates/girsa-search/src/ladder.rs"), "utf8");
  const named = /pub const fn name\(self\)[^{]*\{([\s\S]*?)\n {4}\}/u.exec(ladder);
  const rungs = named ? [...named[1].matchAll(/=>\s*"([a-z]+)"/gu)].map((m) => m[1]) : [];
  ok("the ladder has rungs to check", rungs.length >= 9);
  for (const rung of rungs) {
    const label = `Rung::${rung} — off the wire`;
    ok(`the rung ${rung} has a word in this window`, rungSaid({ rung, label }) !== label);
  }

  // --- what a search did, in the reader's words ------------------------------
  //
  // FINDINGS.md F1. The engine used to send a sentence — `4 results — 2 match
  // other forms (…)` — and the search panel gave it to `trouble()`, which words
  // refusals and had never heard of it. This is what that drew, after every
  // Smart search, every gematria and every scan:
  const failed = trouble("4 results — 2 match other forms (other forms, other endings)").said;

  const widened = noteSaid({
    what: "widened",
    exact: 2,
    total: 6,
    rungs: ["prefixes", "endings", "spellings"],
    tried: ["prefixes", "endings", "spellings"],
  });
  ok("a Smart search is not announced as a failure", widened !== failed);
  ok("it says how many were found", widened.includes("6"));
  ok("and how many of them the other forms added", widened.includes("4"));
  for (const word of ["rungPrefixes", "rungEndings", "rungSpellings"]) {
    ok(`and names ${word} in the window's own words`, widened.includes(say(word)));
  }
  ok("with none of the wire's names in it", !/prefixes|endings|spellings/u.test(widened));

  const nothingAdded = noteSaid({
    what: "widened",
    exact: 3,
    total: 3,
    rungs: ["prefixes"],
    tried: ["prefixes"],
  });
  ok("other forms that added nothing are said to have added nothing", nothingAdded !== "");
  ok("which is a different sentence from the one with a number in it", nothingAdded !== widened);
  ok("and does not claim a count of zero as a finding", !nothingAdded.includes("0"));

  const none = noteSaid({ what: "widened", exact: 0, total: 0, rungs: [], tried: ["prefixes", "endings"] });
  ok("a zero says what was tried", none.includes(say("rungPrefixes")) && none.includes(say("rungEndings")));
  check(
    "and a zero that tried nothing has nothing to add to *nothing was found*",
    noteSaid({ what: "widened", exact: 0, total: 0, rungs: [], tried: [] }),
    "",
  );

  const mistyped = noteSaid({ what: "mistyped", exact: 1, total: 4, forgave: true });
  ok("the Mistyped mode says how many it found and how many it forgave", mistyped.includes("4") && mistyped.includes("3"));
  ok("and is not the Smart sentence", mistyped !== widened && !mistyped.includes("("));
  ok(
    "typed right, it says so rather than claiming to have forgiven nothing",
    noteSaid({ what: "mistyped", exact: 4, total: 4, forgave: true }) !== mistyped,
  );
  ok(
    "a zero says a mistake was allowed for",
    noteSaid({ what: "mistyped", exact: 0, total: 0, forgave: true }) !== "",
  );
  check(
    "and words too short to forgive anything in have nothing to add to a zero",
    noteSaid({ what: "mistyped", exact: 0, total: 0, forgave: false }),
    "",
  );

  // One result is not *1 results*, and one of several is not *1 of them* —
  // the terminal's sentence said the first, and these two said both.
  for (const what of ["widened", "mistyped"]) {
    const note = (exact, total) =>
      noteSaid({ what, exact, total, rungs: ["endings"], tried: ["endings"], forgave: true });
    const alone = note(0, 1);
    ok(`${what}: a single result that was added is said, and not as a count`, alone !== "" && !/\d/u.test(alone));
    const oneOfFive = note(4, 5);
    ok(`${what}: one of several is one, and the several are counted`, oneOfFive.includes("5") && !oneOfFive.includes("1"));
    ok(`${what}: which is not the sentence for two of them`, oneOfFive !== note(3, 5).replace("2", "1"));
    const asTyped = note(1, 1);
    ok(`${what}: a single result as typed is not called all of them`, asTyped !== "" && asTyped !== note(3, 3));
  }

  const words = noteSaid({ what: "words", count: 14, named: ["תורה", "גמול"] });
  ok("an instrument's words are listed as words", words.includes("תורה") && words.includes("גמול"));
  ok("with how many there are", words.includes("14"));
  ok("and how many are not shown", words.includes("12"));
  ok(
    "and nothing is said to be left over when all of them are named",
    !/\d/u.test(noteSaid({ what: "words", count: 2, named: ["תורה", "גמול"] }).replace("2", "")),
  );

  const scan = noteSaid({ what: "read_through", seforim: 3 });
  ok("a scan says how many seforim it read", scan.includes("3"));
  ok("and is not a failure either", scan !== failed);

  const rung = noteSaid({ what: "rung", rung: "endings" });
  ok("a rung that was clicked is named", rung.includes(say("rungEndings")));

  // ── what an instrument was asked, in the window's words (F9) ──────────────
  //
  // The header over a gematria was `words that come to 611, as תורה does` in a
  // Hebrew window: `Instrument::describe`, an English sentence with the
  // reader's word inside it. The instrument crosses as what it is — a kind, a
  // number, the letters — and the sentence is made here.
  const LATIN = /[A-Za-z]/u;
  const instruments = [
    [{ what: "gematria", value: 611, of: "תורה" }, ["611", "תורה"]],
    [{ what: "gematria", value: 613, of: null }, ["613"]],
    [{ what: "notarikon", letters: "מקאש", at: "start" }, ["מקאש"]],
    [{ what: "notarikon", letters: "מקאש", at: "end" }, ["מקאש"]],
    [{ what: "atbash", typed: "בבל", becomes: "ששכ" }, ["בבל", "ששכ"]],
    [{ what: "dilug", letters: "תורה", skips: { start: 1, end: 50 } }, ["תורה", "1", "50"]],
  ];
  const headers = new Set();
  for (const [instrument, holds] of instruments) {
    const header = instrumentSaid(instrument);
    const name = `${instrument.what}${instrument.at ? `/${instrument.at}` : ""}${instrument.of === null ? "/number" : ""}`;
    ok(`${name}: the header holds what was asked`, holds.every((h) => header.includes(h)));
    ok(`${name}: and is not the engine's English`, !LATIN.test(header));
    ok(`${name}: and leaves no hole unfilled`, !header.includes("{"));
    headers.add(header);
  }
  check("each instrument is said differently", headers.size, instruments.length);
  check("an instrument this window does not know says nothing", instrumentSaid({ what: "from-the-future" }), "");

  // ── a mareh makom that is not one place (F9) ──────────────────────────────
  const place = { said: "שבת דף לא.", reference: "girsa:bavli/shabbat/31a", id: "x", work: "bavli/shabbat" };
  check(
    "one place is said as the place",
    landingSaid({ typed: "שבת לא.", candidates: 1, places: [place], near: [] }),
    "שבת דף לא.",
  );
  const nowhere = landingSaid({ typed: "שבת קצט.", candidates: 0, places: [], near: [] });
  ok("no place says what was typed", nowhere.includes("שבת קצט."));
  ok("in the window's words", !LATIN.test(nowhere));
  const several = landingSaid({ typed: "הלכות שבת ב", candidates: 3, places: [place, place], near: [] });
  ok("several say how many it could be", several.includes("3") && several.includes("הלכות שבת ב"));
  ok("which counts the ones the shelf could not rule out, not only the ones here", !several.includes("2"));
  ok("and is a different sentence from none", several !== nowhere && !LATIN.test(several));

  const notThere = nearSaid({ what: "address_not_there", work: "ברכות", address: "99a" });
  ok("a sefer that is here without that address is named, with the address", notThere.includes("ברכות") && notThere.includes("99a"));
  const notHere = nearSaid({ what: "not_on_the_shelf", work: "ספר החינוך" });
  ok("a sefer that is not on the shelf is named and said not to be", notHere.includes("ספר החינוך") && notHere !== notThere);
  ok("neither is the engine's English", !/is here|would answer/u.test(notThere + notHere));
  check("another title is the title", nearSaid({ what: "other_title", spelling: "שבת הארץ" }), "שבת הארץ");
  check("a near miss this window does not know says nothing", nearSaid({ what: "from-the-future" }), "");

  // ── a rung that could not be counted (F12) ────────────────────────────────
  //
  // `Offers::refused` exists so that a missing chip is not read as *nothing
  // down that road*. The shell sent the offers and dropped these.
  const unpriced = unpricedSaid({
    rung: "prefixes",
    why: "too-many-forms: widening those words into all their forms would take 4032 exact searches",
  });
  ok("the rung is named in the window's words", unpriced.said.includes(say("rungPrefixes")));
  ok("with why, which is the refusal's own sentence", unpriced.said.includes(trouble("too-many-forms: x").said));
  ok("and the engine's sentence is kept for the hover", unpriced.detail.includes("4032"));
  ok(
    "the mode for a wrong letter is named as the mode",
    unpricedSaid({ rung: "mistyped", why: "too-many-mistakes: x" }).said.includes(say("modeMistyped")),
  );

  // A kind this window has not been taught is silence, and never the sentence
  // for a refusal: *nothing more to say* is true and *the action failed* is not.
  check("a note this window does not know says nothing", noteSaid({ what: "from-the-future" }), "");
}
