// The classes this repository has already named, as executable prohibitions.
//
// # Why this file exists
//
// The 9 August three-repository report's finding is not a list of bugs. It is a
// habit, and it counted eighteen instances of it:
//
//   > the diagnosis is written down correctly and the sweep never runs
//
// A class named in prose, one member fixed, the siblings left standing. The
// prose here is not vague — `trouble.ts:190` says *"**Every** `textContent =
// String(e)` in this application goes through here"*, and sixteen sites did
// not. `the_rules_this_repository_wrote_down.rs:912` says *"a second markup
// writer here would pass a `contains` for years and produce documents that
// differ"*, and the second writer is in the other repository, guarded by *its
// own* one-producer sweep, each blind to the other's tree.
//
// Ksav invented the instrument — a prohibition sweep, in `runner.test.mjs` —
// and scoped it to two directories of one application. This is that instrument,
// repo-wide, in every language, and the rule for the future is the second half
// of it: **when a finding names a class, the commit adds the sweep.**
//
// # How a prohibition is written here
//
// Each one is a *class*, not an instance, and each carries the finding that
// produced it. Comments are stripped before matching, because every paragraph
// below that explains what the old arrangement was would otherwise trip the
// test that forbids it — and an exemption is always a **claim with a test
// attached**, never a name on a skip list: an exempt file that stops containing
// the thing it is exempt for turns this red too.

import { check, ok } from "./harness.mjs";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import os from "node:os";
import path from "node:path";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..", "..");

/** Directories that hold other people's code, or output. */
const SKIP = new Set([
  "target",
  "node_modules",
  ".git",
  "dist",
  ".tmp-test",
  "corpus",
  "index",
  "personal",
]);

/**
 * The directories under `root` that git ignores, as paths from `root`.
 *
 * `SKIP` is a list of names somebody thought of, and the directory that broke
 * this sweep was one nobody had: an agent session keeps its worktrees under
 * `.ink/`, each a whole second copy of this tree, and every exempt file was met
 * again under a path its exemption does not name. Git already knew — the tool
 * that makes the directory writes it into `.git/info/exclude` — so the question
 * *is this ours* is asked of the one program that has the answer, and the next
 * tool's directory is skipped without this file hearing about it.
 *
 * A tree that is not a checkout (a tarball, an unpacked release) has no answer
 * to give, and `SKIP` alone is what it had before.
 */
function ignored(root) {
  try {
    const listed = execFileSync(
      "git",
      ["ls-files", "--others", "--ignored", "--exclude-standard", "--directory", "-z"],
      { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] },
    );
    return new Set(
      listed
        .split("\0")
        .filter((entry) => entry.endsWith("/"))
        .map((entry) => entry.slice(0, -1)),
    );
  } catch {
    return new Set();
  }
}

/** Every source file under `root`, with comments stripped. */
function sources(root = ROOT) {
  const out = [];
  const notOurs = ignored(root);
  const walk = (dir) => {
    for (const name of readdirSync(dir)) {
      if (SKIP.has(name)) continue;
      const full = path.join(dir, name);
      if (statSync(full).isDirectory()) {
        if (notOurs.has(path.relative(root, full).replace(/\\/gu, "/"))) continue;
        walk(full);
        continue;
      }
      if (!/\.(ts|mjs|js|rs)$/u.test(name)) continue;
      // This file states each forbidden pattern as a literal in order to look
      // for it, which is the one exemption every prohibition sweep needs and
      // the only one any of them has.
      if (name === "prohibitions.test.mjs") continue;
      out.push([path.relative(root, full).replace(/\\/gu, "/"), strip(readFileSync(full, "utf8"))]);
    }
  };
  walk(root);
  return out;
}

/**
 * Comments out.
 *
 * A block comment must **begin its own line**. A greedy-from-anywhere strip
 * swallows everything between a `/*` that happens to sit inside a string and
 * the next `*​/` — which in the sibling repository silently deleted three
 * hundred lines of the file being swept, including the one instance the sweep
 * existed to find. A sweep that deletes the region it is sweeping reports
 * green.
 */
function strip(s) {
  return s
    .replace(/^[ \t]*\/\*[\s\S]*?\*\//gmu, "")
    .replace(/^\s*(\/\/|#).*$/gmu, "")
    .replace(/\s(\/\/|#)\s.*$/gmu, "");
}

const RULES = [
  {
    // §1 #16 — the class, stated at `trouble.ts:190`: **every `textContent =
    // String(e)` in this application goes through here.** Sixteen did not —
    // nine in `main.ts` and seven in `laneview.ts`, the latter routing a raw
    // string into a private method so the guard in `sources.test.mjs`, which
    // requires the `String(e)` and the assignment in one expression, could not
    // see them. They were in different functions.
    //
    // `main.ts:1214` was the failure path for *send to Ksav*, printing
    // `PostError`'s English into a Hebrew UI: the original bug that
    // `presence.ts` and `trouble.ts` both cite as their reason for existing.
    what: "no caught error reaches the window as its own string",
    where: /^app\/src\/.*\.ts$/u,
    contains: ["String(e)", "String(err)", "`${e}`"],
    allow: [
      // `raw()` is the one function whose job is to turn a caught value into
      // the developer's string, and it puts it on `title` and never in a
      // sentence.
      "app/src/trouble.ts",
    ],
  },
  {
    // The reader, 16 August, asking for a way to leave his place in a sefer —
    // and the machinery was all there. `markHere`, `api.bookmarks()`, a row in
    // the *yours* panel that already jumps to it. What was missing is that
    // `Pane.paint()` opened with `if (!mark.span) continue`, and a bookmark has
    // no span by definition (`MarkRow`: *"the characters it is on — absent for
    // a bookmark"*). So the one function that draws marks on a page skipped
    // every bookmark ever made, and putting your place down changed nothing you
    // could see.
    //
    // A sweep rather than an edit because the next mark kind with no span — a
    // note anchored to a whole se'if, a link the reader drew by hand — arrives
    // at this same line and is skipped the same way.
    what: "the mark painter does not skip a mark for having no span",
    where: /^app\/src\/pane\.ts$/u,
    contains: ["if (!mark.span) continue"],
    allow: [],
  },
  {
    // The reader, 16 August: *"this app has a habit of using close instead of
    // the ×, and that is bad."* Eight panels drew their own dismissal and six
    // spelled it as the word `סגור` on a `.tool` button — chain, links, search,
    // shelf, writing, lane, suspects, yours.
    //
    // A class, not eight instances, which is why it is here and not eight
    // edits: the ninth panel is the one that matters. `shut()` in `controls.ts`
    // is the one door, and it still carries `say("close")` as the accessible
    // name, because the word is right for a screen reader and wrong for a face.
    what: "no panel spells its close affordance as a word",
    where: /^app\/src\/.*\.ts$/u,
    contains: ['button(say("close")', 'textContent = say("close")'],
    allow: [],
  },
  {
    // §1 #9 — a prohibition Ksav wrote by name, in the file whose own header
    // says it has *"the same shape as `Ksav/ksav/app/test/run.mjs`, for the
    // same reason it has that shape"*. `.pathname` on a `file://` URL is still
    // percent-encoded, so a checkout under `C:\Users\Some One\` resolves to
    // `Some%20One` and the suite dies at import time.
    what: "nothing hand-rolls a path from import.meta.url",
    where: /\.(ts|mjs|js)$/u,
    contains: ["import.meta.url).pathname"],
    allow: [],
  },
  {
    // §1 #14 — `כסב` is kaf-samekh-bet, a letter-by-letter transliteration of
    // the Latin "Ksav" back into Hebrew. It is not a word; the application is
    // `כְּתָב`. `sources.test.mjs` already forbids it in `app/src`; this is the
    // same rule over the whole tree, because the six original sites were not
    // all in one directory and the seventh will not be either.
    what: "nothing spells the sibling application כסב",
    where: /\.(ts|mjs|rs)$/u,
    contains: ["כסב"],
    allow: [
      // The three that state the misspelling in order to forbid or explain it —
      // the same exemption this file takes for itself. `names.test.mjs` is the
      // one that argues what the word is; `sources.test.mjs` carries the
      // original `app/src` sweep, which stays because a directory-scoped sweep
      // says something a tree-wide one does not; `presence.test.mjs` records
      // the exact line that was on the first screen and asserts it is *not*
      // what a reader sees.
      "app/test/names.test.mjs",
      "app/test/sources.test.mjs",
      "app/test/presence.test.mjs",
    ],
  },
  {
    // Finding 11. The class: **the window never asks a question in somebody
    // else's box.** `window.prompt` renders as the webview's own modal,
    // captioned with the origin — `localhost:5174 says`, or `tauri.localhost
    // says` in a packaged build — with the browser's buttons, in the browser's
    // language, in an application whose whole argument is that a Hebrew reader
    // deserves furniture built for them. `confirm` and `alert` are the same
    // thing with fewer fields. `controls.ask` and `controls.confirmThat` are
    // the window's own, and this is what stops a fifth from appearing.
    what: "nothing asks the reader a question in a browser dialog",
    where: /^app\/src\/.*\.ts$/u,
    contains: ["window.prompt(", "window.confirm(", "window.alert("],
    allow: [],
  },
  {
    // §1 #15 — the class: **keying on another crate's English `Display`.**
    // `girsa_post::PostError` is the one error type that crosses the seam, and
    // both frontends matched its prose with four character-identical regexes.
    // It has `code()` now; the words after the colon are not API.
    what: "nothing matches girsa-post's English prose",
    where: /^app\/(src|test)\/.*\.(ts|mjs)$/u,
    contains: ["refused it", "is not running", "could not reach"],
    allow: [
      // The test corpus: real strings, as the crate produces them.
      "app/test/trouble.test.mjs",
      // A record of the exact line that was on the first screen, asserted to be
      // *absent* from the sentence — which is the opposite of keying on it.
      "app/test/presence.test.mjs",
      // The word table. `codePostNotRunning`'s English column reads
      // `{ksav} is not running`, which collides with `PostError`'s prose
      // because *not running* is what English calls a process that is not
      // running — and for no other reason. This file is the far end of the
      // fix: the refusal arrives as the **name** `post-not-running` and is
      // rendered here, which is the opposite of matching prose. There is no
      // regular expression in it and nothing here reads an error at all.
      "app/src/say.ts",
    ],
  },
  {
    // The writer rule's own class, one sweep wider, stated in
    // `the_rules_this_repository_wrote_down.rs:912`: **the writer both
    // applications compile is `girsa_ksav::to_ksav`; a second one here would
    // pass a `contains` for years and produce documents that differ.** That
    // sweep covers `*/src/*` in this repository. This one covers the rest of
    // the tree, including the examples and fixtures — `girsa-desk`'s test
    // fixture built `#מקור:("…")[]`, which is **not a Ksav command** and which
    // Typst cannot compile, and six green tests ran over it because `cited_in`
    // scans for the literal substring `מקור:`.
    what: "nothing but girsa-ksav writes Ksav markup",
    where: /\.rs$/u,
    // **Building** it, not asserting on it. `buffer.rs` and `refreshing.rs`
    // check that the writer's output contains `#ציטוט[` and
    // `#מראה_מקום(מקור:`, which is the right thing for a test to do and the
    // opposite of a second writer.
    //
    // What is forbidden is a `format!` or a literal that *constructs* a
    // command — including `#מקור:(`, which is not a Ksav command at all:
    // `מקור:` is a named argument of `#מראה_מקום`, and `girsa-desk`'s document
    // fixture wrote something Ksav cannot emit and Typst cannot compile. Six
    // green tests ran over it, because `cited_in` scans for the literal
    // substring `מקור:` and found one — in the crate whose thesis is *no
    // second markup writer*.
    match: /format!\("#[֐-׿]|"#מקור:\(|"#ציטוט\[\{/u,
    allow: [],
  },
  {
    // §6 — the class: **a caller that wants where the words are does not want
    // the words.** `girsa_hebrew::tokenize` allocates a `String` per word and
    // hands back a `Vec` of them; four callers in this crate filtered that
    // `Vec` down to `(start, end)` pairs and dropped every string. A hit can be
    // an oversized segment — the largest in the corpus is 1,275,307 characters
    // — and marking runs once per row of a result page, per keystroke.
    //
    // `girsa_hebrew::for_each_token` walks the same words out of one reused
    // buffer. The rule is scoped to `girsa-search`, where the volume is, and the
    // exemption is the one caller that genuinely needs the strings.
    what: "girsa-search marks spans by walking, not by collecting words",
    where: /^crates\/girsa-search\/src\/.*\.rs$/u,
    contains: ["girsa_hebrew::tokenize("],
    allow: [
      // Tantivy's `Token` owns a `String`. This is the one place the words
      // themselves are the product — they go into the index.
      "crates/girsa-search/src/tokenizer.rs",
    ],
  },
];

/** Does this file break the rule? */
function breaks(rule, body) {
  if (rule.match) return rule.match.test(body);
  return rule.contains.some((fragment) => body.includes(fragment));
}

/**
 * A checkout with a directory in it that git was told is not part of it.
 *
 * Made in the temporary directory rather than found here, because this
 * repository only proves the arrangement it happens to be in: the sweep was
 * green for months in every checkout that had no such directory.
 */
function aCheckoutWithSomebodyElsesTreeInIt() {
  const root = mkdtempSync(path.join(os.tmpdir(), "girsa-sweep-"));
  try {
    execFileSync("git", ["init", "--quiet", root], { stdio: "ignore" });
  } catch {
    rmSync(root, { recursive: true, force: true });
    return null;
  }
  const put = (file, body) => {
    mkdirSync(path.dirname(path.join(root, file)), { recursive: true });
    writeFileSync(path.join(root, file), body);
  };
  put("app/src/ours.ts", "export const ours = 1;\n");
  put(".elsewhere/worktrees/one/app/src/theirs.ts", "export const theirs = 1;\n");
  put("kept/app/src/untracked.ts", "export const untracked = 1;\n");
  // Where a tool that makes such a directory writes it: the checkout's own
  // exclude file, which is not committed and so is in nobody's `.gitignore`.
  put(".git/info/exclude", "/.elsewhere/\n");
  return root;
}

export async function run() {
  const checkout = aCheckoutWithSomebodyElsesTreeInIt();
  ok("git is here to be asked what it ignores", checkout !== null);
  if (checkout !== null) {
    check(
      "the sweep reads what git does not ignore, and a file nobody has added yet is in it",
      sources(checkout)
        .map(([f]) => f)
        .sort(),
      ["app/src/ours.ts", "kept/app/src/untracked.ts"],
    );
    rmSync(checkout, { recursive: true, force: true });
  }

  const files = sources();
  ok("the sweep found the repository", files.length > 100, `${files.length} files`);
  for (const ext of ["ts", "mjs", "rs"]) {
    ok(
      `…including its ${ext} files`,
      files.some(([f]) => f.endsWith(`.${ext}`)),
    );
  }

  for (const rule of RULES) {
    const looked = files.filter(([f]) => rule.where.test(f));
    ok(`${rule.what}: the sweep reached some files`, looked.length > 0, `${looked.length}`);

    const guilty = looked
      .filter(([f]) => !rule.allow.includes(f))
      .filter(([, s]) => breaks(rule, s))
      .map(([f]) => f);
    check(rule.what, guilty, []);

    // An exemption is a claim with a test attached. A file listed as the owner
    // of a rule and no longer containing what it owns is either a moved
    // authority nobody updated here, or a rule that has quietly stopped
    // matching anything at all — and the second is how a green sweep comes to
    // guard nothing.
    for (const owner of rule.allow) {
      const found = looked.find(([f]) => f === owner);
      ok(`…and ${owner} is in the sweep`, !!found);
      if (found) ok(`…and still owns "${rule.what}"`, breaks(rule, found[1]), owner);
    }
  }
}
