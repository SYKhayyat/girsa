// The gate, as one command.
//
//     node tools/verify.mjs
//
// # Why this exists
//
// BUILDER.md rule 4 said *the four verify commands*, and then grew a fifth and a
// sixth for the Tauri shell — which `default-members` excludes — and then two
// more for the window, and then `npm run eyes`. Nine commands in three
// directories, each with its own flags, half of them below the fold of the rule
// that lists them.
//
// What happens to a nine-command gate is what happened here: on 13 August
// `cargo fmt -- --check` — **the fourth of the four**, named first in the rule,
// listed before any of the others — was found failing on eleven files across
// both trees. Some of them had been unformatted for weeks. Nobody had skipped it
// on purpose; it is simply the one that never fails when you are in a hurry, so
// it is the one that stops being run, and the gate silently became eight
// commands and then seven.
//
// This is the audit's first lesson wearing different clothes. *Nothing in this
// project has eyes* was about guards that read source instead of looking at a
// screen; this is a gate that exists in prose instead of in a program. A command
// listed in a gate that nobody runs is not in the gate.
//
// # What it is not
//
// It is not CI, and it does not try to be. CI checks out Ksav beside this
// repository to catch drift between what Girsa writes and what the pen asserts
// on, and that is not something a developer's machine should be doing on every
// change. This runs what a person is supposed to run before committing, in the
// order the rule already gives.
//
// `--from <n>` picks up at step n, which is for the one honest use: the fourth
// step failed, you fixed it, and rebuilding the world to get back there is three
// minutes you do not have to spend. There is deliberately no `--skip`.
//
// A resume says what it skipped, and names the one case where skipping is
// wrong: `cargo fmt` rewrites source, source line counts are numbers the README
// states, and step 2 is what re-measures them. See `whatAResumeSkips`.
//
// # Two lanes
//
// Steps 1–6 all invoke `cargo` against one workspace, one lockfile and one
// `target/`. They share the cargo lock and they **must** stay in the order
// below.
//
// Every step after the cargo lane shares nothing with them: `tsc`, `node test/run.mjs`,
// `node tools/check-coverage.mjs` and `node tools/eyes.mjs` are TypeScript and
// esbuild, they never read `target/`,
// they never take the cargo lock, and they do not need `app/dist`. Run after
// the cargo lane they were pure addition to the wall clock; run beside it they
// are free, because on a warm cache the cargo lane dominates by minutes.
//
// So the gate is two lanes that start together and are joined at the end, and
// **neither short-circuits the other**. That is the one behaviour change worth
// stating: a failing `cargo test` used to mean you never found out that `tsc`
// was also red. Both lanes run to their own first red and both reds are
// reported, so one pass through the gate tells you everything that is wrong.
//
// The cargo lane keeps the terminal — it is the long one and it is the one you
// watch. The window lane is captured and printed when the run joins, because
// two live streams into one terminal is a transcript nobody can read.

import { spawn } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..");

/**
 * The gate, in order, and this list is the only place it is written down.
 *
 * `lane` says which of the two a step belongs to and is the whole of what
 * makes them concurrent — `cargo` for everything that takes the cargo lock,
 * `window` for everything that does not. The numbering the reader sees, and
 * the numbering `--from` takes, is this array's and does not change.
 *
 * BUILDER.md rule 4 points here rather than repeating it, because a rule and a
 * runner that each list the commands are two lists to keep in step, and the one
 * nobody edits is the one that drifts. `the_rules_this_repository_wrote_down.rs`
 * holds that: rule 4 names this file and spells out no `cargo` line of its own.
 *
 * The order is not arbitrary. Compilation first, because everything after it is
 * noise if the tree does not build; the cheap lint before the slow browser; the
 * shell's two after the workspace's four, because they are the ones that catch
 * what `default-members` hides and running them first would report the
 * interop's problems before the library's.
 */
const GATE = [
  { lane: "cargo", at: ".", say: "build", run: ["cargo", "build", "--all-targets"] },
  { lane: "cargo", at: ".", say: "test", run: ["cargo", "test"] },
  {
    lane: "cargo",
    at: ".",
    say: "clippy",
    run: ["cargo", "clippy", "--all-targets", "--all-features", "--", "-D", "warnings"],
  },
  { lane: "cargo", at: ".", say: "fmt", run: ["cargo", "fmt", "--all", "--", "--check"] },
  // The shell. `default-members` excludes it because it cannot build before
  // `app/dist` exists, so the four above compile everything in this repository
  // except the lines that own all the interop.
  {
    lane: "cargo",
    at: "app/src-tauri",
    say: "shell clippy",
    run: ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
  },
  { lane: "cargo", at: "app/src-tauri", say: "shell fmt", run: ["cargo", "fmt", "--", "--check"] },
  // The window.
  // `node <tsc>` rather than `npx tsc`, which is not a preference.
  //
  // `npx` on Windows is `npx.cmd`, and a `.cmd` cannot be spawned without a
  // shell — `spawn("npx.cmd", …)` is `EINVAL`. So this step ran under
  // `shell: true`, and on the pinned Node that prints **DEP0190** on every run
  // of the gate: a deprecation warning about passing arguments to a shell,
  // eight lines above the first thing a person is here to read. A gate whose
  // output has noise in it is a gate whose output stops being read, which is
  // the argument this whole file was written for.
  //
  // `typescript` ships its entry point as JavaScript, so the interpreter this
  // runner is already running under can be told to run it. No shell, on any
  // platform, and nothing left for `shell: true` to be needed for.
  {
    lane: "window",
    at: "app",
    say: "types",
    run: ["node", "node_modules/typescript/bin/tsc", "--noEmit"],
  },
  { lane: "window", at: "app", say: "window tests", run: ["node", "test/run.mjs"] },
  // The coverage manifest, checked against the tree: every named test file
  // still exists, every pinning test still mentions what it pins, and the
  // uncovered and platform-gated rows are printed out loud — a green gate is
  // a gate that has said what it did not reach. The dynamic half — break each
  // guard, demand the test fail — is `node tools/mutation.mjs`, run by hand
  // because each mutation recompiles its crate. See docs/coverage.md.
  { lane: "window", at: ".", say: "coverage", run: ["node", "tools/check-coverage.mjs"] },
  // The command surface: the `#[tauri::command]` declarations, the
  // `generate_handler!` list that registers them, the `call<>` sites in
  // `api.ts`, and the browser shim's `case "…"` labels — four lists of the same
  // 138 names, kept in step until now by whoever last renamed something. Its
  // own self-test runs as the next step, because a check whose failure has
  // never been observed is a check nobody knows works.
  { lane: "window", at: ".", say: "commands", run: ["node", "tools/commands.mjs"] },
  {
    lane: "window",
    at: ".",
    say: "commands self-test",
    run: ["node", "tools/commands.mjs", "--self-test"],
  },
  // The mutation tool's restore path (#78). It only runs when a run has already
  // been interrupted, which makes it the least walked code in the tree and the
  // one whose failure mode is a source file holding a deliberately broken
  // guard. `--self-test` does the break-sweep-and-check in a scratch directory;
  // the dynamic half stays by hand because each mutation recompiles.
  {
    lane: "window",
    at: ".",
    say: "mutation self-test",
    run: ["node", "tools/mutation.mjs", "--self-test"],
  },
  // spec.md §14, measured instead of argued: which crates can open a socket and
  // which sentence sanctions each one, every Rust and TypeScript site that
  // reaches for the network, the window's `connect-src`, and every binary
  // started under `strace` with no `connect()` to another host.
  //
  // The runtime half is why this is a step and not a hand-run tool. Offline is
  // a promise about the program as it is installed, and nothing in this
  // repository measured it before: `newer.rs` argues at length that it is a
  // button and not a background check, and the argument is right, but an
  // argument is not a guard. Its own self-test runs beside it, for the same
  // reason the command check's does.
  { lane: "window", at: ".", say: "offline", run: ["node", "tools/offline.mjs"] },
  {
    lane: "window",
    at: ".",
    say: "offline self-test",
    run: ["node", "tools/offline.mjs", "--self-test"],
  },
  // The tree's shape: every crate reached from a binary, and every binary either
  // named by a page or declared as deliberately not a tool. The other direction
  // is a Rust test (`the_documentation_names_things_that_exist`); this is the
  // one nobody wrote down, where a binary is *added* and no page mentions it.
  { lane: "window", at: ".", say: "shape", run: ["node", "tools/shape.mjs"] },
  { lane: "window", at: ".", say: "shape self-test", run: ["node", "tools/shape.mjs", "--self-test"] },
  // What ships against what the notices say ships. `vite build` bundles every
  // dependency in `app/package.json` into every installer, and until this step
  // nothing compared that list with THIRD-PARTY-NOTICES.md in either direction.
  { lane: "window", at: ".", say: "notices", run: ["node", "tools/notices.mjs"] },
  {
    lane: "window",
    at: ".",
    say: "notices self-test",
    run: ["node", "tools/notices.mjs", "--self-test"],
  },
  // The number BUILDER.md W3 promises, measured rather than remembered (#73).
  //
  // It needs `corpus/`, which is generated and gitignored, so on a machine
  // without it this step prints what was last recorded in `docs/tools.md` and
  // says plainly that it did not measure. That is the honest half of a check
  // whose subject is not in the checkout — and it is the half that would have
  // caught a lexicon change moving the figure, which #69 was.
  { lane: "cargo", at: ".", say: "resolver", run: ["node", "tools/resolver.mjs"] },
  // The one thing in here that has ever seen a pixel.
  //
  // **Not a vacuous pass.** Eyes exits 0 when it finds no browser, which is
  // right for a tool run by hand and wrong inside the one gate whose job is to
  // end vacuous passes — a green gate on a machine where nothing was looked at
  // is the shape this file was written against. So the gate runs it with
  // `EYES_REQUIRED=1`: no browser is a red step whose own output says how to
  // fix it (install Edge, or point `EYES_BROWSER` at one), once, every run,
  // until it is fixed. CI sets the same variable.
  {
    lane: "window",
    at: "app",
    say: "eyes",
    run: ["node", "tools/eyes.mjs"],
    env: { EYES_REQUIRED: "1" },
  },
];

/** The banner one step prints above itself. */
function heading(step, i) {
  const label = `${i + 1}/${GATE.length} ${step.say}`;
  return (
    `\n── ${label} ${"─".repeat(Math.max(0, 60 - label.length))}\n` +
    `   ${step.at === "." ? "" : `${step.at}$ `}${step.run.join(" ")}\n\n`
  );
}

/**
 * Run one step.
 *
 * `live` gives the step the terminal; otherwise its output is collected and
 * handed back, for a caller that will print it when there is nobody else
 * writing to the screen.
 */
function step(one, i, live) {
  return new Promise((settle) => {
    if (live) process.stdout.write(heading(one, i));
    const [command, ...args] = one.run;
    const child = spawn(command, args, {
      cwd: path.join(ROOT, one.at),
      // A step may carry its own environment — the eyes step runs required,
      // which is a gate decision and not this file's default.
      env: { ...process.env, ...(one.env ?? {}) },
      stdio: live ? "inherit" : ["ignore", "pipe", "pipe"],
      // No `shell`, on any platform. It was here for one step — see the note on
      // `types` in `GATE` — and every command in that list is now an executable
      // `spawn` can find on its own.
    });
    let said = "";
    child.stdout?.on("data", (chunk) => {
      said += chunk;
    });
    child.stderr?.on("data", (chunk) => {
      said += chunk;
    });
    // A command that will not start at all — `npx` missing, say — is a red
    // step and not a crashed runner.
    child.on("error", (e) => settle({ ok: false, said: `${said}${e}\n` }));
    child.on("close", (code) => settle({ ok: code === 0, said }));
  });
}

/**
 * One lane, in order, to its own first red.
 *
 * The lane stops there — the steps after it are the same *this is noise if the
 * tree does not build* argument the order was written for. The **other** lane
 * carries on, which is the point of there being two.
 */
async function lane(which, from, live) {
  for (const [i, one] of GATE.entries()) {
    if (one.lane !== which || i + 1 < from) continue;
    const done = await step(one, i, live);
    if (!live) process.stdout.write(heading(one, i) + done.said);
    if (!done.ok) return { at: i, one };
  }
  return null;
}

/**
 * What `--from` was given, checked.
 *
 * `Number(argv[indexOf + 1]) || 1` was one expression and had two ways of
 * being quietly wrong. `--from nine` is `NaN`, falls to 1, and runs the whole
 * gate for somebody who asked for a resume — slow, and it lies about what it
 * did. `--from 99` selects no step at all, and the runner then printed
 * **`✓ the gate is green — -89 of 9`**: a pass with nothing run, which is the
 * one shape this repository refuses by name in BUILDER.md rule 7. A gate is
 * the last place to allow it.
 *
 * Returns the step number, or `null` when the reader has to be told.
 */
function resumeAt(argv) {
  const at = argv.indexOf("--from");
  if (at < 0) return 1;
  const n = Number(argv[at + 1]);
  if (!Number.isInteger(n) || n < 1 || n > GATE.length) {
    console.log(
      `\n✗ --from takes a step number from 1 to ${GATE.length}` +
        `\n  it was given: ${argv[at + 1] ?? "nothing"}` +
        `\n  what the steps are: node tools/verify.mjs --list\n`,
    );
    return null;
  }
  return n;
}

/**
 * What a resume does not re-run, said out loud.
 *
 * The honest use of `--from` is *step 4 failed, you fixed it, and rebuilding
 * the world to get back there is three minutes you do not have.* The trap is
 * that the commonest fix for step 4 is `cargo fmt`, which **rewrites source
 * files** — and the line counts of two of them are numbers `README.md` states
 * and step 2 re-measures. So the sequence that feels most like diligence
 * (`fmt` red → `cargo fmt` → `--from 4`) is exactly the one that skips the
 * check the fix just invalidated, and the README goes wrong in a green run.
 *
 * It has happened. It is a sentence in a handoff and in a session's notes,
 * which is prose, which is where this repository has learned not to keep
 * things. Printed by the runner it reaches the person who is about to do it.
 */
function whatAResumeSkips(from) {
  const skipped = GATE.slice(0, from - 1).map((one) => one.say);
  return (
    `\n── resuming at ${from}/${GATE.length}, so these did not run: ${skipped.join(", ")}\n` +
    `   if you ran \`cargo fmt\` to get here, run the whole gate instead — it moved\n` +
    `   line counts that README.md states and step 2 re-measures.\n`
  );
}

/**
 * Refuse to gate a tree that is not the tree.
 *
 * `node tools/mutation.mjs` breaks a guard on purpose and restores it; a run
 * that is killed leaves the guard broken and a ledger saying which one (#78).
 * A gate over that working tree answers a question nobody asked: it can be
 * green, because one deliberately broken guard is exactly what the suite was
 * written to miss everywhere except the one test the mutation is aimed at, and
 * it can be red for a reason that is not the reader's — the broken guard, in a
 * lane that has nothing to do with the change being gated. Two commits have
 * already shipped that way (#79).
 *
 * Either answer is wasted work, so this comes before step 1: say what is broken
 * and how to put it back.
 */
function inFlight() {
  const state = path.join(HERE, ".mutation-in-flight", "state.json");
  if (!existsSync(state)) return null;
  try {
    return JSON.parse(readFileSync(state, "utf8"));
  } catch {
    return ["(the ledger is unreadable — `node tools/mutation.mjs --restore` rebuilds nothing, so read it by hand)"];
  }
}

async function main(argv) {
  const from = resumeAt(argv);
  if (from === null) return 1;
  if (argv.includes("--list")) {
    GATE.forEach((one, i) =>
      console.log(`${i + 1}. [${one.lane}] ${one.say} — ${one.run.join(" ")}`),
    );
    return 0;
  }

  const broken = inFlight();
  if (broken) {
    console.log(
      "\n✗ the working tree has a mutation in flight — a guard is broken on purpose:\n" +
        broken.map((one) => `  · ${one}\n`).join("") +
        "\n  put it back first: node tools/mutation.mjs --restore\n" +
        "  (a gate over a deliberately broken guard is a gate over a tree that is not the tree)",
    );
    return 1;
  }

  if (from > 1) process.stdout.write(whatAResumeSkips(from));

  const began = Date.now();
  // Started together, joined here. The window lane is captured rather than
  // live; `lane` prints each of its steps as that step finishes, and by then
  // the cargo lane may be mid-compile — so the two are only ever interleaved
  // at step boundaries, never mid-line.
  const [cargo, window] = await Promise.all([
    lane("cargo", from, true),
    lane("window", from, false),
  ]);

  const red = [cargo, window].filter(Boolean);
  const took = Math.round((Date.now() - began) / 1000);
  if (red.length > 0) {
    // Every failure, not the first one. Two independent lanes have two
    // independent answers and reporting one of them sends the reader back
    // through the whole gate to find the other.
    for (const { at, one } of red) {
      console.log(
        `\n✗ ${one.say} — ${one.run.join(" ")}` +
          `\n  in ${one.at}` +
          `\n  fix it and pick up here: node tools/verify.mjs --from ${at + 1}`,
      );
    }
    // The earliest red, because that is the one whose `--from` re-runs the
    // rest of what has to be re-run.
    const first = Math.min(...red.map(({ at }) => at)) + 1;
    if (red.length > 1) {
      console.log(`\n  both lanes are red — from the top of them: --from ${first}`);
    }
    console.log(`\n  ${took}s\n`);
    return 1;
  }
  const ran = GATE.length - from + 1;
  console.log(`\n✓ the gate is green — ${ran} of ${GATE.length} in ${took}s\n`);
  return 0;
}

process.exit(await main(process.argv.slice(2)));
