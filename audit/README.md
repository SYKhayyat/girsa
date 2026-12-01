# The audits, and what each one is for

Five documents of this kind were committed between August and November, ~200 KB
of narrative that nothing runs and nothing cross-checks. All five are now in git
history and only their conclusions are here. Four went with #32. The fifth,
`AUDIT-lamdan-2026-08-30.md`, went on 1 December 2026, when each of its thirteen
numbered items had an answer in the tree; its section below has a row for each.
Code comments cite those rows as `lamdan item N`, and
`a_citation_names_something_that_is_there.rs` fails on a number the table does
not have and on a comment that names a volume by its file.

**Nothing in this page is a decision.** The durable rules they argued for are
[`../CONTRIBUTING.md`](../CONTRIBUTING.md) §4 and [`../BUILDER.md`](../BUILDER.md);
this is the index of what was found, so that a later reader can tell which
criticism the tree has already answered and which it has not. Where a conclusion
still stands, it says so.

To read a removed volume in full:

```sh
git log --oneline --diff-filter=D -- AUDIT.md        # the commit that removed it
git show <commit>^:AUDIT.md                          # the text, whole
```

The name to ask for is the one in each heading below.

---

## `AUDIT.md` — performance, 18 August 2026

**Asked:** where does the tree do more work than it needs to, and where does it
block when it should not. **Method:** a source read; every timing in it is the
tree's own published measurement, cited. Baseline `c60e1ef`.

**What it concluded.**

1. **Two findings were one story.** One global `Mutex` serialised all 138
   commands, and three commands held it across unbounded I/O — so the fix was
   the lock's shape, not the three commands. Siblings got named for the first
   time in the same breath: the audit's own successor found nine more commands
   still holding it.
2. **The gate was nine serial steps, three of which shared nothing with
   `cargo`.** Its finding 9 asked for the two lanes `tools/verify.mjs` now runs,
   which is why that file's header argues about ordering rather than counting.
3. **A source read cannot price a change.** Its method note tells an agent to
   measure before and after rather than trusting the estimate, and the same
   sentence is why `docs/coverage.md` prefers a guard that fails to a number
   that is remembered.

**Status.** The lock findings were implemented in `15cebb3`; the lanes in the
gate. The rest of the list — picker debounce, panes drawn one at a time,
`topLine()` materialising every line — has been overtaken by events rather than
answered: the views were rewritten for the `Latest` ticket pattern, and the
numbers in the document are about a window that no longer exists.

---

## `AUDIT-CORRECTNESS.md` — correctness, interop and concurrency, 18 August 2026

**Asked:** what is wrong, what costs more than it should, what races, what is
built halfway — with the Girsa↔Ksav seam as a first-class subject. **Method:** a
source read of every crate and the whole shell, plus three findings
*executed*: one reproduced crash against the real `girsa-ksav`, and the window
driven over CDP against the reader's shelf.

**What it concluded.**

1. **The defects cluster in exactly two places: the seams between two
   processes, and the paths a guard was written for but does not reach.** That
   second clause is the one worth keeping. It is not a bug in a guard; it is a
   guard applied where the author was looking. Four of its thirteen headings are
   that shape.
2. **A design that writes beside-and-renames must do it everywhere it writes.**
   Three findings were the reader's own work — the document being typed, the
   shelf arrangement, the saved copy — written with a truncating `fs::write`, in
   a layer whose append-only log already renamed into place and whose module
   note says why.
3. **A silent wrong answer is worse than a refusal, and the seam is where it
   happens.** `/refresh` dropped citations it could not parse from a list the
   pen zips by position, so one bad ref re-quoted everything after it from the
   wrong place. That is the project's own first rule (T1) reached from the other
   side: not *a wrong ref*, but *a right ref in the wrong slot*.

**Status.** The crash, the three atomic writes and the refresh zip are fixed;
the lock-discipline list was extended to the nine commands the audit named. Its
§13 small things are fixed where they were found, and §10's shape — *a guard
that does not reach what it was written for* — is now a rule rather than a
finding: `docs/coverage.md`'s manifest is the machine for it.

---

## `AUDIT-2026-08-23.md` — the graded audit

**Asked:** how far is each area of the code from honoring what it promises, with
a grade per subsystem and every major finding re-verified individually against
the source. **Method:** seven parallel deep-readers, then a re-check of all
twenty-one majors and a large sample of minors.

**What it concluded.**

1. **The failure modes the tree obsesses over were closed; the ones it stopped
   obsessing one layer early were open.** Its own progress note, a day later,
   records all twenty-one majors and all thirty-seven minors fixed — which is
   the useful half of a graded audit: it is a *diff*, not a verdict.
2. **Grades measured distance from the tree's own stated standard, not from
   industry.** `girsa-app` scored A− and the window B−; the window is where the
   `Latest` ticket pattern was invented and where four views then did not get
   it. The lesson survives the grades: a pattern that lives in one view's doc
   comment has not been adopted.
3. **A torn append poisoned a store permanently**, and the fix was to truncate
   before appending. Written down here because it is the cleanest example in the
   tree of a recovery path that recovers for the reader and not for the file.

**Status.** Closed, per its own progress note and the per-phase commits from
`7592831`. The document is history; the one thing not to lose is that the audit
was written to be *closed*, item by item, rather than read.

---

## `lamdan/girsa-2026-08-06.md` — the design review

**Asked, in three lenses:** was this the right software, is this the right
shape, is the right code inside the shape. **Method:** one reader, twenty-one
days of the tree, and an explicit list of what it tried to break and could not.

**What it concluded.**

1. **§3 — permanent segment IDs — was not implemented at the one moment it
   exists for.** The importer assigned root ids by enumeration position and
   wrote no redirect table, so re-running `girsa-import` after any upstream
   re-segmentation renumbered every segment and silently moved every anchor one
   line. Verdict: `rewrite`. **Fixed:** `redirects.jsonl` is written beside
   `segments.jsonl` and read back, and `an_anchor_survives_a_split_at_import.rs`
   holds it.
2. **The design lived in prose, and the prose was not checkable.** Four doc
   comments asserted properties nobody tested — one `slug_of`, one `find_index`,
   `Prepared` built once per query, corrections not rewritten per keystroke —
   and rule 7 of [`../CONTRIBUTING.md`](../CONTRIBUTING.md) is the answer that
   stuck: a test may not pass because it could not find what it checks.
3. **Its four changes, ranked: the format, a fixture, the doc comments into
   tests, and eight lines of CI.** The first three landed (`redirects.jsonl`,
   `girsa-fixture`, and the rules-tests that now read the tree instead of
   trusting it). The fourth is `ci.yml`, which checks out Ksav beside this
   repository to catch drift.

**Status.** Findings 1–4 are done. Its closing question — *is anyone but you
going to run `girsa-import` twice?* — got its answer the hard way: #65 was the
documented shelf build dying at step 3 because the lexicon came from an example
nobody ran.

---

## `AUDIT-lamdan-2026-08-30.md` — the fix-and-refine sweep

**Asked:** the three lenses of the review above, over the whole repository
region by region, with every item shaped to be lifted into one issue and none of
them a plain *delete*. **Method:** one source read at the head of 30 August,
with the four earlier volumes read for what had come back. Thirteen numbered
items, filed as #23 to #35, and three about the seam with Ksav, filed as #36 to
#38.

**What it concluded.**

1. **A fact restated in prose is a second copy, and the copy nothing runs is
   the one that drifts.** Items 6 to 13 are that finding from eight sides: a
   command named once in Rust and again in TypeScript; the order a shelf is
   built in, written in four places; a number in `spec.md`; a `spec.md §12`
   cited for MCP, which §12 never mentions. The answer each time
   was to make the copy a reader of the original. A test now reads the order
   out of `tools/build-a-shelf.mjs`, the numbers out of the tree, the section
   numbers out of the documents and the command names out of both sides.
2. **One repository held two methods for one question.** The panel followed a
   re-segmentation through `Standing` and the chain walk did not; search
   normalized every word and the re-import matcher compared raw text. The fix
   in both was to teach the second site the first one's method and leave the
   first alone (items 1 and 2).
3. **What a crate says of itself is prose too.** *The twelve commands behind
   it* headed a file of 140; a refusal that said *no morphological analyser*
   stood beside a letters-in-order match that already shipped and needed none;
   a leaf nothing called was described as part of the architecture (items 3
   to 5).

**Its thirteen items.** Each row is what the tree says, at the commit named.
The issues on GitHub were not looked at when this was written, so *fixed* here
does not mean the issue is closed there.

| Item | Issue | What it found | Where it stands |
|---|---|---|---|
| 1 | #23 | The chain walk never asked `Standing`, so a merge upstream was mis-followed | Fixed, `0554594`: the first hop is resolved as the panel resolves it. Held by `the_chain_from_a_merged_seif_still_reaches_its_known_relation`. |
| 2 | #24 | The re-import matcher compared unnormalized Hebrew, so added nikud orphaned every citation | Fixed, `296e4ad`. Held by `adding_nikud_between_imports_costs_no_name_at_all`. |
| 3 | #25 | Root-inflected search was refused while the consonant skeleton sat behind a chip | Fixed, `fe224c0`: the skeleton is a rung, offered with its count and never applied. Held by `the_skeleton_rung_reaches_the_inflected_sibling_the_literal_query_cannot`. The morphology ruling of spec.md §9.4 stands. |
| 4 | #26 | `girsa-mcp` is a heavy leaf nothing in the tree calls | Answered in part, `831cbf5`: the crate header says what it is, and the ten write tools are one list, held by `the_catalogue_adds_exactly_the_tools_the_door_refuses`. The feature gate was declined, with the reason in the ledger. Whether the leaf has a stakeholder is the third question of #38. |
| 5 | #27 | The shell called itself twelve commands and was 140 in one file | Answered in part: the count is out of the header, and the file is split into one command module per domain (#68) with `tools/commands.mjs` as the net. The header still says *Nothing is decided in this crate*, and nothing checks that sentence. |
| 6 | #28 | The Rust and TypeScript sides of a command were twinned by bare strings | Fixed, `082fa4d`: `node tools/commands.mjs` is a gate step and its `--self-test` is the next one. |
| 7 | #29 | The order a shelf is built in was restated in four venues, and one had rotted | Fixed, `45aaf0f`: the program is the order. Held by `the_shelf_build_order_is_written_once.rs`. |
| 8 | #30 | The machine that keeps prose true to code reached two documents | Answered as a convention, `6c3b8c1`: a line of prose can be a guard in the coverage manifest, and rows are added that way. The ledger is held by `the_plan_says_each_thing_once.rs`. A document no row names is still unchecked. |
| 9 | #31 | The companions list could be short with nothing saying so | Fixed, `053162c`. Held by `the_step_writes_what_no_schema_declares_and_the_picker_offers_it`. |
| 10 | #32 | The audit volumes were a second layer of documentation | Fixed, `529ab6c`: this page. This volume was the last to go. |
| 11 | #33 | Citations of `spec.md §N` and of work orders were read by nobody | Fixed, `265cc97`. Held by `a_citation_names_something_that_is_there.rs`, which now reads this table as well. |
| 12 | #34 | The numbers in `spec.md` were guarded by nothing | Fixed, `dc01a2c`. Held by `the_numbers_in_the_readme_are_measurements.rs`, which reads `spec.md`'s markers. |
| 13 | #35 | `girsa-mcp` cited `spec.md §12` for MCP | Fixed by hand in `265cc97`, and twice more in `5763a92`. Held by `the_mcp_end_cites_the_milestone_that_names_mcp` and `a_parenthesised_citation_names_a_section_that_says_its_subject`. |

**The three about the seam with Ksav are not history.** They are open in
[`../PLAN.md`](../PLAN.md), which is where their state is kept:

- **A (#36), one convention for prose in both repositories.** This
  repository's half is what item 8 built. What Ksav adopts is a decision.
- **B (#37), emit each pairing once and cross-check.** Done for the shell's
  commands (item 6). Not done for the pairings that cross the seam.
- **C (#38), three questions about the product:** whether the window was worth
  its 140 commands, whether two repositories is the right split, and whether
  `girsa-mcp` has a stakeholder. They are the owner's, and unanswered.

**What it left for the next audit.** Its closing note asked that a later sweep
which finds a false `spec.md §N` citation, or a list the prose promises and the
machine does not guarantee, treat it as a regression in items 13 and 9 and not
as agreement with them. Both are tests now, so that finding would be a red gate
first. It named items 1 and 2 as the two to re-open first if they come back, and
each has the regression test named in its row.

**Status.** Ten of the thirteen are fixed and held by a test or a gate step.
Items 4, 5 and 8 are answered in part, and each row says which part is not. The
three about the seam are open.

---

## Coverage, and what these audits did not reach

Each of the first four has a section of that name, and it is the part worth copying.
`AUDIT.md` said which findings were a reading of the code and not a measurement.
`AUDIT-CORRECTNESS.md` said which crates it read for shape only, and that the
running-window checks were one shelf and one machine. `AUDIT-2026-08-23.md` said
which minors were sampled rather than re-verified. `lamdan/girsa-2026-08-06.md`
listed what it tried to break and could not, which is the only one of the four
that made its *failures* legible.

That discipline is why `docs/coverage.md` prints its uncovered and
platform-gated rows on every green run: a claim about what is not tested is only
worth the paper it is on if something says it without being asked.

## What is not in here

Work that is still to do. #36, #37 and #38 came out of the last audit and are
not finished; they are in [`../PLAN.md`](../PLAN.md) and in the ordered plan
under `docs/`, and nothing on this page is the place to look for what to do
next.
