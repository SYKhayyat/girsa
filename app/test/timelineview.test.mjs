// The timeline panel (#46) — what the window says about a row, and what it
// leaves to Rust. The register, its ordering and its dates are tested in
// `girsa_corpus::commentator` and `view::CommentatorsView`; this checks the
// drawn names, the labels and the filter.

import { check, ok, notOk } from "./harness.mjs";
import {
  doubtSaid,
  shownPeople,
  timelineFoot,
  timelineMatches,
  timelineName,
  timelineOn,
  timelineWhen,
} from "../.tmp-test/timelineview.mjs";
import { fill, say, speakInterface } from "../.tmp-test/say.mjs";
import { speak } from "../.tmp-test/names.mjs";

function row(extra = {}) {
  return {
    key: "rashi",
    name: "רש״י",
    also_called: ["רש\"י"],
    en_name: "Rashi",
    era: null,
    years: "1090–1090",
    works: 2,
    on: [
      { slug: "bavli/berakhot", he_title: "ברכות", en_title: "Berakhot" },
      { slug: "torah/genesis", he_title: "בראשית", en_title: "Genesis" },
    ],
    doubted: [],
    ...extra,
  };
}

export function run() {
  speakInterface("hebrew");
  speak("hebrew");
  check("a named person is shown in the seforim's language", timelineName(row()), "רש״י");
  check(
    "a dated person shows the years",
    timelineWhen(row()),
    "1090–1090",
  );
  check("an undated person says no date", timelineWhen(row({ years: null })), say("chainNoDate"));
  check("an era is used when the years are not known", timelineWhen(row({ years: null, era: "ראשונים" })), "ראשונים");

  check(
    "each base sefer is named in the seforim's language",
    timelineOn(row()),
    ["ברכות", "בראשית"],
  );

  // Filtering folds the marks the catalogue writes differently and never
  // rewrites a name that was not asked for.
  ok("a name matches itself", timelineMatches(row(), "רש״י"));
  ok("a name matches without gershayim", timelineMatches(row(), "רשי"));
  ok("an English name matches", timelineMatches(row(), "rashi"));
  ok("a spelling also called matches", timelineMatches(row(), "רש\"י"));
  notOk("another name does not match", timelineMatches(row(), "רמב״ם"));
  check("a query keeps the register's order", shownPeople({ people: [row({ name: "b" }), row({ name: "a" })], anonymous: 0, unplaced: 0 }, "").map((p) => p.name), ["b", "a"]);

  // The foot names what the rows cannot place; zero says nothing rather than
  // `0 without an author`.
  check("anonymous and unplaced are counted in the foot", timelineFoot({ people: [], anonymous: 2, unplaced: 3 }), `${fill("timelineAnonymous", { count: 2 })} · ${fill("timelineUnplaced", { count: 3 })}`);
  check("nothing to count is no sentence", timelineFoot({ people: [], anonymous: 0, unplaced: 0 }), "");

  const attributed = {
    slug: "attributed-work",
    he_title: "ספר מיוחס",
    en_title: "Attributed Work",
    said: "מיוחס ל",
    to: "רש״י",
  };
  check(
    "a doubted attribution names the work, the phrase and the name it carried",
    doubtSaid(attributed),
    "ספר מיוחס — מיוחס ל רש״י",
  );

  speakInterface("english");
  speak("english");
  check("in English the person's English name is shown", timelineName(row()), "Rashi");
  check("and the base sefer is English", timelineOn(row()), ["Berakhot", "Genesis"]);
  speakInterface("hebrew");
  speak("hebrew");
}
