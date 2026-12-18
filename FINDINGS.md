# Findings — seen while working, and not filed

Things found in this tree on the way to something else. They are here because
`gh` was signed out on the machine they were found on, so none of them could be
opened as an issue, and a finding that lives only in a session's report is lost
when the session ends.

Each one follows the issue contract in [`AI_ISSUE_ROUTING.md`](AI_ISSUE_ROUTING.md)
§4: the claim, where the evidence is, how it was established, and the test that
would settle it. **How it was established matters** — *run* and *read off the
code* are different strengths of claim, and each entry says which.

When one is filed, put the issue number on its heading and its line in
[`PLAN.md`](PLAN.md). When one is fixed, it stays here with the commit, so the
next reader can tell *fixed* from *forgotten*.

| | Finding | State |
|---|---|---|
| F1 | In the window a Smart search, a gematria and a scan each say *the action failed* | fixed, `5148c99` |
| F2 | `girsa-index`'s usage text left `skeleton` out of the rungs it lists | fixed, `655282f` |
| F3 | Smart refuses every phrase of four words | fixed, `a3abd8f` |
| F4 | No two rungs meet on one word | fixed for the three that are put on a word, `a3abd8f` |
| F5 | `docs/architecture.md` §7 lists operators as the five modes, and credits the literal mode with morphology | fixed: rewritten in `a1c0abb`, and held by a test since `1b994bf` |
| F6 | The find bar cannot land on a shem under the default `Shemos::Changed` | fixed, `0b491eb`; F16 is what it left |
| F7 | `tools/readme-numbers.sh` writes padded numbers on macOS | fixed, `2e6d36b` |
| F8 | The window's tree-walking test fails in a checkout that has `.ink/` worktrees | fixed, `2e6d36b` |
| F9 | In the window the header of every mode but the literal one is the engine's English | fixed, `3987ca5` |
| F10 | `girsa-index build` refuses a personal root that holds no work index | a defect, and fixed, `1b994bf` |
| F11 | `girsa-index find` printed a bare zero when the ladder had nothing to offer | fixed, `a1c0abb` |
| F12 | A rung that could not be priced never reaches the window | fixed, `3987ca5` |
| F13 | `docs/coverage.md` counts the window's modules and tests in words, and the words are stale | fixed, `2e6d36b`, and it was the whole table |
| F14 | The terminal says *1 results*, and lists a rung called *other forms* under the heading *other forms* | fixed, `49c664e`, and in the window too |
| F15 | The engine's own refusals reach the window as *the action failed*, with the reason on a tooltip in English | fixed, `7f5cdd7` |
| F16 | A shem typed the way the page draws it is searched for the way it was typed | open — it wants a ruling |
| F17 | A daf typed with its amud as a second numeral opens nothing | open — it wants a ruling |
| F18 | An abbreviation typed without its gershayim is not a name the box knows | fixed in the box, `46ba751`; not made in the lexicon, and not run on a real shelf |
| F19 | A link import stopped part of the way leaves the old caches standing over shards it has half rewritten | fixed, `95681f30`: derived caches are invalidated before the first shard is touched; outgoing shards still rewrite in place |
| F20 | The tools archive a release ships cannot build a shelf by the documented steps | fixed, `95681f30`: CI packs `girsa-companions` and a test holds the packed list to the shelf steps |
| F21 | A mekor that ends a sentence is not read | fixed, `95681f30`: trailing `.` `;` `:` are not part of the citation, and a dot that is the amud still is |
| F22 | A pin on a link the reader drew is recorded and never read | fixed, `95681f30`: `Repairs::drawn` replays every record on the pair, pin included |

---

## F1 · In the window a Smart search, a gematria and a scan each say *the action failed*

**Claim.** After every Smart search the line under the header reads
`הפעולה נכשלה · פרטים בהצבה על ההודעה`, and the sentence spec.md §9.4 promises —
*"43 results — 12 match other forms of כתב"* — is never shown. There is also no
*[exact form only]* control on a Smart result; the undo is the mode chip.

**Evidence.** `girsa_search::bar::Bar::smartly` puts `Answered::announcement()`
in `Answer::Segments.note`. The shell's `find` (`app/src-tauri/src/commands/search.rs`)
copies it to `FoundPage.note` unchanged. `SearchPanel.drawHead` in
`app/src/search.ts` sets `note.textContent = trouble(found.note).said`, and
`trouble()` words *refusals*: a string with no code in front of a colon and no
known family falls through to `troubleUnknown`. The rung path beside it is
right — `find_rung` sends a coded `Code::RungApplied`.

**How established.** Run, one level down: `trouble("4 results — 2 match other
forms (other forms, other endings)").said` evaluated in node gives the sentence
above. Not seen in a running window — this machine cannot open one.

**Resolving test.** The count is data on the wire (how many the literal query
found, how many the widened one did, which rungs), a window test composes the
sentence from it in both languages, and an `eyes` check draws a Smart result
and reads the line.

**Wider than first written.** The same field carries two more sentences and
both went the same way: an instrument's *"14 words of the corpus: …"* and a
scan's *"read through 1 sefer of text, not the index"*. Three producers in
`bar.rs`, one consumer, all three drawn as a failure.

**Fixed.** `girsa_search::bar::Note` is what happened — `widened` with `exact`,
`total` and the rungs by name, `words`, `read_through`, `rung` — and the
sentence is `noteSaid` in `app/src/chips.ts`, out of `say.ts`. A Smart result
that the other forms added to has *[exact form only]* beside the line, which
sets the mode chip to the literal one. `Note::said` is the terminal's sentence,
unchanged, and MCP still gets that. `trouble::Code::RungApplied`, which was a
note travelling as a refusal so that `trouble()` would know it, is gone.
Tests: four in `the_other_three_modes.rs` (three failed before), the note
cases in `chips.test.mjs`, and six `eyes` checks that draw `SearchView` over a
pretend shell — all six go red with the old `search.ts` put back. **Not seen
in the shell**: this machine cannot open the window.

## F2 · `girsa-index`'s usage text left `skeleton` out of the rungs it lists

**Claim.** `girsa-index` with no arguments listed `prefixes · spellings ·
gershayim · abbreviations · proximity` under `--rung`, while the error for an
unknown rung listed six, `skeleton` among them.

**Fixed** in `655282f`, in the line that was being edited to add `endings`.
The two lists are still two strings; nothing holds them to `Rung::ALL`.

## F3 · Smart refuses every phrase of four words

**Claim.** A Smart search for four words *one after the other* is refused with
`TooManyForms`, whatever the words are. Three words are near the ceiling and
some are over it.

**Evidence.** Every alternative at a position multiplies the exact searches a
phrase costs (`index.rs` `combination_count`, ceiling `MOST_EXACT_QUERIES` =
1,024). The spellings rung alone gives a word of four letters six or seven
alternatives — one per `ו` or `י` that could be put in or taken out — so a
position under `Smart::baseline()` is worth about eight, and 8⁴ = 4,096.

**How established.** Run, on the 28-work test shelf at `f534066`:

```
$ girsa-index find index corpus --smart --phrase "אמר רבי אליעזר שלש"
widening those words into all their forms would take 4032 exact searches (the limit is 1024) — narrow the query, or take one rung at a time
```

`offered_not_applied.rs` has the three-word *near* case as an expected refusal;
nothing says a four-word phrase should answer.

**Resolving test.** A four-word phrase that is on the shelf is found by Smart.
The way there is fewer alternatives, not a higher ceiling: the forms of one
word that are one pattern can be one alternative.

**Fixed.** `girsa_search::spellings` is the whole spelling rule as one pattern,
and it shares one alternative with the prefixes and the endings
(`Rule::Shaped`). A word under Smart is three or four alternatives.
`smart_mode_answers_a_phrase_of_four_words` in
`a_word_is_found_in_every_spelling.rs`; the CLI line above answers. The
ceiling is still there — eight words are 11,664 — and two tests that used a
three- and a four-word example to reach it use five now.

## F4 · No two rungs meet on one word

**Claim.** Smart applies every form rung and reaches each rung's forms
separately. A word that needs two of them is missed: `כהן` reaches `הכהן` and
`כוהן` and not `הכוהן`. A reader cannot predict that from a header that says
*other forms, other spellings*.

**Evidence.** `ladder.rs` `Widened::position` pushes each rung's alternatives
from the typed word only. Since `655282f` the prefixes and the endings are the
one exception (`Rule::Affixed`).

**How established.** Run: `Widening::matches_word` over `כהן` with the prefix
and spellings rungs says yes to `הכהנ` and `כוהנ`, no to `הכוהנ`.

**Resolving test.** One line holding `והכוהנים` is found by Smart from `כהן`.

**Fixed for prefixes, endings and spellings**, which are the three rungs that
say what is put on or in the typed word: `Rule::Shaped`, and
`a_prefix_a_fuller_spelling_and_an_ending_are_reached_on_one_word`. A typed
word's own prefix and own ending come off together too. **Still open, on
purpose:** what is taken off is not then widened (`הכהן` reaches `כהן`, not
`כוהנים`), because a peeled stem is a guess; and gershayim and abbreviations
do not combine with anything.

## F5 · `docs/architecture.md` §7 lists operators as the five modes, and credits the literal mode with morphology

**Claim.** The table under *Five modes* has the rows Torat Emet, `--contains`,
`--phrase`, `--near N`, `--regex`. Three of those are chips, not modes; Smart,
Citation and Instruments are missing from it; and the first row says the
default mode is *"Hebrew morphology — `קדש` finds `קידוש`"*, which is the
`--letters` operator and the opposite of what the literal mode promises.

**Evidence.** `docs/architecture.md` §7 against `girsa_search::Mode` and
spec.md §9.3. `girsa-index find index corpus קדש` asks for the word `קדש`.

**How established.** Read. The mode count in spec.md is a marked, recounted
number; this table is prose and nothing recounts it.

**Resolving test.** The table's first column is `Mode`'s variants, held the way
spec.md §9.3's count is.

**Rewritten** in `a1c0abb`, when a sixth mode made the heading wrong as well
as the rows: the table is the six modes with their flags, and the three
operators are described under it as chips. **The resolving test was not
written**, so the table is right today by hand and by nothing else —
`docs/architecture.md` is not one of the pages whose numbers are recounted,
and the page now avoids stating a count.

**Held.** `the_modes_the_architecture_page_lists_are_the_modes_there_are`, in
`the_documentation_names_things_that_exist.rs`: the first column of the table
is `girsa_search::Mode`'s variants, each once and no other, and every flag in
the second column is one `girsa-index` reads. Seen red twice, on a page with
the Mistyped row taken out and on one that gave Smart a flag that does not
exist.

## F6 · The find bar cannot land on a shem under the default `Shemos::Changed`

**Claim.** `Ctrl+F` for a shem finds the segments and lands on nothing: the
page draws `אלקים`, the engine's word is `אלהים`, and the places are looked
for in the drawn text.

**Evidence.** `girsa_app::inside::where_marked` folds
`shemos::written(&segment.text, shemos)` and searches it for the engine's
words. `inside::said`, written for the concordance, scans the text as written
and does not have the defect.

**How established.** Read off the code in an earlier session, in the sibling
checkout; the function is unchanged here. Not reproduced in a test.

**Resolving test.** `where_marked` over a fixture segment holding a shem
returns one place under `Shemos::Changed`.

**Reproduced, and fixed.** The test was written first and failed as the claim
says: the segment found, no place in it. `where_marked` looks for the engine's
words in the line as the sefer has it, which is what `said` beside it always
did, and no longer takes the shemos setting at all — the offsets are the
page's either way, one letter for one letter.
`the_engines_word_is_found_on_a_page_that_draws_the_shem_changed` holds the
place, and that what is lit there is `אלקים` on a page that draws it so.

What this does not reach is F16.

## F7 · `tools/readme-numbers.sh` writes padded numbers on macOS

**Claim.** Run on macOS it rewrites the marked numbers as `**      15**`,
because BSD `wc -l` pads its output with spaces and the script uses it bare.

**Evidence.** `tools/readme-numbers.sh`, every `"$(… | wc -l)"`.

**How established.** Run, in an earlier session: it rewrote README.md,
docs/tools.md and spec.md with padded numbers and the change had to be
reverted by hand.

**Resolving test.** The script's output for one marker has no space in it,
asserted on the machine the test runs on.

**Fixed.** `set_marked` takes the spaces off whatever it is handed, once, so
the next count somebody adds with a bare `wc -l` is right too. The test is
wider than the one asked for:
`the_script_writes_what_this_test_counts_and_writes_it_bare` builds a small
tree in the temporary directory, runs the script over it, and demands every
page come back holding exactly what the test's own `measurements` counts
there — so the two halves are compared directly and not only through the
documents, which is how the script came to count three commands, and then one
file, without anything saying so. Seen red on macOS with the padding in the
failure message. `unix` only: the script is `bash`.

## F8 · The window's tree-walking test fails in a checkout that has `.ink/` worktrees

**Claim.** `app/test/prohibitions.test.mjs` — *nothing spells the sibling
application* — walks the repository and meets a second copy of every file
under `.ink/worktrees.noindex/`, so it fails in any checkout an Ink session has
made a worktree in. The gate is only green on a clean copy.

**Evidence.** The test's `SKIP` set names `target`, `node_modules`, `.git`,
`dist`, `.tmp-test`, `corpus` and not `.ink`. `.gitignore` does not name it
either.

**How established.** Run, in this checkout at `a1c0abb`: 714 pass, 1 fail,
and the failure lists the three test files under each of five worktrees; 715
pass in a clone of it with no `.ink/`.

**Resolving test.** The walk skips what git ignores, and `.ink/` is ignored.

**Fixed.** The sweep asks git which directories it ignores (`git ls-files
--others --ignored --exclude-standard --directory`) and does not go into them;
`SKIP` stays for a tree that is not a checkout. `.ink/` *was* ignored all
along — the tool that makes it writes it into `.git/info/exclude`, which is
why `.gitignore` never needed to name it and why this fix names no directory
either. The test makes a checkout in the temporary directory with an excluded
tree in it and an untracked file beside it, and wants the second and not the
first. Run in this checkout, which has five worktrees under `.ink/`: 717 of
717.

## F9 · In the window the header of every mode but the literal one is the engine's English

**Claim.** The first line over a Smart result is
`אמר (or …אמר…, אומר, …), anywhere in a segment — other forms, other endings, …`
in a Hebrew window. The literal mode's header was moved into the window's own
words for exactly this reason; Smart's was left.

**Evidence.** `SearchPanel.whatWasAsked` in `app/src/search.ts`:
`if (mode !== "ToratEmet") return found.header`. The header is
`Widening::describe()`.

**How established.** Read.

**Resolving test.** With F1: the rungs cross the wire by name, the window has a
word for each already (`RUNG_WORDS`), and the header is composed from them.

**Fixed for Smart**, with F1: the header is the literal mode's three facts and
the mode's own name, and what was widened is the note under it. **Open for the
other three.** Regex, Citation and Instruments still show `found.header` —
`regex_mode::Query::describe`, `Landing::describe`, `Instrument::describe` —
which are English sentences with the reader's words inside them
(*"words that come to 611"*, *"… under atbash"*). Each needs its own data on
the wire the way `Note` now is, and none was touched.

**Fixed for those three.** Two of them needed nothing sent: a pattern and a
mareh makom are what was typed, under the name of the mode that read them that
way, and the window had both already. An instrument does need it — the number
a word came to is the engine's to know — so `Instrument` serializes as itself
(`{"what": "gematria", "value": 611, "of": "תורה"}`), goes with the results,
and `instrumentSaid` in `chips.ts` makes the line.

**Wider than first written.** Citation mode had two more English sentences
under its header and both are data now. The line over a landing that is not
one place was `Landing::describe` — *"… could be 3 places"* — and
`LandingRow` carries `typed` and `candidates` in its place. The near misses
were written in the shell, in English, around a slug — *"bavli/berakhot is
here, and has no 99a"* — and are `NearMissRow`s, by kind, with the sefer by
the name on its spine where the shelf has one.

`header` is still on the wire. The window shows it for a mode it does not know
by name, and for nothing else.

Tests: `an_instrument_is_handed_on_as_what_it_is_and_not_only_as_a_sentence`;
the instrument, landing and near-miss cases in `chips.test.mjs`; three `eyes`
checks that draw each mode over a shell whose header is the words *ENGLISH
FROM THE ENGINE*, red with the old `search.ts` put back. `wire.test.mjs` holds
`LandingRow`'s fields to `Landing`'s; it does not read enums, so `NearMissRow`
against `NearMiss` is held by the window's own cases and by nothing across the
wire. **Not seen in the shell.**

## F10 · `girsa-index build` refuses a personal root that holds no work index

**Claim.** `girsa-index build <index> <corpus> <personal>` stops with *cannot
read …/personal's work index — has girsa-import run?* when the personal root
has no seforim of its own in it.

**How established.** Run once, against the personal directory a test fixture
leaves behind. **Not investigated**: whether a fresh install's personal layer
looks like that directory is not known, and if it does not this is a fixture's
shape and not a defect.

**Resolving test.** A build over a corpus and an empty personal layer either
succeeds or the documented shelf steps create what it needs first.

**Investigated: it is a defect, and a worse one than the claim.** `personal/`
is made by the window the first time it has something to keep — an
arrangement, a correction, the session. `personal/works/index.jsonl` is made
the first time a reader adds a sefer of their own or writes a note, and
`girsa_app::Shelf::open` says in so many words that its absence is *a reader
who has not added anything yet*. The build treated it as a corpus nobody had
imported. So `girsa-index build index corpus personal` — the line in
`docs/tools.md`, `docs/start-here.md`, `docs/the-libraries.md` and
`tools/build-a-shelf.mjs` — works on a new shelf, where `personal/` is not
there yet, and fails once the window has been used. And it failed *last*:
the old index was thrown away, the whole corpus was indexed, and then the
build reached `personal`, blamed `girsa-import` for a file `girsa-import`
never writes, and exited 1 with no build report beside what it had built.

**How established.** Run, as a test, on the fixture shelf, whose personal layer
is exactly that directory: 28 works indexed, then the refusal.

**Fixed.** Every catalogue is read before the old index is touched. A layer
after the first that has no catalogue is said and passed over — *no seforim of
your own in it, nothing to index* — as one that is not there always was. The
first root is still held to being a corpus, and now before `rebuild` rather
than after: the second test in the file builds an index, runs the build again
with the two roots the wrong way round, and wants the refusal and the first
index intact. Before the fix that run left 5 files of 56.

**A change in behaviour to know about.** A first root that does not exist was
*not there, nothing to index*, an empty index and exit 0. It is a refusal now.
`a_build_takes_a_personal_layer_with_no_seforim_in_it.rs`.

## F11 · `girsa-index find` printed a bare zero when the ladder had nothing to offer

**Claim.** On a literal zero where no rung would find anything, the terminal
printed the count and stopped. The sentence for that case — *nothing on the
ladder would find it either* — and the line saying the root rung is not built
were both in `ladder()`, and `ladder()` was only called `if !offers.is_empty()`.

**How established.** Run: `girsa-index find index corpus אליעסר` on the test
shelf printed `0 in 65 segments · showing 0` and nothing after it.

**Fixed.** The ladder is walked whenever it was asked, which is whenever it has
a deferred rung to name. Not held by a test: `girsa-index`'s `find` has none
that run it, only tests of its argument reader.

## F12 · A rung that could not be priced never reaches the window

**Claim.** `Offers::refused` exists so that *"a missing chip"* is not read as
*"there is nothing down that road"* — the rung is named with the reason it
could not be counted. The terminal prints it and MCP returns it as
`could_not_be_priced`. The shell's `find` copies `offers.offers` into
`FoundPage.offers` and drops `refused` and `deferred`, so in the window a rung
that was refused is exactly the missing chip the type was written to prevent.
The same is now true of `Offers::mistyped` when it is an `Err`.

**Evidence.** `app/src-tauri/src/commands/search.rs`, `find`: the only field
of `offers` it reads is `.offers` (and, since #17, the `Ok` of `.mistyped`).
`FoundPage` has no field for the other two.

**How established.** Read.

**Resolving test.** A proximity query long enough to refuse a rung — five
words *near* each other — reaches the window with that rung named and its
reason, and an `eyes` check reads it off the panel.

**Fixed.** `FoundPage.unpriced` is those rungs by name, each with why, and
`Offers::mistyped`'s `Err` beside them as `mistyped`. *Why* is a refusal like
any other since F15 — `ladder::Unpriced` carries a `Refusal`, and it crosses
with its name in front — so the line under the offers is the rung in the
window's word for it and the refusal's own sentence, with the engine's on the
hover: *בכל הקטע — לא נספר: יותר מדי מילים לבדוק בכל סדר*.

`deferred` is still not sent, on purpose. It is a statement about the build
and not about this query — the root rung is not built, for anyone, whatever
they type — and MCP leaves it out as well. The terminal prints it.

Tests: the `unpricedSaid` cases in `chips.test.mjs`, and an `eyes` check that
draws a literal zero with one unpriced rung and reads the line and its hover.
**The shell's half is read, not run** — nothing drives `find` — so that the
field is filled from `offers.refused` is held by the compiler and by review.

## F13 · `docs/coverage.md` counts the window's modules and tests in words, and the words are stale

**Claim.** The surface table says the window is *"thirty-five TypeScript
modules"* held by *"twenty-four window test files, about five hundred and
thirty-eight tests"*. There are 38 modules, 29 test files and 715 tests. The
same row of README.md says **38**, because that one is a marked number and is
recounted.

**Evidence.** `docs/coverage.md`, the `app/src (the window)` row, against
`ls app/src/*.ts`, `ls app/test/*.test.mjs` and the last line of
`node test/run.mjs`.

**How established.** Counted, at `a1c0abb`.

**Resolving test.** The numbers are marked and `docs/coverage.md` joins the
pages `the_numbers_in_the_readme_are_measurements.rs` recounts — the page's
own argument, in `docs/tools.md`, is that a number spelled as a word cannot be
checked.

**Wider than first written.** The window row was one of a dozen. The same
table said *twenty-four* integration files for `girsa-app` (31), *six* for
`girsa-corpus` (8), *three* for `girsa-mcp` (4), *the twenty-two gates* (27),
and further down *7,554 lines* of shell (8,465). `tools/coverage-manifest.json`
repeated five of them in its notes, where the checker that reads that file
does not look.

**Fixed.** Every count on the page is marked; `docs/coverage.md` is the fourth
of `PAGES`. Two measurements are new — `window-tests`, and
`integration-<crate>` for each crate that has a `tests/` directory, read off
the tree so that a crate gaining its first integration file has to be put on
the page. The number of *tests* in the window's suite is gone from the page:
it is known by running the suite, not by reading the tree, and the page says
where to read it. The manifest's notes no longer carry counts.

## F14 · The terminal says *1 results*, and lists a rung called *other forms* under the heading *other forms*

**Claim.** Two small things in one line of `girsa-index find --smart`:

```
1 results — 1 match other forms (other forms, other endings, other spellings, without gershayim, expand abbreviations)
```

*1 results* is not English. And the prefix rung's label is *other forms*,
which is also what the sentence calls everything the ladder added, so the
list in brackets opens by repeating its own heading.

**Evidence.** `girsa_search::smart::announce` formats `{total} results` for
every total. The label is `VariantKind::PrefixPeeled.label()` in
`girsa-hebrew`, which is `sefer-crates`' and shared with Ksav; the window has
its own word for the rung (`rungPrefixes`) and does not show this one.

**How established.** Run, on the test shelf.

**Resolving test.** `announce(1, 0, …)` says *1 result*; and the prefix rung
has a label that names prefixes, which is a change in the shared repository.

**Fixed, without the shared repository.** `smart::counted` is *1 result* / *n
results* for both sentences that open with a count (Smart's and Mistyped's),
and one of them *matches*. The label is overridden where this ladder names its
rungs — `Rung::label` says *other prefixes* for the prefix rung and takes the
shared crate's word for the rest — because *other forms* is right in
`girsa-hebrew`, where it is the only widening on offer, and wrong only on a
ladder that has six and a sentence that calls them all that. spec.md §9.6
already uses *other forms* for the family (*"Other forms" also includes the
endings*), so the document did not move. The terminal's chip is now
`[other prefixes — 7]`; `docs/record/` shows the old one, as a record should.
Tests: `one_is_a_result_and_one_of_them_matches`,
`no_rung_is_called_what_the_sentence_calls_all_of_them`.

**Wider than first written.** The window's two sentences had the same hole in
both languages — *"1 תוצאות — 1 מהן"*. `noteSaid` has a sentence for one
result and one for one-of-several now, for Smart and for Mistyped, and
`chips.test.mjs` holds that neither says a `1`.

## F15 · The engine's own refusals reach the window as *the action failed*, with the reason on a tooltip in English

**Claim.** When the search engine refuses a query it says why, carefully — *"
widening those words into all their forms would take 4032 exact searches (the
limit is 1024) — narrow the query, or take one rung at a time"*; a regex that
will not compile; a dilug that *"needs one"* sefer; and, since #17, the
Mistyped mode's own ceiling. In the window all of them read
`הפעולה נכשלה · פרטים בהצבה על ההודעה`, and the sentence that says what to do
is the hover text, in English.

**Evidence.** `Bar::ask` returns `Answer::Refused(String)`; the shell's `find`
passes it to `FoundPage::refused` unchanged; `SearchView.drawHead` gives it to
`sayTrouble`. Those strings have no code in front of a colon, so `trouble()`
takes its last branch, which is the right one for a refusal *nobody in this
product owns* and the wrong one for refusals this product wrote. It is the
same shape as F1, on the refusal side: a sentence where a name and its numbers
were wanted.

**How established.** Run, one level down: `trouble()` on the *4032 exact
searches* sentence, in node, gives the line above with the sentence as
`detail`. Not seen in the window.

**Resolving test.** `IndexError`'s refusals cross as `trouble::Code`s with
their numbers, each has a row in `CODED` and in `docs/troubleshooting.md`, and
`trouble.test.mjs` holds that none of them falls through to `troubleUnknown`.

**Fixed.** A refusal has a name: `girsa_search::refusal::Why`, eighteen of
them, one for each thing a reader would do differently about, and
`Answer::Refused` carries a `Refusal { why, said }` where it carried a
`String`. The sentence is the terminal's, unchanged. The shell puts the name
in front of it (`state::search_said`) the way `trouble::refuse` does, so it
crosses the wire the way every other named refusal in this application does
and through every door at once — `find`, the find bar inside a sefer, and a
rung, which used to send `IndexError`'s `Display` as a bare `Err`. The window
has a sentence for each in both languages.

Names and not `trouble::Code`s, as `PostError`'s are not: they belong to the
crate that makes the refusals, and `girsa-app` does not depend on the search.

**The numbers are still on the hover.** *4032 exact searches (the limit is
1024)* is the engine's sentence and stays where it was; what moved into the
reader's line is what to do. A code in front of a sentence carries no fields,
and none of the eighteen needs one to say its next step — the nearest is the
dilug's *at most 8 seforim*, which the window says as *one sefer, or a few*.

Tests: `every_refusal_the_bar_writes_has_a_name` reaches sixteen of them by
typing, on a shelf (not `too-broad`, which wants a real vocabulary, nor
`no-lexicon`, which wants a shelf without one); `trouble.test.mjs` reads the names off `refusal.rs` and
wants, for each, a sentence that is not the unknown one and is nobody else's.
`docs/troubleshooting.md` has the table. **Not seen in the shell.**

## F16 · A shem typed the way the page draws it is searched for the way it was typed

**Claim.** By default the page draws `אלקים` where the sefer says `אלהים`
(`Shemos::Changed`). A reader who types what they see — into the search, or
into the find bar inside a sefer — is searching the index for `אלקים`, and the
index holds what the sefer says. They get the seforim that were *printed*
with the letter changed and none of the ones this application changed it in,
with nothing on screen to tell the two apart: both are drawn the same.

**Evidence.** `find` and `find_here` in the shell hand the typed text to
`Bar::ask` as it came. `girsa_app::shemos` has `written`, which goes one way.
Nothing goes back.

**How established.** Read. Found while fixing F6, which is the other half of
the same seam — there the engine's word was looked for on the drawn page;
here the drawn word is looked for in the engine.

**Why it was not fixed with F6.** The way back is not a function. `קל` is what
`אֵל` is drawn as, and `קל` is also a word — *light*, *lenient* — on every
page of Gemara. A search that quietly turned it into `אל` would be changing
what was asked, which is the one thing spec.md §9 forbids; one that searched
for both would be a widening nobody was told about. `אלקים` and `יקוק` have
no such second reading and could be searched both ways without harm, but
*which shemos, and is it said* is a decision about what the search promises,
and it is the owner's.

**Resolving test.** Under `Shemos::Changed`, a search for `אלקים` on a shelf
that says `אלהים` finds it and says that it looked for the shem as written —
or the ruling is that it does not, and the page says so where a reader will
see it.

---

## F17 · A daf typed with its amud as a second numeral opens nothing

**Claim.** In the search box's citation mode, the name of a masechet followed
by two Hebrew numerals (the daf, then 1 or 2 for the amud, which is the
ordinary way a mareh makom writes a daf) does not open the daf. The same is
true with a comma between the two numerals, and with the words for daf and
amud written out in front of them. The resolver answers `Exact` with the
address `2:2`. No masechet has that address (a daf is addressed `2b:1`), so
the box offers the sefer as a near miss and opens nothing. Only a full stop or
a colon after the daf, the two abbreviations of the amud, and `2b` reach it.

**Evidence.** `Citations::look_up` in `crates/girsa-search/src/citation.rs`
hands the line to `girsa_ref::resolve`. There `split_tokens` cuts on the comma
and the numeral reader makes each letter a level of its own. `daf.rs` in the
same crate lists the comma form among the notations of an amud, and is asked
only after the split has taken the comma away. In this tree,
`one_place_plainly_named_is_followed` in `crates/girsa-app/src/nav.rs` holds
the two-numeral form as `girsa:bavli/berakhot/2:1`, an address that is not a
place.

**How established.** Run, 2026-11-30: the three forms typed into
`Citations::look_up` over the fixture shelf, where Berakhot has its schema,
and over the shelf in `a_place_typed_into_the_box_opens_there.rs`. Each came
back `Exact`, no places, `AddressNotThere`. What `girsa-ref` does is read off
its code at the pinned revision.

**Why it was not fixed.** Found while writing the regression list for #67 F8,
and it is not one of that list's cases. The resolver cannot settle it alone:
it does not know how a work is addressed, and the same two numerals after the
name of a Mishnah are a perek and a mishnah. The caller that holds the schema
can. A work whose outermost level is a daf has no place called `2:2`, so one
reading names something and the other names nothing, and `Citations` already
puts one question of this kind to the schema (`reading_the_schema_confirms`).
But it changes what a typed line opens. A reader who types the bare name of a
masechet and means its Mishnah is offered the sefer today; after the change
they are opened at a page of Gemara they did not ask for. Whether the bare
name and two numerals *is* the Bavli is a ruling about what the box promises,
and it is the owner's.

**Resolving test.** In `a_place_typed_into_the_box_opens_there.rs`: the three
forms land on `girsa:bavli/berakhot/2b:1`, and the same two numerals after a
work addressed by perek and mishnah still land on `2:2`. Or the ruling is that
they do not open, and the near miss says which notation would.

---

## F18 · An abbreviation typed without its gershayim is not a name the box knows

**Claim.** The abbreviations of the Shulchan Arukh and of Orach Chayim typed
as bare letters, with no quote mark of any kind, are unresolved in citation
mode against the spellings Sefaria lists, with or without the words for siman
and se'if. The header of `girsa-ref`'s `resolve.rs` gives exactly this form as
one it reads. It reads it when the lexicon holds the bare spelling, and
Sefaria's index record for Orach Chayim does not list one, so
`lexicon::from_schemas` does not write one.

**Evidence.** The unit tests in `crates/girsa-search/src/citation.rs` type the
bare form and pass, because their lexicon is written by hand with the bare
spelling in it. Which gershayim character was typed is already folded away;
its absence is not.

**How established.** Run, 2026-11-30, over a lexicon made by `from_schemas`
from every Hebrew spelling in Sefaria's index record for Orach Chayim. Not
measured against the shipped lexicon, which is not on the machine this was
found on.

**Why it was not fixed.** A bare spelling for every abbreviation is a change
to the whole lexicon. `READER` in `crates/girsa-corpus/src/lexicon.rs` is
where it would be made, and the same lexicon is what linkify reads running
text with. Two and three letters with the mark taken off are also words, and
also numerals, so each new spelling is a chance of a link on a word that was
never a citation. The resolver's measured figures in `docs/tools.md` can only
be taken again with a corpus.

**Resolving test.** In `a_place_typed_into_the_box_opens_there.rs`, the bare
letters land on the siman; and `node tools/resolver.mjs`, run where there is a
corpus, shows no fall in exact resolution.

**Reproduced, and fixed, and not where this entry said.** The bare forms were
typed first and every one came back unresolved, with and without the words
for siman and se'if. Standing in a sefer it was worse than the claim: the
unknown letters are read as a section of the sefer at hand, so `אוח רנג ב`
resolved, to an address that sefer does not have.

The spellings were not put into `READER` or anywhere else in the lexicon.
The reason is the one this entry gives for not fixing it, tried and seen:
with a bare spelling written by `from_schemas`, linkify turns *והיה חומ קצ ג
ימים* into a link to Choshen Mishpat 190:3. So `Citations::open` makes the
bare spellings out of the rows it has just read and holds them beside the
lexicon, where the search box is the only reader, and `look_up` asks them
under three conditions:

- the line opened nothing as it stood, and left no candidate whose sefer is
  not on the shelf, so no answer that existed before is changed;
- numbers follow the letters in every candidate, so `חומ` alone, or before a
  word, is still not a name;
- the bare letters are not already a spelling in the lexicon, so a sefer
  really called by them keeps them.

With no mode chosen there is a fourth: the place is offered only over a
search that found nothing, because the same letters are words, and where
the search found them they are what was asked for. A name typed with its
mark is offered whatever the search found, as before. The answer says the
name was read this way (`Landing::bare`); the terminal prints it and the MCP
`resolve` tool returns it as `read_without_its_marks`.

Held by seven tests in that file and four in `citation.rs`, and by
`letters_that_are_an_abbreviation_with_its_mark_left_off_are_not_a_link` in
`girsa-app`, which is the one that goes red if the fix is ever made in the
lexicon. Five rows of the mutation table, each broken by hand and seen red.

**What it does not reach.**

- `node tools/resolver.mjs` was not run on a corpus: there is none here. It
  reads `corpus/lexicon.tsv` through `girsa_ref::resolve`, and this change
  touches neither the function that writes that file nor the resolver, so
  the figure it holds has nothing to move it. That is an argument and not a
  measurement.
- A real shelf. How many bare spellings the shipped lexicon makes, what
  making them costs when the box is first used, and how often bare letters
  followed by a numeral open a sefer nobody meant are all unmeasured. `טז א`
  typed in Citation mode with nowhere to stand is now the Taz and was
  nothing; it is said to be a bare reading, and it is still a guess.
- The window. The row it draws names the place in full, and nothing on it
  says the name was read without its mark: `bare` does not cross to
  `api.ts`. The shell was not compiled here.
- Running text. spec.md §4.3 gives `שוע אוח` as a form the resolver reads
  *everywhere*. In the box it now does; in prose it does not, on purpose,
  and the spec's line is wider than what is built.
- A geresh left off (`ברכו` for `ברכו'`). Only the double mark is read as
  missing.

---

## F19 — A link import stopped part of the way leaves the old caches standing over shards it has half rewritten

**Claim.** `girsa-link-import` run over a shelf that already has a link graph
rewrites each work's `edges.jsonl` as it goes, and takes down the caches that
were derived from the old graph only after the last shard is written. A run
stopped between the two leaves a shelf where some works hold the new graph's
outgoing edges, some hold a short file, and the rest hold the old graph's,
while `inbound.jsonl`, its landing index, `touching.bits` and
`companions.jsonl` are all still the old graph's and `inbound.built` still
says they are built. A chain or a panel then reads the old incoming half
against a mixed outgoing half, and nothing on the shelf says so.

**Evidence.** `crates/girsa-link/src/bin/girsa-link-import.rs`: the two
importers flush whenever `writer.buffered_bytes() > FLUSH_AT_BYTES`, in the
middle of the run; `girsa_link::invalidate_derived` is called once, after the
final `writer.flush`. `crates/girsa-link/src/shards.rs`: a shard is opened with
`truncate` the first time a run touches it and appended to after that, so the
file under its own name is short until the run's last flush. The doc comment
on `invalidate_derived` names this state, two graphs mixed silently, as the
one the caches' absence exists to prevent.

**How established.** Read, 2026-12-01, while checking what each step of a
shelf build leaves when an update stops in it (#21). Not run: stopping the
binary part of the way needs a graph large enough to flush more than once.

**Why it was not fixed.** The half that is one line is moving the
invalidation to before the first shard is touched: the incoming half is then
*unknown* from the moment the old graph stops being whole, which every reader
of those caches already knows how to say. The other half is the shards
themselves, which would have to be written beside the tree and renamed in at
the end, as the importer does for a work's files; that is a change to how
five million edges are written in bounded memory, and it wants measuring on a
real graph. Until then `tools/build-a-shelf.mjs` is what says it: a links step
that began and did not finish is named by every run after it, and by
`--dry-run`.

**Resolving test.** In `girsa-link`: a link import over a built shelf, stopped
after its first flush, leaves a shelf whose incoming half is unknown and whose
outgoing half is the old graph or is said not to be whole; never a built
marker over a graph it was not built from.

---

## F20 — The tools archive a release ships cannot build a shelf by the documented steps

**Claim.** `girsa-tools-<platform>` holds `girsa-fetch`, `girsa-import`,
`girsa-link-import`, `girsa-link-types` and `girsa-index`. It does not hold
`girsa-companions`, the fifth of the six steps `docs/tools.md` lists and
`tools/build-a-shelf.mjs` runs. Somebody who installed from a release and
follows the list stops at that step, or skips it and has the shelf that step
exists to prevent: one that looks built and offers only the commentaries a
schema declares.

**Evidence.** `.github/workflows/ci.yml`, the step that fills `tools-out/`:
three `cargo build --release` lines and one `cp`, neither of which names
`girsa-companions`. `docs/troubleshooting.md` already tells the story of this
archive once, for the two link tools it used to lack.

**How established.** Read, 2026-12-01, when `--tools <folder>` was written for
the shelf build (#21) and its help was about to say *such as a release's
girsa-tools*. No release was downloaded to look inside one.

**Why it was not fixed.** It is a change to what a release contains, and CI
was not run from here. `--tools` refuses such a folder before its first step
and names the binary that is missing, so the gap is said and not walked into.

**Resolving test.** The list of binaries CI packs is read out of `ci.yml` and
held to the steps `tools/build-a-shelf.mjs` performs, the way
`the_shelf_build_order_is_written_once.rs` holds the prose to them.

## F21 — A mekor that ends a sentence is not read

**Claim.** `girsa_app::linkify` reads `Orach Chayim 1:3,` and reads nothing in
`Orach Chayim 1:3.`, `Orach Chayim 1:3;` or `Orach Chayim 1:3:`. A full stop,
a semicolon or a colon after the last number of a citation is taken into the
address, the address is no longer numbers, and the citation is dropped. So a
mekor at the end of a sentence in a note of the reader's is not a link (W19),
and since #45 a mekor at the end of a sentence in a commentary is not put on
the link that holds it.

**Evidence.** `crates/girsa-app/src/citing.rs`, `word_positions`: a word ends
at white space and nowhere else. Nine lines were given to `linkify` with a
lexicon of one title. The three that ended the citation with `.`, `;` and `:`
came back empty. The one that ended it with a comma came back with the comma
inside the range.

**How established.** Run, 2026-12-01, in a scratch test that was not kept.
Only in Latin letters and digits. Not run: the same in the letters a sefer is
printed in, where the last number is a letter with a geresh after it. Not
measured: how often a mekor ends a sentence on a real shelf.

**Why it was not fixed.** A dot or a colon after a daf's number is the amud,
so the mark cannot be cut off wherever it is found, and which marks belong to
the sentence is a change to what linkify accepts. `quoted::in_the_words`
takes a trailing comma off the range and does nothing else about it.

**Resolving test.** In `citing.rs`: a title and numbers followed by a full
stop is one citation and its range ends before the stop; a daf written with a
dot for its amud still reads as that amud; a citation followed by a semicolon
reads.

## F22 — A pin on a link the reader drew is recorded and never read

**Claim.** Pinning a row the reader drew writes a `Pinned` record under the
edge's name and succeeds. `Repairs::drawn` builds every drawn link with
`Repaired::of(edge)`, whose `pinned` is `None`, and does not look for records
under that name. The one path that puts a pin on a link, `Repairs::over`, is
walked only for edges read out of a shard. So the pin never comes back: the
row says nothing about words, and selecting the pinned words does not narrow
the panel to it.

**Evidence.** `crates/girsa-link/src/repair.rs`: the end of `drawn`, and the
`Pinned` arm of `over`.

**How established.** Read, 2026-11-30 and again 2026-12-01. Not run: no test
draws a link and then pins it. Whether a verdict or a retype on a drawn link
is lost the same way was not read.

**Why it was not fixed.** It is in the repair layer, which the work it was
found beside (#45) did not otherwise change.

**Resolving test.** In `the_links_on_this_line.rs`: draw a link, pin it on
words of the line, open the shelf again. The row's span is those words, and
`touching_words` asked about other words drops it.
