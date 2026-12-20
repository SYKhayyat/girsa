// A sefer's own page (A4–A5, I5) — the pieces the window adds to the facts
// Rust sends. The record, the credits, the counts and the note are tested in
// `girsa-app` and the shell adapter tests; this checks the labels are said in
// the window's language and a source made into a name.

import { check } from "./harness.mjs";
import { creditLabel, creditValue } from "../.tmp-test/bookview.mjs";
import { say, speakInterface } from "../.tmp-test/say.mjs";

export function run() {
  speakInterface("hebrew");
  check("a source credit has a label", creditLabel("source"), say("bookCreditSource"));
  check("an edition credit has a label", creditLabel("edition"), say("bookCreditEdition"));
  check("a provenance credit has a label", creditLabel("provenance"), say("bookCreditProvenance"));
  check("a licence credit has a label", creditLabel("license"), say("bookCreditLicense"));
  check("an unknown credit is still labelled", creditLabel("something"), say("bookCreditOther"));

  check(
    "a Sefaria source is named, not spelled as its key",
    creditValue({ of: "source", value: "sefaria" }),
    say("fromSefaria"),
  );
  check(
    "an Otzaria source is named",
    creditValue({ of: "source", value: "otzaria" }),
    say("fromOtzaria"),
  );
  check(
    "the reader's own source is yours",
    creditValue({ of: "source", value: "mine" }),
    say("fromMine"),
  );
  check(
    "an edition is the record's own words",
    creditValue({ of: "edition", value: "Lemberg, 1893" }),
    "Lemberg, 1893",
  );
  check(
    "a licence is the record's own words",
    creditValue({ of: "license", value: "Public Domain" }),
    "Public Domain",
  );

  speakInterface("english");
  check("the labels switch language", creditLabel("source"), "Source");
  check("the source name switches too", creditValue({ of: "source", value: "sefaria" }), "Sefaria");
  check("an edition does not get translated", creditValue({ of: "edition", value: "Vilna" }), "Vilna");
  speakInterface("hebrew");
}
