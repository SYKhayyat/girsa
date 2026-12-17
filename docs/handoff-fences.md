# Handoff — the fence pass (16–17 December)

Everything here is **test machinery, tools and issues**. No product behaviour was
changed except one extraction made for testability (`State::from_opened`), which
moves a literal and changes nothing it computes.

## What was the assignment

Harden the test machinery: fences over **populations computed from the tree**,
one mutant per fence, every defect filed with `file:line` and a measurement, and a
plain statement of what is still unwatched. Not one product bug fixed.

## The fences, and the red line each was proved to produce

| fence | where | proved red by |
|---|---|---|
| every reference named before an edit still names its words (7 edit kinds, cumulative and alone) | `crates/girsa-link/tests/every_reference_named_before_an_edit_still_names_its_words.rs` | emptying the text index → *"move a paragraph: 13 of 160 references broke"* |
| every mode agrees with a scan of the same words (Anywhere / Phrase / Near / Regex) | `crates/girsa-search/tests/every_mode_agrees_with_a_scan_of_the_same_words.rs` | phrase gap 0→1 → *"`קרא שמע` (Phrase): engine 11, scan 9"* |
| a page is a slice of the whole answer; rows are ranked and unique | same file, `the_rows_come_back_ranked_and_no_page_repeats_or_drops_one` | offset off by one at `from > 0` → *"`קרא` at 1 a page: 35 rows came back out of 34"* |
| every daf is reached by the citation that names it | `crates/girsa-search/tests/every_daf_in_the_corpus_is_reached_by_the_citation_that_names_it.rs` | dropping `places.push` → *"ברכות ב. … NOT ONE PLACE, 0 places"* |
| every se'if is reached by the citation that names it (two numeral levels) | `crates/girsa-search/tests/every_seif_in_the_corpus_is_reached_by_the_citation_that_names_it.rs` | resolving only the address's first level → every se'if lands on its siman's start |
| a row's score rises with term count and falls with length, over 24 generated segments | `crates/girsa-search/tests/the_score_of_a_row_is_the_arithmetic_it_claims.rs` | `score` → `-score` in `Hit` |
| every format the importer reads carries every shape of sefer | `crates/girsa-export/tests/every_format_the_importer_reads_carries_every_shape.rs` | heading style dropped → *"headings-and-lines as docx: the headings did not come back as headings"* |
| nearest neighbours are the ones an exact dot product puts first | `crates/girsa-lane/tests/every_neighbour_is_the_one_a_cosine_says_is_nearest.rs` | insertion point `>=` → `<=` → *"place 0 is 2a:2#2 by the store and 2a:4#4 by the dot product"* |
| the desk remembers across a restart and says when a document has gone | `crates/girsa-desk/tests/the_desk_remembers_what_it_was_told.rs` | dropping the log append → restart loses every row |
| four read-only commands answer with the state the window manages | `app/src-tauri/src/adapter_tests.rs` (in-crate; `State::from_opened` extracted from the setup closure for it) | refusal stripped of its code → `left: None, right: Some(NoShelf)` |
| offline: nothing dials | `tools/offline.mjs` — 7 rules incl. **O7**, the window started on a scratch `Xvfb` display under `strace` | planted `std::net::TcpStream::connect(("example.com", 80))` → *"✗ O7 the window dials another host on start"* and *"✗ O2 … dials"* |
| the tree's shape: every crate reached, every binary accounted for | `tools/shape.mjs` + `tools/shape-manifest.json` | `--self-test`, 4 rules |
| provenance: every shipped package has a notice and a licence, both directions | `tools/notices.mjs` + `tools/notices-manifest.json` | `--self-test`, 7 rules; N5 now resolves **three targets** (linux 530 / darwin 458 / windows 465 packages) |
| command surface, both directions, plus three registers | `tools/commands.mjs` + `tools/commands-manifest.json` | `--self-test`, 18 cases |

Manifest of all 91 invariants: `tools/coverage-manifest.json`, mapped to prose in
`docs/coverage.md`.

## The command surface, measured

```
declared 145 · no test 85 · plumbing 51 · forwards 182
```

94 of 145 command bodies forward into a `girsa_*` crate; between them they name
182 functions, **every one of which a test names**. 51 forward to nothing because
they are the clipboard, the print sheet, window events and dialogs, and are
declared as such. The 85 are commands whose **adapter** half has no test yet —
that is #82, and the blocker for more of them is written there.

## Issues filed (all open on GitHub)

- **#81** an upstream split at a se'if's own address loses the tail to its anchors
- **#82** the adapter half of 85 commands; the registers and the plan are in comments
- **#83** `spec.md` §14 says two sanctioned network uses, the tree has five rows
- **#84** a word typed twice is three different queries
- **#85** the update tests' fixture zip declares MS-DOS, so Info-ZIP decodes the
  Hebrew names as an OEM code page — six tests red on Linux
- **#86** equal scores have no order, so a page boundary shows a row twice

#85 and #80 are the same family on two platforms; each cross-references the other.

## State of the gate

`nix develop --command node tools/verify.mjs` — the devShell is required, because
`app/src-tauri` needs `webkitgtk_4_1`/`gtk3`/`glib`, which this machine's bare shell
does not have.

The last full run: **window lane green 1–18**, red at 20 (`eyes`, no browser, by
design); **cargo lane green 1**, red at 2 on the six #85 fixture tests. After that
run I fixed two unused imports in `app/src-tauri/src/lib.rs` and one unused
variable in the se'if test, and the resumed run (`--from 5`, shell clippy/fmt and
resolver) was **started but not observed to completion** before this handoff. So:
the fences above are individually green and individually proved, and the whole
gate has not yet been seen green in one run. That is the first thing to do next.

## What is still unwatched

1. **The window's own runtime behaviour** beyond startup: O7 watches a start, not
   a session. It runs on a scratch `Xvfb` display; `xvfb-run` or a session works.
2. **85 commands' adapter half** (#82).
3. **Score constants**: the *shape* of the scoring is fenced (monotone in term
   count, monotone in length), the constants are tantivy's and are not pinned — a
   test that pinned them would break on an upgrade for nothing.
4. **`girsa-nearby`'s adjacency** beyond its own integration file.

## Notes for whoever picks this up

- `node tools/commands.mjs --register` prints the three registers; the file is the
  decision, the tool only prints, so the register cannot be silenced by a flag.
- `tools/offline.mjs`'s O7 starts a **real window**; it does so on its own `Xvfb`
  display and kills the process tree. The first version did not, and opened a
  window on the reader's own screen. Do not remove the display isolation.
- A skip in `notices.mjs`'s N5 is red, not green: the notices page makes a claim
  about every target, so a target that could not be read is a claim unproved.
- Mutation runs happen in place; `tools/mutation.mjs --restore` puts back a guard
  an interrupted run left broken, and the gate refuses to run with a mutation in
  flight.
