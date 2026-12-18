# The shelf this tree was built from, and how to tell whether you have it

The seforim are **6 GB and are not in this repository** — the terms forbid it
(OtzarLib states private use only; the Otzaria library states no licence) and so
does the size. What is here is the *proof*: enough to rebuild the same shelf and
check that you did.

| file | what it is |
|---|---|
| `manifest.json` | every one of the 8,743 works: title, path, size and **sha256** (2.5 MB) |
| `near-misses.json` | the 48 pairs left apart, each with its containment, its size ratio and the reason it is not a duplicate |
| `aliases.json` | the 23 rulings that were taken by reading the files — name → the name kept |
| `versions.json` (in the library output, not this directory) | per-work edition, provenance and licence where a source declares one, so OtzarLib is not absorbed into Otzaria |

## Where it came from

| library | source | size | sha256 |
|---|---|---|---|
| Otzaria, the 2024 mirror | `Sivan22/otzaria-library`, release `latest`, published 2024-12-23 | 1,277,121,920 B | `2cb748c031f56ed2a04e5506d3589fb37746c3b60c39edc8d744e5f0b0aa77ce` |
| Otzaria, the maintained release | `Otzaria/otzaria-library`, release `library-links-50092592439-1-af8a84aad326`, published 2026-12-17 | 1,365,377,637 B | `0f4e0f516d2bdec6ce2dd98bdbe326401f0f94f8f1cb010e02f956242b1d60f9` |
| OtzarLib | `gwngdwl/seforim` at `4cfc8ff2da3f7816213c0806b854a849fc757e6a`, Git LFS pulled (780 MB of RAR5) | — | — |
| Sefaria | `girsa-fetch`: every Hebrew title Sefaria lists (6,220 of 6,220), 6,607 schemas, the link CSVs | 3.5 GB on disk | — |

## Rebuilding it

```sh
node tools/build-a-shelf.mjs corpus --download-otzaria --otzarlib --union
```

and the numbers to expect at the end: **9,040 files → 8,743 works** — 260 merged
for the same title, 23 by an alias a human ruled on, 14 for the same text, 48 left
apart on purpose. Imported: **9,324 works, 5,639 shared with Sefaria, 3,104
Otzaria-only, 581 Sefaria-only**.

## What is merged, and what is not

Only two shapes are merged, and each needs its own evidence:

- **the same title**, once nikud, gershayim, punctuation and spaces are gone —
  the rule `match_key` uses (`crates/girsa-corpus/src/work.rs:246`);
- **the same text**: 0.95 of the sampled lines shared *and* comparable size
  (`דברי מלכיאל חלק א` / `שות דברי מלכיאל חלק א`, `חברותא על נדה` / `נידה`,
  `אבני נזר חושן משפט` / `אבני נזר על שולחן ערוך חושן משפט`);
- **a volume of a set**: 0.75 shared, a fifth of the size or less, and every word
  of the volume's name in the set's (`שבט הלוי חלק א` inside `שבט הלוי`).

## The 48 that were read and left apart

Every remaining pair was read, not scored. They are two series with one shape
(`משנתם סדורה` against `משנתם בלשונם`, eleven volumes, same chapter topics);
two rites (`סליחות נוסח אשכנז ליטא` against `סליחות נוסח פולין`); two editions of
one machzor; a sefer and its responsa (`ספר הישר` against `ספר הישר לר''ת
תשובות`); the Zohar and `אדרא זוטא` inside it; and an anthology against the
seforim it anthologises. None is a duplicate, and each carries its reason in
`near-misses.json`.

What is **not** merged, and the reason the thresholds are where they are: an
anthology quotes what it anthologises, so `אסיפת זקנים על סדר קדשים` reaches
0.98 against `צאן קדשים על זבחים` — five separate seforim that would have been
swallowed whole by a rule that only looked at shared text. And a file of 186
lines has about six sampled lines, which are the same six daf headings in every
masechta: below 40 sampled lines nothing is judged at all.

## Checking that you have it

`manifest.json` is sorted by path, so any two builds can be compared directly:

```sh
node tools/normalize-library.mjs libraries/union libraries/... 
diff <(jq -r '.[] | "\(.at) \(.sha256)"' libraries/union/manifest.json) \
     <(jq -r '.[] | "\(.at) \(.sha256)"' docs/shelf/manifest.json)
```

A difference is either a different library — check the tags in the table above —
or our own normaliser having changed.

## What was measured with it

The counts `spec.md` §2.3 states are this shelf's measurement, taken on
2026-12-18 against the two releases and the OtzarLib commit named above: 9,040
files → 8,743 works before import, then 9,324 imported works, 5,639 shared with
Sefaria, 3,104 Otzaria-only and 581 Sefaria-only. In the output tree's
`versions.json` those 8,743 are **8,623 Otzaria** (5,806 kept from the mirror,
2,817 from the maintained release) and **120 OtzarLib**, none with an invented
licence. `shelf.lock.json` records
both release tags, their archive sha256s and their `metadata.json` counts
(7,041 and 9,572 entries), and a test holds the spec's marked numbers to that
lock. A count that cannot be reproduced from the named releases is a
documentation failure, not a moving target.

## Keeping it

`tools/shelf.sh` is the whole of it, and it splits the work by what it costs to
redo:

| layer | where it lives | what losing it costs |
|---|---|---|
| the recipe — both tools and the 23 rulings in `aliases.json` | **git**, this directory | the reading of fifty pairs by hand |
| the library — 8,743 works, 5.9 GB | `libraries/otzaria-union` | an hour of downloads and normalising |
| the corpus and the index — 13 GB + 6 GB | `corpus/`, `index/` | forty minutes of the machine; both are **derivable** from the library |

```sh
./tools/shelf.sh verify              # 8743/8743 works match the manifest
./tools/shelf.sh save /run/media/x   # one archive: library + personal + manifest
./tools/shelf.sh restore <archive>   # unpack, then verify
```

**Sources are archived; products are not.** `corpus/` and `index/` are made by
this checkout's importer and indexer and are bound to its version — the day the
segment-id scheme, the link format or tantivy's layout changes, an archived
corpus is stale and has to be re-imported anyway. So the archive carries what
cannot be made again without the network, and `--everything` exists for somebody
who wants search back in a minute from *this* build and knows the trade:

```
save            libraries/otzaria-union, both Otzaria zips + their .done records,
                otzarlib (minus 1.8 GB of .git), otzarlib-shelf,
                corpus/sefaria, docs/shelf, personal          → 6.4 GB, 43,965 entries
save --everything   the same plus corpus/ and index/           → about 20 GB
```

Measured on the archive that was made here: **8,743 works** under the union's
`אוצריא/` — exactly the manifest count — 6,813 link entries, 19,887 Sefaria
files, and one work extracted and matched against its sha256.

**`aliases.json` is read from this directory**, not from the output tree, so a
fresh clone that runs `build-a-shelf --union` reproduces the same 8,743 works
without anyone remembering a ruling. That is the actual answer to "so we never
have to do it again": the expensive part is in git, and the cheap part is
scripted.

## For everyone else who wants to read Girsa

Three ways to give this away, in the order they are worth doing.

**1. The lock.** `shelf.lock.json` names both Otzaria releases by tag and archive
sha256, the OtzarLib commit, what `girsa-fetch` takes from Sefaria, and the hash
of the manifest this shelf produced. Anyone with a clone can reproduce the same
8,743 books from upstream and check it in one line:

```sh
node tools/build-a-shelf.mjs corpus --download-otzaria --otzarlib --union
./tools/shelf.sh lock-check      # "the same shelf: manifest … matches the lock"
```

That is the whole of what this shelf is, minus the bytes: the de-duplication
rules, the 23 rulings and the 48 verdicts are in git, so a rebuild lands on the
same books rather than on a pile of near-duplicates. It costs a reader their own
download, and it keeps the text where the licences put it.

**2. The bytes, if you decide to ship them.** `tools/shelf.sh save` makes a 1.6 GB
archive with the manifest inside it, which is small enough for a USB stick, a
torrent, a bucket or a private repository. It is also **redistribution**: OtzarLib
states its contents are for private use only and forbidden for public
distribution, and neither Otzaria release states a licence at all. That is a
decision for the person whose name is on the release, not a step in a build.

**3. Upstream.** The 23 alias pairs and the 48 kept-apart verdicts are findings
about Otzaria's library, not about Girsa: the same sefer shipped twice under
`הגהות` and `הערות`, ten volumes of `יד דוד` beside the set containing them, and
an anthology whose sources are also shipped as seforim. Their repository takes
additions by pull request (`ADDING_BOOKS.md`). Sending them back fixes the
duplicates for every Otzaria reader as well, which no amount of work on our side
can do.

## Where the archive lives

**`SYKhayyat/girsa-shelf`, release `shelf-2026-12-18`** — private, because neither
Otzaria release states a licence and OtzarLib forbids public distribution. Four
parts, 6.4 GB, joined with `cat part-* > shelf.tar.zst`; the archive's sha256 is
`shelf.tar.zst.sha256` and each part's in `parts.sha256`, both as release assets
and in that repository's root.

Rebuilding from upstream instead — the shareable path — is `docs/shelf/shelf.lock.json`
plus `build-a-shelf.mjs --union`.
