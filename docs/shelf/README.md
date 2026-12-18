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

The counts `spec.md` §2.3 states are a measurement of a library that no longer
matches either release: 7,576 works in the union against this shelf's 9,360
before de-duplication. That is #88's ruling, and the numbers above are what it
should be re-measured against.
