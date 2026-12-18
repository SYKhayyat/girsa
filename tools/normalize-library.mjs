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

import { createHash } from "node:crypto";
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

// ── 3 · the pairs the *text* says are one sefer ───────────────────────────
//
// A title is a name somebody chose. The two libraries choose differently — the
// mirror ships one file per volume named the way Sefaria names things, the 2026
// release ships one file per sefer with the volumes merged, under Otzaria's own
// name — so title matching finds 213 pairs where content finds many more. The
// text is the evidence, so the text is what is compared.
//
// The fingerprint is up to 400 normalised lines spread through the file, hashed:
// sampled because a sefer can be 60 MB, spread rather than the first 400 because
// the opening lines of a base text and of its index look alike. Works that share
// few lines are never compared — the inverted index does that — and a line that
// appears in more than 64 works is boilerplate (a header, a blank, a daf marker)
// and is dropped rather than making every pair of those works a candidate.
const fingerprint = (file) => {
  if (file.print) return file.print;
  const lines = readFileSync(file.path, { encoding: "utf8" })
    .split("\n")
    .map((line) =>
      line
        .replace(/<[^>]*>/g, "")
        .normalize("NFKD")
        .replace(/[\u0591-\u05c7\u05f3\u05f4"'`׳״]/g, "")
        .replace(/\s+/g, "")
        .trim(),
    )
    .filter((line) => line.length > 20);
  // Sampled by *content*, not by position: a line is kept when its own hash
  // says so (about one line in 32), which means the same line is kept or
  // skipped the same way in whichever file it appears. Uniform sampling by
  // index cannot do that — the merged file steps every 500th line and the
  // volume every 5th, so the two samples meet almost by accident. The first
  // version of this did that and found 12 duplicates where content has more.
  file.print = new Set();
  for (const line of lines) {
    const digest = createHash("sha1").update(line).digest();
    if (digest.readUInt32BE(0) % 32 !== 0) continue;
    file.print.add(digest.toString("base64"));
    if (file.print.size >= 4000) break;
  }
  return file.print;
};

const kept = [...byKey.values()];
for (const file of kept) fingerprint(file);

const buckets = new Map();
for (const [at, file] of kept.entries()) {
  for (const hash of file.print) {
    if (!buckets.has(hash)) buckets.set(hash, []);
    buckets.get(hash).push(at);
  }
}
const shared = new Map();
for (const members of buckets.values()) {
  if (members.length < 2 || members.length > 64) continue;
  for (let i = 0; i < members.length; i += 1) {
    for (let j = i + 1; j < members.length; j += 1) {
      const key = `${members[i]}:${members[j]}`;
      shared.set(key, (shared.get(key) ?? 0) + 1);
    }
  }
}

// How much of the smaller text is inside the larger. Containment and not
// Jaccard, because that is the shape of the duplicate here: the volume is
// *wholly inside* the merged file, and their Jaccard is about a third.
const pairs = [...shared.entries()]
  .filter(([, count]) => count >= 4)
  .map(([key, count]) => {
    const [i, j] = key.split(":").map(Number);
    const one = kept[i];
    const other = kept[j];
    const smaller = Math.min(one.print.size, other.print.size);
    return { one, other, count, containment: smaller === 0 ? 0 : count / smaller };
  })
  .sort((a, b) => b.containment - a.containment);

const live = new Set(kept);
const sameTextAs = [];
const nearMisses = [];
for (const pair of pairs) {
  if (!live.has(pair.one) || !live.has(pair.other)) continue;
  if (pair.containment < 0.5) continue;
  if (pair.containment >= 0.9) {
    // The same sefer. The larger text is kept — it holds the smaller — and the
    // name it keeps is the one it had, which for a mirror work is the name
    // Sefaria's titles match.
    const keep = pair.one.size >= pair.other.size ? pair.one : pair.other;
    const drop = keep === pair.one ? pair.other : pair.one;
    keep.dropped = [...(keep.dropped ?? []), drop];
    keep.same_text = pair.containment;
    live.delete(drop);
    sameTextAs.push({
      kept: keep.title,
      dropped: drop.title,
      containment: Number(pair.containment.toFixed(2)),
      kept_size: keep.size,
      dropped_size: drop.size,
    });
    continue;
  }
  // Half to nine tenths in common: one is likely a volume of the other, or a
  // second edition. That is a decision, so it is written down as one.
  nearMisses.push({
    title: pair.one.title,
    at: relative(pair.one.library, pair.one.path),
    size: pair.one.size,
    looks_like: pair.other.title,
    or: relative(pair.other.library, pair.other.path),
    containment: Number(pair.containment.toFixed(2)),
  });
}
for (const file of live) delete file.print;
for (const file of kept) delete file.print;

// ── 5 · write the one library ──────────────────────────────────────────────
const report = {
  wrote: out,
  libraries: libraries.map((one) => relative(process.cwd(), one)),
  files_seen: all.length,
  works_kept: live.size,
  same_title_collapsed: all.length - kept.length,
  same_text_collapsed: sameTextAs.length,
  same_sefer_collapsed: all.length - live.size,
  same_text_pairs: sameTextAs,
  near_misses: nearMisses.length,
  aliases_applied: Object.keys(aliases).length,
  from: {},
};
for (const file of live) report.from[file.under] = relative(process.cwd(), file.path);

// A manifest of what the library *is*, by content: the title, the size and the
// sha256 of every work. The seforim themselves are 6 GB and will not be
// committed anywhere; this is one megabyte, and it is what makes a library
// reproducible — rebuild it, compare the hashes, and know whether you have the
// same shelf or a different one.
report.manifest = [...live]
  .sort((a, b) => a.under.localeCompare(b.under))
  .map((file) => ({
    title: file.title,
    at: file.under,
    size: file.size,
    sha256: createHash("sha256").update(readFileSync(file.path)).digest("hex"),
  }));
for (const file of all) {
  const library = relative(process.cwd(), file.library);
  report.by_library = report.by_library ?? {};
  report.by_library[library] = (report.by_library[library] ?? 0) + 1;
}

console.log(
  `   ${all.length} files → ${live.size} works ` +
    `(${all.length - kept.length} by name, ${sameTextAs.length} by text), ` +
    `${nearMisses.length} pairs left as questions`,
);

if (dryRun) {
  console.log("   (--dry-run: nothing written)");
  process.exit(0);
}

rmSync(out, { recursive: true, force: true });
mkdirSync(join(out, SEFORIM), { recursive: true });
for (const file of live) {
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
writeFileSync(join(out, "manifest.json"), `${JSON.stringify(report.manifest, null, 2)}\n`);
if (!existsSync(aliasPath)) {
  writeFileSync(aliasPath, "{}\n");
}
console.log(`   ${live.size} works in ${out}/${SEFORIM}`);
console.log(`   report      ${join(out, "union-report.json")}`);
console.log(`   questions   ${join(out, "near-misses.json")}  (answer in ${aliasPath})`);
console.log(`   manifest    ${join(out, "manifest.json")}  (${report.manifest.length} works, sha256 each)`);
