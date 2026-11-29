// A caught error, as a sentence a reader can act on.
//
// There were ten `textContent = String(e)` sites in this application, so a reader
// whose PDF would not open was shown a Rust `io::Error` in English. The rule this
// file holds is the one the fix adopted: every user-visible failure names what
// failed in the reader's words, the thing they can act on, and exactly one place
// to look. The raw string is kept — on `title` — and is never the message.

import { check, ok, notOk } from "./harness.mjs";
import { codeOf, trouble, raw } from "../.tmp-test/trouble.mjs";
import { readFileSync } from "node:fs";
import path from "node:path";
import { ROOT } from "../tools/paths.mjs";

const LATIN = /[A-Za-z]/;

/** Real strings, as `girsa-post` and the shell produce them. */
const REAL = [
  ["post-not-running: ksav is not running", "reach_ksav"],
  ["post-unreachable: could not reach ksav: connection timed out", "reach_ksav"],
  ["post-refused: ksav refused it: 413 body too large", "send_to_ksav"],
  ["The system cannot find the file specified. (os error 2)", "open_pdf"],
  ["Access is denied. (os error 5)", "open_pdf"],
  ["No connection could be made because the target machine actively refused it", "send_to_ksav"],
  ["expected value at line 1 column 1", "read_links"],
  ["something nobody has ever seen before", "read_page"],
];

export async function run() {
  // The rule, over every shape the machine actually produces.
  for (const [message, doing] of REAL) {
    const t = trouble(message, doing);
    notOk(`"${message.slice(0, 34)}…" → no Latin in the sentence`, LATIN.test(t.said));
    ok(`"${message.slice(0, 34)}…" → the sentence is not empty`, t.said.length > 8);
    check(`"${message.slice(0, 34)}…" → the raw string is kept`, t.detail, message);
    notOk(`"${message.slice(0, 34)}…" → the raw string is not the sentence`, t.said.includes(message));
  }

  // Same underlying error, two things being attempted, two sentences: a timeout
  // reaching a sibling application and a timeout reading a page are the same
  // `io::Error` and entirely different things to be told.
  const a = trouble("connection timed out", "reach_ksav");
  const b = trouble("connection timed out", "read_page");
  ok("a timeout reaching the sibling names the sibling", a.said.includes("כְּתָב"));
  ok("a timeout reading a page names the page", b.said.includes("העמוד"));
  check("so the same error gives two sentences", a.said === b.said, false);

  // The four families that carry a reader-actionable distinction. The first
  // three are `girsa_post::PostError::code()` now, not its English words.
  ok(
    "not running says so plainly",
    trouble("post-not-running: ksav is not running", "reach_ksav").said.includes("אינו פועל"),
  );
  ok(
    "unreachable says it may have closed badly",
    trouble("post-unreachable: could not reach ksav: connection timed out", "reach_ksav").said.includes(
      "נסגר שלא כשורה",
    ),
  );
  ok(
    "refused says it was refused",
    trouble("post-refused: ksav refused it: 413", "send_to_ksav").said.includes("נדחתה"),
  );
  ok(
    "a missing file says the file is missing",
    trouble("The system cannot find the file specified. (os error 2)", "open_pdf").said.includes("אינו נמצא"),
  );
  ok(
    "no permission says there is no permission",
    trouble("Access is denied. (os error 5)", "open_pdf").said.includes("הרשאה"),
  );

  // An unrecognised error is a worse message, never a missing one.
  const unknown = trouble("", "read_page");
  ok("an unrecognised error still names what failed", unknown.said.includes("העמוד"));
  ok("and still points at the one place to look", unknown.said.includes("הצבה"));

  // Whatever a `catch` can hold.
  check("a string", raw("plain"), "plain");
  check("an Error", raw(new Error("boom")), "boom");
  check("a Tauri rejection object", raw({ message: "invoke failed" }), "invoke failed");
  check("undefined", raw(undefined), "undefined");
  ok("and none of them throw", trouble(undefined).said.length > 0);

  // ── the refusals this codebase makes on purpose ───────────────────────────
  //
  // Matched by the **name** Rust puts on them, not by the words. These fourteen
  // used to be regexes against Rust's English `Display` prose, which made every
  // error string in the repository load-bearing API with no test on the Rust
  // side — reword `"there is no index here"` and both halves stayed green while
  // the reader stopped being told what to run.

  ok(
    "a coded refusal is read by its code",
    trouble("no-index: there is no index here", "search").said.includes("girsa-index build"),
  );

  // The whole point: the prose is free to change.
  ok(
    "and rewording the prose changes nothing a reader sees",
    trouble("no-index: no index has been built for this corpus", "search").said.includes(
      "girsa-index build",
    ),
  );

  check(
    "the same sentence, whatever was being done",
    trouble("no-sefer: no sefer here called bavli/berakhot", "read_page").said,
    trouble("no-sefer: no sefer here called anything at all", "search").said,
  );

  ok(
    "a poisoned lock says to reopen the window",
    trouble("poisoned: state is poisoned", "search").said.includes("מחדש"),
  );

  ok(
    "a shelf dragged inside itself says so",
    trouble("cycle: a shelf cannot be put inside itself", "general").said.includes("לתוך עצמו"),
  );

  // ── and the same, for the type that crosses to the other repository ───────
  //
  // `girsa_post::PostError` sat under FAMILIES with the note "the refusals this
  // codebase does not own", matched by four regexes that Ksav's
  // `diagnostics.ts` carried character for character. It is not somebody
  // else's: it is the shared crate's, which both applications compile. Two
  // repositories keying on the English words of a `Display` impl in a third,
  // in the crate that exists precisely so they need not agree in prose.
  //
  // `girsa-app`'s `the_rules_this_repository_wrote_down.rs` fails if
  // `PostError::CODES` gains a name `CODED` has no line for.
  ok(
    "the post's refusals are read by their code too",
    trouble("post-refused: ksav refused it: 413 body too large", "send_to_ksav").said.includes("נדחתה"),
  );
  ok(
    "and rewording *that* prose changes nothing either",
    trouble("post-refused: the pen said no", "send_to_ksav").said.includes("נדחתה"),
  );
  // `PostError::Io` and `::Json` are deliberately uncoded: what a reader needs
  // — permission against not-found — is in the operating system's own words and
  // nowhere else, so they still go through FAMILIES, where matching somebody
  // else's prose is honest.
  ok(
    "an io error forwarded by the post still says which io error",
    trouble("The system cannot find the file specified. (os error 2)", "send_to_ksav").said.includes(
      "אינו נמצא",
    ),
  );

  // ── and the search engine's own refusals ──────────────────────────────────
  //
  // *"The index folds final letters, so `ך` in `מלך` can never match — write
  // `כ`."* The engine declines carefully and says what to type instead, and
  // every one of those arrived here as a sentence with no name on it — so it
  // fell through to *the action failed*, with the advice on a hover, in
  // English. Each has a name now (`girsa_search::refusal::Why::name`), and the
  // list is read off the Rust rather than typed again here, so that the next
  // refusal the engine learns to make is a red line in this file until the
  // window has a sentence for it.
  const engine = readFileSync(path.join(ROOT, "crates", "girsa-search", "src", "refusal.rs"), "utf8");
  const named = [...engine.matchAll(/^\s+Self::\w+ => "([a-z-]+)",$/gmu)].map((m) => m[1]);
  ok("the engine's refusals are named, and the names were found", named.length >= 15, `${named.length}`);
  const nobodyKnows = trouble("something nobody has ever seen before", "general").said;
  const said = new Map();
  for (const name of named) {
    const t = trouble(`${name}: whatever the engine said about it`, "general");
    check(`${name} is read by its name`, codeOf(t.detail), name);
    ok(`${name} has a sentence of its own, and it is not *the action failed*`, t.said !== nobodyKnows);
    ok(`${name} says what to do, so nothing is left to the hover`, !t.said.includes("{"));
    said.set(t.said, [...(said.get(t.said) ?? []), name]);
  }
  check(
    "and no two of them are told to the reader in the same words",
    [...said.values()].filter((names) => names.length > 1),
    [],
  );
  ok(
    "a pattern with a final letter in it is told which letter to write",
    trouble("pattern-has-final: the index folds final letters", "general").said.includes("כ"),
  );

  // A colon in somebody else's message is not a code.
  ok(
    "an operating-system message that happens to have a colon is not read as a code",
    trouble("open failed: The system cannot find the file specified. (os error 2)", "open_pdf")
      .said.includes("אינו נמצא"),
  );

  // The detail keeps the whole string, code and all — it goes on `title`, for
  // whoever is reading a log.
  ok(
    "the raw string survives with its code on it",
    trouble("no-shelf: there is no shelf here").detail.startsWith("no-shelf: "),
  );

  // ------------------------------------------- the corpus a reader points at
  //
  // Finding 19. With no corpus the window showed `Looked::said` and nothing
  // else — four lines of Latin file paths across a right-to-left window — and
  // it now offers a folder picker instead, which means a reader can pick the
  // wrong folder and has to be told which way is out.
  const WALL =
    "no-shelf: no shelf found. Looked in: C:\\Users\\x\\no-corpus-here, " +
    "C:\\Girsa\\target\\release\\corpus. Run girsa-fetch and girsa-import, or set GIRSA_CORPUS.";
  notOk("the wall of paths is not what a reader is shown", LATIN.test(trouble(WALL).said));
  ok("and every path of it survives on the hover", trouble(WALL).detail.includes("no-corpus-here"));

  // Two refusals, two sentences, and they must not be the same one: *there is
  // no shelf* is the state the window opened in, and *this folder will not do*
  // is an answer to something the reader just did. Collapsing them would send
  // somebody who picked their Downloads folder to a command line.
  const noShelf = trouble("no-shelf: there is no shelf here").said;
  const notCorpus = trouble("not-a-corpus: C:\\Users\\x\\Downloads has no works/index.jsonl in it").said;
  notOk("a folder with no seforim in it is not Latin either", LATIN.test(notCorpus));
  ok("and it is not the same sentence as having no shelf at all", notCorpus !== noShelf);

  // The name is also how the window knows *which screen to draw* — the folder
  // picker belongs on one of these two and not on the other.
  check("the code is readable on its own", codeOf(WALL), "no-shelf");
  check("both of them", codeOf("not-a-corpus: nothing here"), "not-a-corpus");
  check("and an uncoded error has none", codeOf("expected value at line 1 column 1"), undefined);
}
