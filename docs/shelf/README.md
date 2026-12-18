# The shelf this tree was built from, and how to tell whether you have it

The seforim are **6 GB and are not in this repository** — the terms forbid it
(OtzarLib states private use only; the Otzaria library states no licence) and so
does the size. What is here is the *proof*: enough to rebuild the same shelf and
check that you did.

| file | what it is |
|---|---|
| `manifest.json` | every one of the 8,726 works: title, path, size and **sha256** (2.5 MB) |
| `near-misses.json` | the 31 pairs that are half to nine tenths the same text — the decisions nobody has taken yet |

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

and the numbers to expect at the end: **9,040 files → 8,726 works** (260 the same
title, 54 the same text, 31 left as questions), importing to **9,308 works, 5,638
shared with Sefaria, 3,088 Otzaria-only, 582 Sefaria-only**.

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
