# Where the seforim come from

**Girsa ships no seforim.** The installer is 7 MB; a full shelf is about 15 GB.
This page is where each part of that comes from, what it costs, and what its
terms are — because "download it yourself" without a *from where* is not an
instruction.

## The whole thing, in one command

```sh
node tools/build-a-shelf.mjs corpus --download-otzaria
```

Sefaria fetched, Otzaria's library downloaded and unpacked, both imported onto
permanent ids, the link graph built, the caches that read it backwards, which
seforim open beside which, and the search index. About two hours, mostly the
index, and **~15 GB** at the end.

Add `--otzarlib` to clone [OtzarLib](#otzarlib-and-the-tool-that-lays-it-out)
and lay it out as well — it prints that collection's terms when you pass it.
`--dry-run` prints every command and runs none of them. `--skip-search` stops
before the long step.

**Every step skips itself if it is done for the library that is there**, so an
interrupted run is resumed by running it again, and any step that fails ends
the run rather than leaving a shelf with a hole in the middle.

**A newer library is carried through by the same command.** The unpacked
library records which archive it came from (`otzaria_latest.done`), and each
long step records which library it was done for. When the archive on disk is
another one, it is unpacked beside the library and renamed into its place once
it is whole, and the five steps run again in order. The command does not go
looking for a newer archive: it fetches one only when neither an archive, its
record nor an unpacked library is there. So taking a newer one is removing
`otzaria_latest.zip`, `otzaria_latest.zip.done`, the unpacked `otzaria_latest`
and its `otzaria_latest.done` from the libraries folder, and running the
command again. The shelf itself is not touched by that and goes on being read.

A run that stops part of the way leaves a shelf between two libraries. The
seforim that were on it are still read, and the next run, or `--dry-run`, says
which step did not finish and which library each of the others was done for.
What a step that stopped had begun to write is part old and part new until the
step is run to its end.

```sh
node tools/build-a-shelf.mjs --help
```

The rest of this page is what that command is doing, source by source, for when
you want to do it yourself or when something goes wrong.

---

You do not need all of it. Sefaria alone is a working library. Each row below
adds to the shelf and none of them is required by another.

| | What it is | Size | Fetched for you? |
|---|---|---|---|
| [Sefaria](#1-sefaria) | Tanach, Shas, Mishnah, Rambam, Shulchan Arukh, and the commentary Sefaria has digitised | 3.4 GB | **yes** |
| [Otzaria's library](#2-otzarias-library) | ~6,600 `.txt` seforim, heavy on acharonim | 1.3 GB zipped | no |
| [Other `.txt` libraries](#3-other-txt-libraries) | anything else laid out the same way | varies | no |
| [Your own](#4-your-own) | your PDFs, your notes, your typing | — | n/a |

---

## 1. Sefaria

```sh
girsa-fetch corpus\sefaria
```

Reads `gs://sefaria-export` — Sefaria's own public export bucket — and takes the
Hebrew `merged.json` of every text, every schema, and the link CSVs. English and
the two `cltk-*` formats are skipped, which is most of what makes it 3.4 GB
rather than very much more. **Resumable**: interrupt it and run it again.

The schemas are the part that matters and the part nothing else has. Otzaria has
a line that *says* `סימן א`; Sefaria's schema knows what a siman **is** — how
many this sefer has, what is inside one, and at which level a commentary
attaches. That is why Sefaria is the spine and everything else fills in around
it.

**Terms:** Sefaria publishes per-text licences in the metadata, most commonly
CC-BY or public domain, and Girsa records what each text says about itself.
Sefaria's own terms are at <https://www.sefaria.org/terms>.

## 2. Otzaria's library

The big one, and the reason Girsa reads `.txt` trees at all.

**Download:** the newest `otzaria_latest.zip` in
<https://github.com/Otzaria/otzaria-library/releases> — 1.30 GB zipped as of
2026-12-17, and a new one daily. Unzip it anywhere; the folder you
point Girsa at is the one containing `אוצריא/` and `metadata.json`.

```sh
node tools/build-a-shelf.mjs corpus --download-otzaria   # 1.30 GB, then everything else
```

**The address is not written down here on purpose.** That repository's tags are
content-addressed (`library-links-50092592439-1-af8a84aad326`), so
`releases/download/latest/…` is a 404 there and the newest asset has to be asked
for through the releases API. `build-a-shelf.mjs` does that, prints the tag it
chose, and takes `--otzaria-repo` / `--otzaria-url` when you want a different
one.

> **The address used to be `Sivan22/otzaria-library`**, whose only release is
> 2024-12-23 and which has not been pushed to since 2025-02-01. That mirror
> holds 5,962 `.txt` files, one per volume, named the way Sefaria names things,
> with 7,041 entries in `metadata.json`; the maintained release holds 2,947
> files, whole seforim with the volumes merged, under Otzaria's own names,
> with 9,572 entries in `metadata.json` — and the acharonim `spec.md` §2.3 names
> are in **it**, not in the mirror. The two are not interchangeable: imported
> side by side they merge with Sefaria at 17 works against the mirror's 5,637,
> which is #92. `--union` builds one tree out of both, collapsing what is
> provably the same sefer by title and by text, and writing the pairs it will
> not decide to `near-misses.json`.

### The assets a release publishes

The maintained release is published **daily**; Girsa takes only `otzaria_latest.zip`
and checks it against the release's `otzaria_release_provenance.json` (sha256 and
size) before unpacking. Nothing checks for a newer release on a schedule —
spec §14 allows no background network request; take a newer one by hand as
described above.

| asset | size | what Girsa does with it |
|---|---|---|
| `otzaria_latest.zip` | ~1.30 GB | **taken** — the whole `.txt` tree, metadata and `links/` |
| `otzaria_release_provenance.json` | small | **read** — the sha256 and size the archive is held to |
| `otzaria_dicta_latest.zip` | ~170 MB | not taken — Dicta is already in the union's main archive; a separate copy would be a second import of the same seforim |
| `talmud_bavli_latest.tar.zst` | ~472 MB | not taken — Bavli is already in the main archive and in Sefaria |
| `lines_snapshot.db.zst` | ~870 MB | not taken — see below |

**Decision on `lines_snapshot.db.zst`: not an import path.** It is a pre-built
SQLite view (`schema v15`) produced by Otzaria's own app pipeline. `spec.md` §4.1
makes the `.txt` files the truth and everything faster a rebuildable cache;
taking the snapshot would add a second, opaque source of truth pinned to another
project's schema, while the text importer already assigns our segment ids,
redirects and links. The measured shelf was imported from the `.txt` files and
builds its own index; if import time ever becomes the bottleneck, reading the
snapshot as a *cache* (and still keeping `.txt` as truth) is the place to
start, not replacing the importer.

### Terms by source folder — do not silently absorb these

Otzaria's releases collect from several upstream projects with different terms.
Girsa records the library's edition and provenance but invents no licence for a
tree that states none, and this shelf is for private local reading only; the
repository ships none of the texts. The source-level flags are:

| source in Otzaria's tree | terms |
|---|---|
| `wikiJewishBooksToOtzaria` (33) | special permission only — **off-limits for redistribution** |
| `tashmaToOtzaria` (2) | all rights reserved — **off-limits for redistribution** |
| `ToratEmetToOtzaria` (92), `National-LibraryToOtzaria` (~540) | CC BY-NC-SA — personal shelf only, not for public distribution |
| `DictaToOtzaria` (1,118) | CC BY-SA |
| `pninimToOtzaria` | FDL 1.3 |
| `wikiSourceToOtzaria`, `Ben-YehudaToOtzaria`, `OraytaToOtzaria`, `OnYourWayToOtzaria` | usable under their upstream terms |
| Otzaria's own scripts, `metadata.json` and community edits | Personal Use License 1.0 — read as prior art; copy neither (spec §13 clean-room boundary) |

The union keeps each work's own edition and provenance in `versions.json`
(`Otzaria` from the maintained release or the 2024 mirror, `OtzarLib` from its
declaration) so one input is not stamped with another's terms; OtzarLib is
private-use only and carries no licence (see below). Any public distribution of
a built shelf must be checked against this table at the file level.

**The releases §2.3 is measured against (2026-12-18):**

| release | tag | published | archive sha256 | `metadata.json` |
|---|---|---|---|---|
| maintained | `library-links-50092592439-1-af8a84aad326` | 2026-12-17 | `0f4e0f516d2bdec6ce2dd98bdbe326401f0f94f8f1cb010e02f956242b1d60f9` | 9,572 entries |
| 2024 mirror | `latest` | 2024-12-23 | `2cb748c031f56ed2a04e5506d3589fb37746c3b60c39edc8d744e5f0b0aa77ce` | 7,041 entries |

With OtzarLib at commit `4cfc8ff2da3f7816213c0806b854a849fc757e6a`, those two
archives collapse from 9,040 files to 8,743 works and import as **9,324 works,
5,639 shared with Sefaria, 3,104 Otzaria-only, 581 Sefaria-only**.
`docs/shelf/shelf.lock.json` is the machine-readable record, and
`spec.md` §2.3's marked counts are held to it by a test.

It is the library behind the [Otzaria app](https://github.com/Otzaria/otzaria),
and the union shelf carries 3,104 seforim Sefaria has no text for at all — the
acharonim layer, which is disproportionately what you actually reach for at
11pm.

**Terms: it does not state any.** Neither the maintained release nor
`Sivan22/otzaria-library` has a `LICENSE` file, an SPDX licence, or terms in its
README. The Unlicense you may have
seen belongs to `Sivan22/otzaria`, the *application*, and does not travel to the
seforim. Girsa records the edition and where it came from, and **records no
licence**, because inventing one would be worse than leaving the question open.

> Girsa recognises this library without being told — by the `metadata.json`
> sitting beside its `אוצריא/`, which nothing else has. Every other tree
> declares itself; see below.

## 3. Other `.txt` libraries

`girsa-import` takes **as many libraries as you name**, in order:

```sh
girsa-import      corpus <otzaria> <another> <a-third>
girsa-link-import corpus <otzaria> <another> <a-third>
```

A title an earlier library supplied is not read again from a later one, and
Sefaria outranks all of them — so a second library adds what it alone has and
quietly declines to argue about the rest. Give both commands the same list in
the same order.

**A library is any directory holding an `אוצריא/` folder of `.txt` files.**
Inside it, Girsa reads two shapes, and picks per file by what the file carries:

- **headings** — `<h1>` the sefer, `<h2>` a perek or a daf, `<h3>` a siman;
- **an address written in words** at the head of a line —
  `שו"ת מהר"י בן לב חלק א סימן א` — which is how Bar-Ilan and DBS exports state
  their structure.

If a `links/` folder sits beside `אוצריא/` with `<sefer>_links.json` files in
it, those are imported too.

### Saying where it came from

Put a `library.json` at the root:

```json
{
  "edition": "OtzarLib",
  "provenance": "https://github.com/gwngdwl/seforim",
  "license": "CC-BY-4.0"
}
```

`edition` is required; the other two are not. **Leave `license` out when you do
not know it.** A blank is a thing a reader can act on and a confident wrong
licence is not — and a tree with no `library.json` at all simply has nothing
recorded for it, which is a perfectly good answer.

### OtzarLib, and the tool that lays it out

**OtzarLib** — <https://github.com/gwngdwl/seforim> — is ~130 files
including the whole Encyclopedia Talmudit with its footnote apparatus, Yabia
Omer, Minchas Yitzchak, Shevet HaLevi, Minchas Shlomo, the Rashba's teshuvos,
Piskei Ri"d, Ravyah, and the Brisker chiddushim. Most of it is in neither
library above.

> **That link is a mirror, and it is the one that exists.** The collection calls
> itself OtzarLib and its own README points at `YairDaniel123/OtzarLib`, which
> is a 404 — the upstream is gone, renamed or private. This repository recorded
> that dead URL as the provenance of 122 seforim for exactly as long as it took
> to run the clone and watch it fail, which is the argument for running a thing
> rather than reading it.

**Read its README before you do anything with it.** It states that parts of its
contents are subject to copyright and are *forbidden for public distribution,
copying or commercial use*, that the files are for private use only, and that
uploading them waives nothing. The repository carries no licence.

Girsa neither fetches it nor ships it, and nothing in Girsa will. Putting it on
your own shelf on your own machine is between you and the terms it came with;
this page tells you the terms exist rather than pretending they do not.

**Getting it is the easy half.** Its files sit under `ספרים/<its own
categories>/`, three are `.docx`, one is a byte-identical duplicate of its
neighbour under a slipped name, and nothing in it says where it came from. And
`girsa-import` shelves a sefer **in the folder it finds it in**, so a heap
imports as a heap.

So there is a tool, and it does the whole of that:

```sh
git clone --depth 1 https://github.com/gwngdwl/seforim.git otzarlib
node tools/lay-out-otzarlib.mjs otzarlib otzarlib-shelf --dry-run   # see the plan
node tools/lay-out-otzarlib.mjs otzarlib otzarlib-shelf             # write it

girsa-import      corpus <otzaria> otzarlib-shelf
girsa-link-import corpus <otzaria> otzarlib-shelf
```

It maps each sefer onto the categories Otzaria's library already uses — teshuvos
into `שות/{גאונים,ראשונים,אחרונים,מחברי זמננו}`, the Encyclopedia into
`ספרות עזר/אנציקלופדיות` beside שדי חמד, rishonim on masechtos into
`תלמוד בבלי/ראשונים`, commentaries on the Rambam into
`הלכה/משנה תורה/מפרשים` — converts the `.docx`, drops the duplicate, flattens
the `links/` sidecars, and writes a `library.json` with **no licence field**.

Two things about it worth knowing:

- **The mapping table at the top of the file is judgement, not mechanism.**
  Knowing that פסקי הרי"ד is a rishon on Shas and that מאמרי המשגיח is mussar
  rather than the "acharonim" drawer it arrived in cannot be derived from a
  filename. It is written down so it can be argued with and re-run, rather than
  living in somebody's shell history.
- **It never places a file it has no rule for.** Anything the table does not
  cover is listed, nothing is written for it, and the run exits non-zero. An
  unplaced sefer is a decision for a person; the one thing this must not do is
  make it quietly.

`--dry-run` prints exactly what it would write and touches nothing.

## 4. Your own

Not a download and not an onboarding step. Drop a PDF, a `.docx` or a `.txt`
into your personal root and it is a sefer on your shelf — citable, searchable,
and linkable to the sugya like anything else. See
[`your-own-layer.md`](record/your-own-layer.md).

---

## After the seforim: the steps that make them usable

Steps 1 and 2 above put text on the shelf. These are steps 3–6 of the six in
[`tools.md` § Building the shelf](tools.md#building-the-shelf) — **that list is
the one that owns the order and each command's flags**, and
`node tools/build-a-shelf.mjs <corpus>` performs all six with the downloads
included. What is here is not a second copy of it but what each step's *absence*
costs, because that is what this page is for: three of the four fail silently,
and a step that fails silently is a step you skip without knowing.

```sh
girsa-link-import corpus <library>...        # the links between seforim
girsa-link-types  corpus personal            # the caches that read them backwards
girsa-companions  corpus                     # which seforim open beside which
girsa-index build index corpus personal      # search, about 4 GB
```

**Without `girsa-link-types`, no mefaresh will ever appear**, on any daf — the
מפרשים button reads `לצד` on every sefer and the panel says *I have not been
told*, which is the honest sentence for a missing cache and is indistinguishable
from a sefer nobody wrote on.

**Without `girsa-companions`, the list is offered but short.** It decides which
seforim are worth opening beside which, and without it the shelf offers only the
commentaries a *schema* declares — which for a `.txt` library is none of them,
because nothing in a `.txt` declares a base text. The Encyclopedia Talmudit's
own footnote volume would not be offered beside the entry it annotates, though
all 5,657 of its edges per letter are there. That is the step easiest to miss,
because nothing refuses without it.

**Without `girsa-index`, everything still opens**; search says why it cannot
search.

Then point Girsa at the result: set `GIRSA_CORPUS` to the folder the import
wrote to — the one with `works/index.jsonl` in it. Girsa looks there first, then
beside the executable, then two levels up.

Command reference: [`tools.md`](tools.md). When something refuses:
[`troubleshooting.md`](troubleshooting.md).
