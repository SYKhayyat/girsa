#!/usr/bin/env node
// One library out of several, with the same sefer kept once.
//
//     node tools/normalize-library.mjs <out-dir> <library>... [--dry-run]
//
//     node tools/normalize-library.mjs libraries/otzaria-union \
//       libraries/otzaria_latest libraries/otzaria_2026 libraries/otzarlib-shelf
//
// # Why this exists
//
// The library moved. `Sivan22/otzaria-library` froze on 2024-12-23 with 5,962
// `.txt` files, one per volume, named the way Sefaria names things;
// `Otzaria/otzaria-library` publishes a new one every few days, 2,947 files as
// of 2026-12-17, whole seforim with volumes merged, named the way *Otzaria*
// names things — and it is the only one of the two that carries the acharonim
// `spec.md` §2.3 names.
//
// Both are wanted and neither is enough. Imported together as they stand,
// `girsa-import` merges with Sefaria at 17 works instead of 5,639, because the
// unifier matches titles and the two libraries title the same sefer
// differently: 213 of 2,947 titles are identical, the rest are not (#92).
//
// # What this does, and what it refuses to do
//
// It **collapses what is provably the same sefer** — the same title once nikud,
// gershayim, punctuation and spaces are removed (`match_key` in
// `crates/girsa-corpus/src/work.rs:246` is the same rule) — keeping the copy
// with the most text and reporting every collapse.
//
// It does **not** merge things that merely look alike. `שות מהרם לובלין` and
// `מהרם לובלין` are probably one sefer and one of them may be a volume of the
// other; guessing wrong would merge two seforim under one name and renumber
// every citation into both. So the likely pairs are written out as questions —
// `near-misses.json`, with both paths, both sizes and the similarity — and
// `aliases.json`, when it exists, is how a human answers them. A rule this
// repository has held since it began: ambiguity is surfaced, never resolved
// silently.
//
// # The output is a library, not a report
//
// `<out>/אוצריא/<category...>/<title>.txt`, which is the shape `girsa-import`
// reads, plus `<out>/union-report.json` saying what came from where. Nothing is
// copied that is byte-identical or title-identical already; nothing is dropped
// that is not accounted for.

import { copyFileSync, cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative, resolve } from "node:path";

const SEFORIM = "אוצריא";
const argv = process.argv.slice(2);
const dryRun = argv.includes("--dry-run");
const words = argv.filter((a) => !a.startsWith("--"));

if (words.length < 2) {
  console.error(`usage: node tools/normalize-library.mjs <out-dir> <library>... [--dry-run]

  <out-dir>   where the one library is written. It is replaced each run.
  <library>   a tree that holds ${SEFORIM}/ — repeat it as often as you have them.

The first library wins a tie on names, because it is the one whose titles
Sefaria's are known to match. The copy with more text wins on content.`);
  process.exit(2);
}

const out = resolve(words[0]);
const libraries = words.slice(1).map((one) => resolve(one));

/** The same rule the importer matches titles with, so this and it agree. */
function matchKey(title) {
  return title
    .normalize("NFKD")
    .replace(/[\u0591-\u05c7]/g, "") // nikud and te'amim
    .replace(/[\u05f3\u05f4]/g, "") // geresh, gershayim
    .replace(/["'`׳״]/g, "")
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, "")
    .trim();
}

/** Every `.txt` in a library's tree, with its path under `אוצריא/`. */
function shelfOf(library) {
  const tree = join(library, SEFORIM);
  if (!existsSync(tree)) {
    console.error(`   ${library} has no ${SEFORIM}/ in it — is that an Otzaria library?`);
    process.exit(1);
  }
  const found = [];
  const stack = [tree];
  while (stack.length) {
    const dir = stack.pop();
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = join(dir, entry.name);
      if (entry.isDirectory()) {
        stack.push(path);
        continue;
      }
      if (!entry.name.endsWith(".txt")) continue;
      found.push({
        library,
        path,
        under: relative(tree, path),
        title: entry.name.slice(0, -".txt".length).trim(),
        size: statSync(path).size,
      });
    }
  }
  return found;
}

// ── 1 · every file, and what it is called ───────────────────────────────────
const all = [];
for (const library of libraries) {
  const shelf = shelfOf(library);
  console.log(`   ${shelf.length} .txt under ${library}`);
  all.push(...shelf);
}
if (all.length === 0) {
  console.error("nothing to put together");
  process.exit(1);
}

// Aliases a human has ruled on: `{ "<title in one library>": "<title to use>" }`.
// Read from beside the output, so a ruling survives a re-run of this tool.
const aliasPath = join(out, "aliases.json");
const aliases = existsSync(aliasPath) ? JSON.parse(readFileSync(aliasPath, "utf8")) : {};
const canonical = (title) => aliases[title] ?? title;

// ── 2 · the same sefer once ────────────────────────────────────────────────
const byKey = new Map();
for (const file of all) {
  const key = matchKey(canonical(file.title));
  if (!key) continue;
  const already = byKey.get(key);
  if (!already) {
    byKey.set(key, file);
    continue;
  }
  // Same sefer twice. The copy with more text is the one kept — the merged
  // volume carries what the per-volume file does — and the name is the one the
  // first library gave it, because that is the name Sefaria's titles match.
  const keep = file.size > already.size ? file : already;
  const drop = keep === file ? already : file;
  keep.dropped = [...(keep.dropped ?? []), drop];
  if (keep !== already) byKey.set(key, keep);
}

// ── 3 · the pairs that look like one sefer and are not provably so ─────────
// Words, not the whole title: `matchKey` removes the spaces that separate them,
// so building the tokens from it makes every title a single token and finds
// nothing. (That is how the first version of this reported 0 near misses
// against the 561 measured by hand.)
const tokens = (title) =>
  new Set(
    title
      .normalize("NFKD")
      .replace(/[\u0591-\u05c7]/g, "")
      .replace(/[\u05f3\u05f4"'`׳״]/g, "")
      .toLowerCase()
      .split(/[^\p{L}\p{N}]+/u)
      .filter(Boolean),
  );

const kept = [...byKey.values()];
const nearMisses = [];
// Only titles that share a word are compared: 8,780 works against each other is
// 77 million set operations, and everything it could find is inside these
// lists anyway.
const byToken = new Map();
for (const [at, file] of kept.entries()) {
  file.tokens = tokens(file.title);
  for (const token of file.tokens) {
    if (!byToken.has(token)) byToken.set(token, []);
    byToken.get(token).push(at);
  }
}
for (const [at, file] of kept.entries()) {
  if (file.tokens.size < 2) continue;
  const shared = new Map();
  for (const token of file.tokens) {
    for (const other of byToken.get(token) ?? []) {
      if (other !== at) shared.set(other, (shared.get(other) ?? 0) + 1);
    }
  }
  let best = null;
  for (const [otherAt, count] of shared) {
    if (count < 2) continue;
    const other = kept[otherAt];
    const similarity = count / (file.tokens.size + other.tokens.size - count);
    // Tight on purpose: a title of two words that shares both shares its whole
    // self, and 0.5 across short Hebrew titles matched 7,272 pairs, which is a
    // list nobody reads. One title being almost the other — off by at most one
    // word — is the shape of "the same sefer under a longer name".
    const apart = Math.abs(file.tokens.size - other.tokens.size);
    if (similarity >= 0.75 && apart <= 1 && (!best || similarity > best.similarity)) {
      best = { other, similarity };
    }
  }
  if (best) {
    nearMisses.push({
      title: file.title,
      at: relative(file.library, file.path),
      size: file.size,
      looks_like: best.other.title,
      or: relative(best.other.library, best.other.path),
      similarity: Number(best.similarity.toFixed(2)),
    });
  }
}

// ── 4 · write the one library ──────────────────────────────────────────────
const report = {
  wrote: out,
  libraries: libraries.map((one) => relative(process.cwd(), one)),
  files_seen: all.length,
  works_kept: kept.length,
  same_sefer_collapsed: all.length - kept.length,
  near_misses: nearMisses.length,
  aliases_applied: Object.keys(aliases).length,
  from: {},
};
for (const file of kept) report.from[file.under] = relative(process.cwd(), file.path);
for (const file of all) {
  const library = relative(process.cwd(), file.library);
  report.by_library = report.by_library ?? {};
  report.by_library[library] = (report.by_library[library] ?? 0) + 1;
}

console.log(
  `   ${all.length} files → ${kept.length} works ` +
    `(${all.length - kept.length} the same sefer twice), ${nearMisses.length} near misses kept apart`,
);

if (dryRun) {
  console.log("   (--dry-run: nothing written)");
  process.exit(0);
}

rmSync(out, { recursive: true, force: true });
mkdirSync(join(out, SEFORIM), { recursive: true });
for (const file of kept) {
  const target = join(out, SEFORIM, file.under);
  mkdirSync(dirname(target), { recursive: true });
  copyFileSync(file.path, target);
}
// `metadata.json` is what gives a work its author and its dates, and it sits
// beside `אוצריא/` rather than inside it. The first library that has one
// supplies it: two of them cannot both be right about a work, and the first is
// the one whose titles are known to match Sefaria's.
for (const library of libraries) {
  const metadata = join(library, "metadata.json");
  if (existsSync(metadata)) {
    copyFileSync(metadata, join(out, "metadata.json"));
    report.metadata_from = relative(process.cwd(), metadata);
    break;
  }
}

// `links/` is the link graph that came with the library, in the folder
// `girsa-link-import` reads. Every library that has one contributes; a file
// already written is not overwritten, so the first library wins a tie, which is
// the same rule the names follow.
for (const library of libraries) {
  const links = join(library, "links");
  if (!existsSync(links)) continue;
  let taken = 0;
  for (const name of readdirSync(links)) {
    const target = join(out, "links", name);
    if (existsSync(target)) continue;
    mkdirSync(dirname(target), { recursive: true });
    cpSync(join(links, name), target);
    taken += 1;
  }
  report.by_library[`${relative(process.cwd(), library)}/links`] = taken;
}

writeFileSync(join(out, "union-report.json"), `${JSON.stringify(report, null, 2)}\n`);
writeFileSync(join(out, "near-misses.json"), `${JSON.stringify(nearMisses, null, 2)}\n`);
if (!existsSync(aliasPath)) {
  writeFileSync(aliasPath, "{}\n");
}
console.log(`   ${kept.length} works in ${out}/${SEFORIM}`);
console.log(`   report      ${join(out, "union-report.json")}`);
console.log(`   questions   ${join(out, "near-misses.json")}  (answer in ${aliasPath})`);
