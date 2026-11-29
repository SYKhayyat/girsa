// A word, and every place it is said (#48) — what the column says and how it
// arranges what Rust handed it. Nothing here asks what a word is or where it
// stands; `girsa_app::inside::said` and `girsa_search::concordance` answer
// those and are tested there. What is left in the window is a sentence and a
// grouping, and both have ways of being quietly wrong.

import { check, ok, notOk } from "./harness.mjs";
import { bySefer, countSaid } from "../.tmp-test/concordanceview.mjs";
import { heldBy } from "../.tmp-test/pane.mjs";
import { fill, say } from "../.tmp-test/say.mjs";

/** A place, as `view::SaidRow` sends it. */
function place(work, address, title = work) {
  return { id: `${work}:${address}`, work, title, address, written: null, era: null, runs: [] };
}

/** An answer with `listed` places out of `total`. */
function found(total, seforim, listed, more = {}) {
  return {
    form: "כארי",
    indexed: "כארי",
    as_typed: true,
    total,
    seforim,
    places: Array.from({ length: listed }, (_, i) => place("bavli/berakhot", `2a:${i + 1}`)),
    ...more,
  };
}

export function run() {
  // --- the count -------------------------------------------------------------
  //
  // Three numbers, and the one a window is tempted to print is the wrong one:
  // `places.length` is the bound, not the count.
  const many = countSaid(found(975, 457, 500), "shelf");
  ok("the count is every place, not the places listed", many.includes("975"));
  ok("and the seforim are the ones the count is spread over", many.includes("457"));
  ok(
    "a list shorter than the count says how many it shows",
    many.includes(fill("concordanceCut", { shown: 500 })),
  );
  notOk(
    "a list that is all of them says nothing about being cut",
    countSaid(found(5, 4, 5), "shelf").includes(fill("concordanceCut", { shown: 5 })),
  );
  check(
    "five places in four seforim",
    countSaid(found(5, 4, 5), "shelf"),
    `${fill("concordancePlaces", { count: 5 })} ${fill("concordanceInSeforim", { count: 4 })}`,
  );
  // One is not `1 places`, in either half.
  check(
    "one place in one sefer is said as one",
    countSaid(found(1, 1, 1), "shelf"),
    `${say("concordanceOnePlace")} ${say("concordanceInOneSefer")}`,
  );
  // Inside one sefer the number of seforim is not news, and printing `in one
  // sefer` would read as a finding about the shelf.
  check(
    "in one sefer the sefer is *this one*",
    countSaid(found(3, 1, 3), "here"),
    `${fill("concordancePlaces", { count: 3 })} ${say("concordanceInThisSefer")}`,
  );

  // Zero is two different sentences: one sends a reader to widen, the other to
  // the search.
  check("nowhere on the shelf", countSaid(found(0, 0, 0), "shelf"), say("concordanceNone"));
  check("not in this sefer", countSaid(found(0, 0, 0), "here"), say("concordanceNoneHere"));
  notOk(
    "zero is never printed as a number of places",
    countSaid(found(0, 0, 0), "shelf").includes("0"),
  );

  // The word counted is not always the word asked: the index holds `ויאמר` and
  // the reader highlighted `וַיֹּאמֶר`. Whether those differ is Rust's answer and
  // is not worked out here by comparing strings.
  const pointed = found(9, 2, 9, { form: "וַיֹּאמֶר", indexed: "ויאמר", as_typed: false });
  ok(
    "a pointed word says which form was counted",
    countSaid(pointed, "shelf").includes(fill("concordanceIndexed", { form: "ויאמר" })),
  );
  notOk(
    "a word asked as the index holds it says nothing about forms",
    countSaid(found(9, 2, 9), "shelf").includes("״"),
  );
  // …and most of all when nothing was found: *no sefer says ויאמר* answers a
  // different question than the one the reader thinks they asked.
  ok(
    "zero still says which form was looked for",
    countSaid({ ...pointed, total: 0, seforim: 0, places: [] }, "shelf").includes("ויאמר"),
  );
  // `as_typed` is what decides, not the two strings: Rust said they are one
  // word, so nothing is said even where the spellings differ on the wire.
  notOk(
    "the window does not compare the forms itself",
    countSaid(found(2, 1, 2, { form: "כארי", indexed: "אחר", as_typed: true }), "shelf").includes(
      "אחר",
    ),
  );

  // --- each sefer named once -------------------------------------------------
  const groups = bySefer([
    place("bavli/berakhot", "2a:1", "ברכות"),
    place("bavli/berakhot", "2a:8", "ברכות"),
    place("mishnah-berurah", "1:1", "משנה ברורה"),
    place("bavli/berakhot", "3a:2", "ברכות"),
  ]);
  check(
    "a sefer is named once above its places",
    groups.map((group) => [group.title, group.places.length]),
    [
      ["ברכות", 2],
      ["משנה ברורה", 1],
      ["ברכות", 1],
    ],
  );
  // The third group is the point: the order is the engine's, and a window that
  // gathered Berakhot's last place up under the first heading would be
  // deciding what order a concordance is in.
  check(
    "the places stay in the order they came in",
    groups.flatMap((group) => group.places.map((p) => p.address)),
    ["2a:1", "2a:8", "1:1", "3a:2"],
  );
  check("nothing listed is no groups", bySefer([]), []);

  // --- what a pane keeps of an answer ----------------------------------------
  //
  // The page is a window of lines that moves, so the places are kept by line
  // and painted as lines arrive. One line that says the word three times is
  // cut once, with three ranges.
  const held = heldBy(
    [
      { id: "a", from: 0, to: 3 },
      { id: "a", from: 8, to: 11 },
      { id: "b", from: 4, to: 7 },
    ],
    null,
  );
  check("places are kept by the line they are on", [...held.byId], [
    ["a", [[0, 3], [8, 11]]],
    ["b", [[4, 7]]],
  ]);
  check("a word lit across a page is standing nowhere", held.current, null);
  check(
    "a bar's place is the one it stands on",
    heldBy([{ id: "a", from: 0, to: 3 }, { id: "b", from: 4, to: 7 }], 1).current,
    { id: "b", span: [4, 7] },
  );
  check("an index past the list is standing nowhere", heldBy([{ id: "a", from: 0, to: 3 }], 4).current, null);
  check("no places is nothing held, not an empty answer", heldBy([], 0), null);
}
