// The shape of the tree: what can be reached, and what a reader is told about.
//
//     node tools/shape.mjs              # the check
//     node tools/shape.mjs --self-test  # prove each rule goes red
//
// # Two claims nothing measured
//
// `README.md` says the tree is *"15 crates and 16 command-line binaries"*, and
// every number on that line is recounted by
// `the_numbers_in_the_readme_are_measurements`. What is **not** recounted is the
// sentence around them: that these crates are a tree with binaries at the
// leaves, and that a reader can find out what those binaries are.
//
// * **S1 — a crate nobody can reach is a crate nobody runs.** Every workspace
//   crate is either a binary's home or is depended on, transitively, by one.
//   A crate that is in the workspace, in the build, in the gate — and in no
//   binary — is dead weight that still costs a compile and a clippy pass, and
//   nothing said so.
// * **S2 — every binary is documented.** The other direction is already fenced:
//   `the_documentation_names_things_that_exist` reads every `-p … --bin …` the
//   docs say and demands the binary exists. The direction nobody checks is the
//   one where a binary is *added* and no page ever mentions it — which is how a
//   tool becomes folklore. `tools/shape-manifest.json` is the decision record
//   for the binaries that are deliberately not a reader's tool (a fixture a
//   test starts), and this file demands the two agree in both directions.
//
// # Why the manifest parse is careful
//
// A dependency is spelled two ways in this workspace — `girsa-corpus.workspace =
// true` and a plain `girsa-corpus = { path = … }` — and a parse that only
// understands the second reports `girsa-plain` as an orphan crate when it is a
// dependency of half the tree. That mistake was made once while measuring this by
// hand and is the reason the key pattern below takes the dotted form.

import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..");

/** Every page a reader is pointed at, at any depth, plus the two front doors. */
const PAGES = ["docs", ".", "app"];

const findings = [];

function say(id, ok, said) {
  findings.push({ id, ok, said });
  console.log(`${ok ? "✓" : "✗"} ${id} ${said}`);
}

/** The dependency names a manifest declares, dev-dependencies included. */
function dependencies(toml) {
  const names = new Set();
  let inside = false;
  for (const line of toml.split("\n")) {
    const trimmed = line.trim();
    if (trimmed.startsWith("[")) {
      inside = /^\[(workspace\.)?(dev-)?dependencies\]$/.test(trimmed);
      continue;
    }
    if (!inside || trimmed === "" || trimmed.startsWith("#")) continue;
    const key = trimmed.match(/^([A-Za-z0-9_-]+)\s*(?:\.workspace)?\s*=/);
    if (key) names.add(key[1]);
  }
  return names;
}

/** The binaries a manifest declares: `[[bin]]`, `src/main.rs`, `src/bin/*.rs`. */
function binariesOf(dir, toml, name) {
  const names = new Set();
  for (const block of toml.split("[[bin]]").slice(1)) {
    const named = /^\s*name\s*=\s*"([^"]+)"/m.exec(block);
    if (named) names.add(named[1]);
  }
  if (existsSync(path.join(dir, "src", "main.rs")) && name) names.add(name);
  const bin = path.join(dir, "src", "bin");
  if (existsSync(bin)) {
    for (const file of readdirSync(bin)) {
      if (file.endsWith(".rs")) names.add(file.replace(/\.rs$/, ""));
    }
  }
  return [...names];
}

/** Every workspace package: its crate name, its dependencies, its binaries. */
function packages() {
  const out = [];
  for (const where of ["crates", "app/src-tauri"]) {
    const base = path.join(ROOT, where);
    if (!existsSync(base)) continue;
    const dirs =
      where === "crates"
        ? readdirSync(base)
            .map((one) => path.join(base, one))
            .filter((dir) => existsSync(path.join(dir, "Cargo.toml")))
        : [base];
    for (const dir of dirs) {
      const toml = readFileSync(path.join(dir, "Cargo.toml"), "utf8");
      const name = /^name\s*=\s*"([^"]+)"/m.exec(toml)?.[1];
      out.push({
        name,
        dir,
        deps: new Set([...dependencies(toml)].filter((one) => one.startsWith("girsa-"))),
        bins: binariesOf(dir, toml, name),
      });
    }
  }
  return out;
}

/** Everything a crate is, transitively, on top of. */
function closure(start, all) {
  const seen = new Set();
  const stack = [start];
  while (stack.length > 0) {
    const one = stack.pop();
    for (const dep of all.get(one) ?? []) {
      if (dep === start || seen.has(dep)) continue;
      seen.add(dep);
      stack.push(dep);
    }
  }
  return seen;
}

function ruleReachable(all) {
  const graphs = new Map([...all].map(([name, one]) => [name, one.deps]));
  const reachable = new Set();
  for (const [name, one] of all) {
    if (one.bins.length === 0) continue;
    reachable.add(name);
    for (const dep of closure(name, graphs)) reachable.add(dep);
  }
  for (const name of all.keys()) {
    if (reachable.has(name)) continue;
    say(
      "S1",
      false,
      `${name} has no binary of its own and no binary depends on it, directly or\n` +
        `   transitively — it is built and linted and never run`,
    );
    return;
  }
  say("S1", true, `${all.size} crates, every one reached from a binary`);
}

function ruleDocumented(binaries, documented, declared) {
  const rows = new Map(declared.map((row) => [row.bin, row]));
  for (const one of binaries) {
    const text = `${one.crate} ${one.name}`;
    if (documented.includes(one.name)) continue;
    if (rows.has(one.name)) continue;
    say(
      "S2",
      false,
      `${one.name} (${one.crate}) is a binary, and no page in ${PAGES.join("/")}, README.md,\n` +
        `   CONTRIBUTING.md, HANDOFF.md or BUILDER.md names it — and\n` +
        `   tools/shape-manifest.json does not say why it is deliberately not a tool`,
    );
    return;
  }
  for (const row of declared) {
    if (!binaries.some((one) => one.name === row.bin)) {
      say(
        "S2",
        false,
        `tools/shape-manifest.json declares ${row.bin} as deliberately undocumented and\n` +
          `   there is no such binary any more — the row has rotted`,
      );
      return;
    }
    if (documented.includes(row.bin)) {
      say(
        "S2",
        false,
        `tools/shape-manifest.json says ${row.bin} is deliberately not a reader's tool, and\n` +
          `   the documentation names it — take the row out`,
      );
      return;
    }
  }
  say(
    "S2",
    true,
    `${binaries.length} binaries, ${declared.length} of them declared not-a-tool: ` +
      declared.map((row) => row.bin).join(", "),
  );
}

/**
 * Every page's text, in one string, so a bin name is one `includes`.
 *
 * `docs/` at any depth — the record split into subdirectories once and a walk
 * that stopped at the first one would have checked nothing there since — plus
 * the pages at the root, which are the ones a contributor opens first.
 */
function documentation() {
  const pages = [];
  const walk = (dir) => {
    if (!existsSync(dir)) return;
    for (const entry of readdirSync(dir)) {
      if (entry === "node_modules" || entry === "target" || entry === ".git" || entry === "dist") {
        continue;
      }
      const at = path.join(dir, entry);
      if (statSync(at).isDirectory()) walk(at);
      else if (entry.endsWith(".md")) pages.push(readFileSync(at, "utf8"));
    }
  };
  for (const where of PAGES) {
    const dir = path.join(ROOT, where);
    if (!existsSync(dir)) continue;
    // `docs/` is a tree of pages; the root and `app/` hold files rather than trees.
    if (where === "docs") {
      walk(dir);
      continue;
    }
    for (const entry of readdirSync(dir)) {
      if (entry.endsWith(".md")) pages.push(readFileSync(path.join(dir, entry), "utf8"));
    }
  }
  for (const one of ["spec.md"]) {
    const at = path.join(ROOT, one);
    if (existsSync(at)) pages.push(readFileSync(at, "utf8"));
  }
  return pages.join("\n");
}

function main(argv) {
  const manifest = JSON.parse(readFileSync(path.join(HERE, "shape-manifest.json"), "utf8"));
  const all = new Map(packages().map((one) => [one.name, one]));
  const binaries = [];
  for (const one of all.values()) {
    for (const name of one.bins) binaries.push({ crate: one.name, name });
  }

  if (argv.includes("--self-test")) return selfTest(all, manifest.bins);

  console.log(
    `\n── the shape — ${all.size} crates, ${binaries.length} binaries in ` +
      `${[...all.values()].filter((one) => one.bins.length > 0).length} crates\n`,
  );

  ruleReachable(all);
  ruleDocumented(binaries, documentation(), manifest.bins);

  const red = findings.filter((one) => !one.ok);
  if (red.length > 0) {
    console.log(`\n✗ ${red.length} of ${findings.length} rules are red\n`);
    return 1;
  }
  console.log(`\n✓ every crate is reached from a binary, and every binary is accounted for\n`);
  return 0;
}

function selfTest(all, declared) {
  const captured = [];
  const capture = (rule, ...args) => {
    const floor = findings.length;
    rule(...args);
    captured.push(findings.splice(floor));
  };

  const withOrphan = new Map(all);
  withOrphan.set("girsa-orphan", { name: "girsa-orphan", deps: new Set(), bins: [] });
  capture(ruleReachable, withOrphan);
  capture(ruleDocumented, [{ crate: "girsa-app", name: "a-bin-nobody-wrote-down" }], "", declared);
  capture(ruleDocumented, [], "", [{ bin: "a-step-that-only-says-it-ran", why: "rotten row" }]);
  capture(
    ruleDocumented,
    [
      { crate: "girsa-app", name: "a-step-that-only-says-it-ran" },
      { crate: "girsa-app", name: "girsa-shelf" },
    ],
    "girsa-shelf is documented",
    [...declared, { bin: "girsa-shelf", why: "a row that should not exist" }],
  );

  const stayed = captured.filter((said) => !said.some((one) => !one.ok)).length;
  if (stayed > 0) {
    console.log(`\n✗ ${stayed} of ${captured.length} rules stayed green when broken\n`);
    return 1;
  }
  console.log(`\n✓ the check fails on all ${captured.length} of its rules when they are broken\n`);
  return 0;
}

process.exit(main(process.argv.slice(2)));
