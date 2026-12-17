// What ships inside the installer, against what the notices say ships.
//
//     node tools/notices.mjs              # the check
//     node tools/notices.mjs --self-test  # prove each rule goes red
//
// # The claim, and the hole under it
//
// `THIRD-PARTY-NOTICES.md` opens by saying what it is for:
//
// > What is listed here is **bundled into the application**, not merely depended
// > on at build time: it is inside every installer the release workflow
// > publishes, and the Apache-2.0 licence requires its notice to accompany
// > redistribution.
//
// That is a legal statement with a build step behind it, and until this file
// nothing compared the two ends. A dependency added to `app/package.json` ships
// inside `app/dist` on the next `vite build`, lands in every installer, and the
// notices page never mentions it — and nothing anywhere would say so. The same
// is true the other way: a section describing something that was removed, or a
// licence path pointing at a file somebody deleted, reads as compliance and is
// not.
//
// # What is measured
//
// * **N1 — every bundled package has a notice.** The `dependencies` of
//   `app/package.json` are what `vite build` bundles; each one has to be named
//   in `THIRD-PARTY-NOTICES.md`, or be covered by a declared umbrella row in
//   `tools/notices-manifest.json` that names the section doing the covering.
//   `devDependencies` do not ship and are printed rather than demanded, which
//   is the difference the page itself draws.
// * **N2 — every licence file is named, and every named file exists.** Both
//   directions, over `licenses/` and over every `licenses/…` path the page
//   mentions.
// * **N3 — every section is about something on the shelf.** Each `##` heading
//   has to be a package, an umbrella, or a declared entry that is not a
//   package (the operating system's webview is not one and is not redistributed
//   — the page says so, and the row here says why).
// * **N4 — no corpus is committed.** The page says *"No corpus text is committed
//   or shipped."* A git checkout with `corpus/` in it is the one fact that
//   would make that sentence false, so it is measured rather than believed.
//
// # The dependency graph, and the flag that made it reachable
//
// The notices page also says *"No AGPL or GPL code is used anywhere in this
// project"*, and the population for that is the whole resolved dependency graph.
// Plain `cargo metadata --offline` does **not** resolve here: it resolves every
// target, including a Windows-only path that pulls `base64 0.21.7`, which is not
// in the cargo cache. `--filter-platform x86_64-unknown-linux-gnu` drops that
// path and resolves cleanly offline, so the rule runs instead of skipping.
//
// The limit that remains is a real one and is written in the row: one run
// measures one target. A crate that is only a dependency on macOS or Windows —
// `objc2`, `windows-sys`, a CoreFoundation binding — is not in the Linux
// population.
//
// So the platform is a parameter and not a constant: `--platform <triple>`
// measures that target's graph and says in the row which one it measured. CI
// runs it once per platform (`.github/workflows/ci.yml`, the `licences` job),
// and the three rows together are the claim. With no flag it measures the host's
// own target, which is what a person at a desk wants.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..");

/** Which target's dependency graph is being measured. */
function platform() {
  const at = process.argv.indexOf("--platform");
  if (at >= 0 && process.argv[at + 1]) return process.argv[at + 1];
  // The host's own triple, asked of the compiler rather than guessed: a fence
  // that assumes linux and runs on a Mac measures the wrong graph, quietly.
  try {
    const out = execFileSync("rustc", ["-vV"], {
      cwd: ROOT,
      stdio: ["ignore", "pipe", "ignore"],
    }).toString();
    const host = /^host: (.+)$/m.exec(out);
    if (host) return host[1].trim();
  } catch {
    // No compiler on PATH; fall through to the target this repository builds for.
  }
  return "x86_64-unknown-linux-gnu";
}

const PLATFORM = platform();
const NOTICES = path.join(ROOT, "THIRD-PARTY-NOTICES.md");
const LICENCES = path.join(ROOT, "licenses");
const PACKAGE = path.join(ROOT, "app", "package.json");

const findings = [];

function say(id, ok, said) {
  findings.push({ id, ok, said });
  console.log(`${ok ? "✓" : "✗"} ${id} ${said}`);
}

/**
 * The `##` sections of the notices page, by heading.
 *
 * Backticks come off: the page writes `## pdf.js (\`pdfjs-dist\`)`, and a heading
 * and a manifest row that disagree about a pair of backticks is a red that
 * sends a reader to look for a section which is right there.
 */
function sections(notices) {
  return [...notices.matchAll(/^##\s+(.+)$/gm)].map((m) =>
    m[1].replace(/`/g, "").trim(),
  );
}

/** Every `licenses/…` path the page mentions. */
function licencePaths(notices) {
  return [
    ...new Set(
      [...notices.matchAll(/licenses\/[A-Za-z0-9._-]+/g)].map((m) => m[0]),
    ),
  ];
}

/** Whether a package is named by a section or by the body of the page. */
function namedIn(notices, pkg) {
  const bare = pkg.replace(/^@[^/]+\//, "");
  return (
    notices.includes(pkg) ||
    notices.includes(`\`${pkg}\``) ||
    notices.includes(bare)
  );
}

// ---------------------------------------------------------------------------
// The rules
// ---------------------------------------------------------------------------

function ruleBundled(deps, notices, declared) {
  const covered = new Map(declared.map((row) => [row.package, row]));
  for (const pkg of deps) {
    if (namedIn(notices, pkg)) continue;
    if (covered.has(pkg)) continue;
    say(
      "N1",
      false,
      `${pkg} is in app/package.json's dependencies, so \`vite build\` bundles it into\n` +
        `   every installer — and THIRD-PARTY-NOTICES.md never names it,\n` +
        `   and tools/notices-manifest.json claims no section covers it`,
    );
    return;
  }
  for (const row of declared) {
    if (!deps.includes(row.package)) {
      say(
        "N1",
        false,
        `tools/notices-manifest.json covers ${row.package}, which is not a dependency of\n` +
          `   app/package.json any more — the row has rotted`,
      );
      return;
    }
    if (
      !sections(notices).some(
        (heading) => row.section && heading.includes(row.section),
      )
    ) {
      say(
        "N1",
        false,
        `tools/notices-manifest.json says ${row.package} is covered by a section named\n` +
          `   “${row.section}”, and THIRD-PARTY-NOTICES.md has no such section`,
      );
      return;
    }
  }
  say("N1", true, `${deps.length} bundled packages, every one accounted for`);
}

function ruleLicences(notices) {
  const named = licencePaths(notices);
  for (const one of named) {
    if (!existsSync(path.join(ROOT, one))) {
      say(
        "N2",
        false,
        `THIRD-PARTY-NOTICES.md points at ${one}, which is not in the tree`,
      );
      return;
    }
  }
  const have = existsSync(LICENCES)
    ? readdirSync(LICENCES)
        .filter((one) => one.endsWith(".txt"))
        .map((one) => `licenses/${one}`)
    : [];
  for (const one of have) {
    if (!named.includes(one)) {
      say(
        "N2",
        false,
        `${one} ships and no notice names it — a licence nobody is told about`,
      );
      return;
    }
  }
  if (have.length === 0) {
    say(
      "N2",
      false,
      "no licence files were found at all, so this rule measured nothing",
    );
    return;
  }
  say("N2", true, `${have.length} licence files, each named once and present`);
}

function ruleSections(notices, declared, deps) {
  const known = new Set([...deps, ...declared.map((row) => row.package)]);
  for (const heading of sections(notices)) {
    const covered = [...known].some(
      (pkg) =>
        heading.toLowerCase().includes(pkg.toLowerCase()) ||
        heading
          .toLowerCase()
          .includes(pkg.replace(/^@[^/]+\//, "").toLowerCase()),
    );
    if (covered) continue;
    const declaredHeading = declared.some(
      (row) => row.section && heading.includes(row.section),
    );
    if (declaredHeading) continue;
    say(
      "N3",
      false,
      `the notices carry a section “${heading}” that is about nothing on the shelf:\n` +
        `   no package by that name ships, and tools/notices-manifest.json declares no such\n` +
        `   entry. A section describing something nobody ships reads as compliance`,
    );
    return;
  }
  say(
    "N3",
    true,
    `${sections(notices).length} sections, every one about something that ships`,
  );
}

function ruleCorpus(tracked) {
  const corpus = tracked.filter((one) => one.startsWith("corpus/"));
  if (corpus.length > 0) {
    say(
      "N4",
      false,
      `${corpus.length} file(s) under corpus/ are committed — ${corpus[0]}\n` +
        `   and THIRD-PARTY-NOTICES.md says "No corpus text is committed or shipped"`,
    );
    return;
  }
  say("N4", true, `${tracked.length} files tracked, none of them corpus text`);
}

function ruleRust(metadata) {
  const copyleft = /(^|[^A-Za-z])(A?GPL|GPL-2\.0|GPL-3\.0|SSPL|CC-BY-SA)/i;
  for (const asked of [metadata].flat()) {
    const why =
      asked === null || asked === undefined
        ? { platform: PLATFORM, packages: null }
        : "packages" in asked
          ? { platform: asked.platform ?? PLATFORM, packages: asked.packages }
          : { platform: PLATFORM, packages: asked.packages };
    if (!why.packages) {
      say(
        "N5",
        false,
        `skipped for ${why.platform}: the resolved dependency graph was not read — ` +
          `\`cargo metadata\` cannot resolve it here, offline or on the wire. A skip is\n` +
          `   not a green: the notices page makes a claim about this target`,
      );
      continue;
    }
    const bad = why.packages.filter(
      (one) => one.license && copyleft.test(one.license),
    );
    if (bad.length > 0) {
      say(
        "N5",
        false,
        `${bad[0].name} ${bad[0].version} is ${bad[0].license} in the graph resolved for\n` +
          `   ${why.platform}, and the notices say no AGPL or GPL code is used anywhere in\n` +
          `   this project`,
      );
      continue;
    }
    say(
      "N5",
      true,
      // The scope is in the row on purpose: one row is one target's graph, so a
      // crate that only another platform pulls in is not in it. The gate asks for
      // all three, and the three rows together are the claim.
      `${why.packages.length} packages resolved for ${why.platform}, none copyleft`,
    );
  }
}

// ---------------------------------------------------------------------------

/** The graph as resolved for one target, offline first and on the wire second. */
function metadata(platform = PLATFORM) {
  // `--filter-platform` is load-bearing: resolving every target reaches paths
  // for operating systems this machine is not, and offline that needs crates
  // the cache does not have. One target at a time, and the row says which.
  const asks = [
    ["metadata", "--offline", "--filter-platform", platform, "--format-version", "1"],
    ["metadata", "--filter-platform", platform, "--format-version", "1"],
  ];
  for (const args of asks) {
    try {
      return JSON.parse(
        execFileSync("cargo", args, {
          cwd: ROOT,
          stdio: ["ignore", "pipe", "ignore"],
          maxBuffer: 64 * 1024 * 1024,
        }).toString(),
      );
    } catch {
      // Offline first, then the network: a cache miss is not a reason to skip.
    }
  }
  return null;
}

/** The targets the notices page makes its claim about. */
const PLATFORMS = ["x86_64-unknown-linux-gnu", "aarch64-apple-darwin", "x86_64-pc-windows-msvc"];

function tracked() {
  try {
    return execFileSync("git", ["ls-files"], {
      cwd: ROOT,
      stdio: ["ignore", "pipe", "ignore"],
    })
      .toString()
      .split("\n")
      .filter(Boolean);
  } catch {
    return [];
  }
}

function main(argv) {
  const manifest = JSON.parse(
    readFileSync(path.join(HERE, "notices-manifest.json"), "utf8"),
  );
  const notices = readFileSync(NOTICES, "utf8");
  const pkg = JSON.parse(readFileSync(PACKAGE, "utf8"));
  const deps = Object.keys(pkg.dependencies ?? {});

  if (argv.includes("--self-test"))
    return selfTest(notices, deps, manifest.sections);

  console.log(
    `\n── what ships — ${deps.length} bundled packages, ${Object.keys(pkg.devDependencies ?? {}).length} build-only\n` +
      `   build-only, and not redistributed: ${Object.keys(pkg.devDependencies ?? {}).join(", ")}\n`,
  );

  ruleBundled(deps, notices, manifest.sections);
  ruleLicences(notices);
  ruleSections(notices, manifest.sections, deps);
  ruleCorpus(tracked());
  // Every target the notices page makes its claim about, in one run: the header
  // of `THIRD-PARTY-NOTICES.md` says no AGPL or GPL code is used **anywhere**, and
  // a graph resolved for one platform is a third of that word.
  ruleRust(
    (argv.includes("--platform") ? [PLATFORM] : PLATFORMS).map((one) => ({
      platform: one,
      packages: metadata(one)?.packages ?? null,
    })),
  );

  const red = findings.filter((one) => !one.ok);
  if (red.length > 0) {
    console.log(`\n✗ ${red.length} of ${findings.length} rules are red\n`);
    return 1;
  }
  console.log(
    `\n✓ every bundled package has a notice, every notice has a file, no corpus is committed\n`,
  );
  return 0;
}

/**
 * Every rule, broken on purpose, and demanded to be red.
 *
 * The inputs are faked here rather than written to the tree: a self-test that
 * edits the notices page is a self-test that can corrupt the file it is
 * checking, which is how the tool becomes the defect.
 */
function selfTest(notices, deps, declared) {
  const before = findings.length;
  const captured = [];
  const capture = (rule, ...args) => {
    const floor = findings.length;
    rule(...args);
    captured.push(findings.splice(floor));
  };

  capture(ruleBundled, [...deps, "some-new-package"], notices, declared);
  capture(ruleBundled, deps, notices, [
    ...declared,
    { package: "@nowhere/gone", section: "Tauri, and the webviews it uses" },
  ]);
  capture(ruleBundled, deps, notices, [
    ...declared,
    { package: deps[0], section: "A section nobody wrote" },
  ]);
  capture(ruleLicences, `${notices}\nsee \`licenses/MIT-missing.txt\``);
  capture(ruleSections, `${notices}\n## Somebody's library\n`, declared, deps);
  capture(ruleCorpus, ["corpus/sefaria/merged.json", "README.md"]);
  capture(ruleRust, {
    packages: [
      { name: "some-agpl-thing", version: "1.0.0", license: "AGPL-3.0-only" },
    ],
  });

  const stayed = captured.filter((said) => !said.some((one) => !one.ok)).length;
  findings.splice(before);
  if (stayed > 0) {
    console.log(
      `\n✗ ${stayed} of ${captured.length} rules stayed green when broken\n`,
    );
    return 1;
  }
  console.log(
    `\n✓ the check fails on all ${captured.length} of its rules when they are broken\n`,
  );
  return 0;
}

process.exit(main(process.argv.slice(2)));
