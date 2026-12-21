# PLAN — girsa

Worker loop: top unchecked item only, fix + resolving test, commit, check off,
stop. This file is the ledger: one entry per issue, what landed and what is
left. The **order** of the unfinished work, clustered by what it needs and what
it unblocks, and the proof each item needs, is `docs/PLAN-2026-12-17.md`; a test
holds the two to each other (`the_plan_says_each_thing_once.rs`).

State at 18 December 2026: 56 entries, 15 issues open or half done, 2 findings
open (F16, F17). This file is clustered by kind of work — questions, startable
defects, half-built, shelf-blocked — then what is done. The order inside a
cluster is not the file's order; the ordered plan is.

Done (closed): #1–#11 (except #9 DUP), #13, #80, #83–#93, #23, #24, #25, #28,
#39, #41, #42, #61, #43, #55, #56 (the Girsa half; the Source-Packet half is
#64 and needs a sefer-crates semver break).

## SKIP
- #9 DUP of #10 (same button() bug, garbled body). Work #10.

# What is left

## A — Questions for the owner (no code can start)

- [ ] #64 the same disease one layer up: a Source Packet carries `Range` as bare
  character offsets and no words, so `/quote` regenerates **different** words
  under a correct-looking citation after a correction. STOP AND ASK (BUILDER.md
  §0.1) — the words have to ride on the packet, and the packet is `girsa-source`'s.
  Filed 2026-10-05 with the field shape and both acceptance halves; needs an
  owner decision before any code.

- [ ] #36/#37/#38 interop: decisions about the seam with Ksav and about the
  product, and the owner's. (#27 is closed; it landed with #70 and #68.)

- [ ] Found and not filed (`gh` was signed out when these two were found; each
  is written up in `FINDINGS.md` with its evidence and the test that would
  settle it):
  **F16, which wants a ruling:** a shem typed the way the page draws it
  (`אלקים`) is searched for as typed, and the index holds `אלהים`. The way
  back is not a function — `קל` is also a word.
  **F17, which wants a ruling:** a daf typed with its amud as a second
  numeral, the ordinary way, resolves to `2:2` and opens nothing; the schema
  could settle it, and it would change what a bare masechet name opens.
  (F19–F22 were fixed on 18 December and are recorded under Done below.)
  (F1, F3, F4, F11 and Smart's half of F9 went with #17. **Done since:** F18
  an abbreviation typed with no gershayim at all was unresolved against
  Sefaria's own spellings; the box reads the bare letters as the name when
  numbers follow and the line opened nothing, and the lexicon is left as it
  was (`46ba751`; not run on a real shelf, and the window does not say the
  name was read that way); F6
  the find bar could not land on a shem under the default `Shemos`; F9
  the window's header for Regex, Citation and Instruments was the engine's
  English; F12 a rung that could not be priced never reached the window; F15
  the engine's own refusals read *the action failed* there, the reason on a
  tooltip.)

## B — Startable now, no shelf and no ruling

- [x] #94 UAT: opening a sefer is slow. Reported by the reader at the window; fixed the hot open path: `Addresser`
  prepares a sefer's slug and section words once per window (`view::window_in`,
  `view::lines_in`) instead of cloning and building per line; the shell's
  reading commands use that shared window builder, and `PaneView.show/render`
  paints once. `opening_a_window_stays_inside_its_budget.rs` measures a
  600-line window on an 18,120-segment work and guards the budget; the
  opening measurement example also reports the nikud scan.
- [x] #95 UAT: scrolling through a sefer is very slow. Reported by the reader; `PaneView.extend` now
  inserts/removes an edge with one fragment and one range deletion, paints
  only added rows, checks held marks by drawn row rather than every held
  place, and drops repeated top-line reports (`topAt`). `pane.test.mjs` pins
  the bounded `grown`/`added` path and `views.rs`/window commands share the
  batched line builder.
- [x] #96 UAT: compact line spacing option for wrapped and labelled lines.
  The leading control now drives `.line` block margin, address line-height,
  heading margins and `.line-opens`/heading line-height, so one compact setting
  tightens both wrapped and labelled lines; the settings panel has a one-click
  Compact lines button (135%). CSS keeps default 195% proportions.
- [x] #97 UAT: hide line numbers/addresses by default. `Look.show_addresses`
  defaults false and round-trips (`session.rs` test); the settings panel has a
  Line numbers Shown/Hidden choice; `:root.hide-addresses .line-address` removes
  the gutter, while printing keeps its own hide rule.
- [x] #98 UAT: clicking a table-of-contents entry does not navigate. A
  `Navigation` ticket makes every older pane destination drop when a newer one
  begins; `show()`'s remembered-place lookup no longer overwrites a TOC target
  or find jump, and missing destinations wait out an in-flight fetch before
  retrying. `pane.test.mjs` pins the newest-request-wins rule.
- [x] #99 UAT: find within the current pane/window in a tab. `FindHere` now has
  a scope selector (this window / this tab); this-window asks only the focused
  pane, and `findhere.test.mjs` pins the pane selection.
- [x] #100 UAT: find within the whole tab. Tab scope asks every reading pane in
  the current tab (focused pane first), combines their matches in reading order,
  jumps and focuses the pane holding the current match, and marks all of them.
  `scopePanels` is tested in `findhere.test.mjs`; the bar stays one bar.

- [x] #101 UAT: search does not give results in order. The source already
  carries #86's total-order collector (`SortBySimilarityScore, ByScoreThenId`)
  and `a_word_and_every_place_it_is_said.rs::equal_scores_break_by_the_segment_id_as_a_number_and_not_as_text`
  pins numeric SegmentId tie order; the installed 17 December binary predates
  that commit. Issue closed with the regression test reference.
- [x] #102 UAT: searching with no results keeps the old results. `SearchView`
  now clears the result list and rail before every new question, on an empty
  query, and on a failed ask; `answerRows` returns no rows for a zero answer and
  is pinned in `search.test.mjs` alongside the clear paths.
- [x] #103 UAT: keep everything that can be in Rust in Rust for snappiness.
  Audited the TS hot paths and moved the placement decision into
  `girsa_app::beside::moves_beside`: both scroll (`moved`) and click (`pick`)
  use one Rust algorithm; the line-window/address preparation lives in
  `girsa_app::view`/`sending`; search/filter/grouping remain presentation
  shaping over Rust answers. Open/scroll measurements are guarded in
  `opening_a_window_stays_inside_its_budget.rs` and the `measure-opening`
  example.
- [x] #104 UAT: a way to collapse headings in a sefer (like org mode). Added
  `headingKey`, `FoldRow`/`foldedRows` and per-heading fold buttons on
  headings and hoisted `line.above` headings; folding hides the body until the
  next heading, keeps the heading anchor, survives a seam, and re-renders the
  window. `pane.test.mjs` pins default-expanded, folded, seam and
  heading-above cases; `styles.css` lays out `.line-fold`.
- [x] #105 UAT: the glila meshutefes arrangement is confusing — point to one
  column, or none. Replaced the blind link/unlink toggle with a named
  **Follow which column** select: Own scroll (`""`) plus every other pane in
  the tab (`followOptions`/`followValue` in `follow.ts`), showing the chosen
  pane in the chip. `follow.test.mjs` pins one-column and none choices.
- [x] #106 UAT: click to reach the corresponding part of a box even when scroll
  does not follow. `PaneView.whenPicked` and the new `pick` command place every
  other pane in the tab using the same `moves_beside` algorithm as scrolling
  without changing `follows`; clicking a line moves linked panes while own
  scroll remains off. `workspace::others_in_tab` and the pick test pin it.

- [x] #107 UAT: clipping — highlight text and clip it into the notebook.
  One gesture, no dialog: the `clip` action (`Ctrl+Shift+N`), a **Clip**
  toolbar button and a page-menu row call the new `clip_here` command, which
  reads the line as the pane drew it, writes a note anchored there whose body is
  the highlighted words (or the whole line with nothing highlighted), and marks
  the highlighted span so what was clipped stays lit. The mine drawer opens on
  its Notes tab and the links panel refreshes, so the clip is seen in the
  notebook. `girsa_app::clip_here` holds the rule, refused on an empty clip
  (`clip_here` unit tests) and driven through the shell command in
  `adapter_tests.rs`; `YoursView.put` was appending a row to itself instead of
  the list, which is fixed beside it. A highlight running across lines is
  refused with a sentence, never clipped from a different line.
  **Not verified**: the Tauri window was not opened; the window half is
  type-checked and its shortcut spelling is pinned in `keys.test.mjs`.

#87, #89, #90, #91, #80, #83, #84, #85, #86 and #93 all landed in `95681f30` on
18 December, with F19–F22 and #88/#92 beside them; the entries are under Done
below. The ordered plan's items 6–10, 23, 25, 27 and 28 are kept as history,
not as work to pick up.

## C — Half built: finish

- [~] #44 a sefer opens with the mefarshim you keep for its shelf — the
  *Gedolah desk*. Columns that follow a base text, several at once, and a line
  that says *nothing here* were already in the tree; what the issue is named
  for was not: **it did not remember**, so Gemara with Rashi and Tosfos was
  built again on every masechta. Now the columns beside a sefer can be kept for
  any shelf it stands on (`girsa_app::gedolah`, `personal/mefarshim.json`), and
  a sefer on that shelf opens with them.
  **A class is a commentator** — `girsa_corpus::commentator::key_of`, the
  register's own key, so `רש"י` and `רש״י` are one man and nothing is matched
  on a title — looked up on each sefer among what the corpus places *on* it.
  **A corpus is a shelf**, nearest first, so Shas and Tanach differ and so may
  one seder; no list of which categories are a corpus was typed.
  **Greyed, not deleted**, in the two places it means something here: a
  commentator with nothing on *this sefer* is a struck chip on the strip over
  the columns and **stays kept** when the reader keeps again from there, and a
  column with nothing on *this line* stays put and dims.
  A tab keeps its own copy of what it was opened with, and a sefer already open
  is gone to rather than re-opened with columns the reader shut.
  Four mutation-table rows, each broken by hand and seen red; the window half
  is held in a browser against a pretend shell, and seven of those checks go
  red with the strip and the pane broken.
  **Left, and why the box is not ticked**: the issue's clause that the chosen
  set *rides in the Source Packet* is a field on a cross-repository contract —
  STOP AND ASK (BUILDER.md §0.1) — and was not made. Its item 5 (nikud, theme,
  fonts as toggles of the desk) was already window-wide settings and was not
  touched. A mefaresh with no author in the catalogue cannot be kept.
  **Not verified**: the Tauri window was not opened, and the classes have met
  the fixture shelf only — how a real catalogue's authors group is unmeasured.
  The word *desk* is taken (`Session::desks`), so the code says `gedolah`.

- [~] #46 the authors the corpus names, as people. **Register landed**
  (`girsa_corpus::commentator`, MCP `commentator` / `commentators`): key is
  `girsa_hebrew::normalize` so `רמב״ם` and `רמב"ם` are one man and `רמב״ן` is not,
  dates come from `girsa_corpus::era` (a life: earliest start, latest end),
  attribution is a field with the qualifier as written, and ordering is year → era
  → name with the undated last. Per-anchor (*who is on Berakhot 2a*, with a person
  per class) and the timeline surface are filed (comtai #10, #11).
  **The whole register is one list**: MCP `commentators` with `on` left out
  answers everybody in that order, each row carrying the base seforim that person
  comments on, a stretch at a time (`limit`, `from`, as `concordance` does) with
  the unnamed commentaries counted. Until then the ordering existed and no
  surface could ask for it. **A name with no place is said to have none**: an
  author on works that declare no base text has no entry, and `commentator` used
  to say of him that the corpus does not name him. `Register::unplaced` keeps
  such names, the refusal says he is named and on which works, the whole list
  counts them (`named_with_no_place`), and no place is read off an `X on Y`
  title. A man who has an entry still does not list his works that declare no
  base, and a work with neither an author nor a base is counted nowhere. **The
  timeline is in the window** (18 December): the shell command `commentators`
  hands `view::CommentatorsView::of` to `TimelineView`, a docked column opened
  from the toolbar or `Ctrl+Shift+O`, with the filter, the undated last, the
  anonymous/unplaced foot, attribution doubts as written, and every base sefer
  opening through `openFound`. It is held by
  `the_people_are_told_in_order.rs` (Rust DTO over the fixture) and
  `timelineview.test.mjs` (names, years/era, filter, doubt line; Node only);
  the browser shim reads `/dev/commentators.json` if present and otherwise
  shows an empty register. **Still open**: the map, which needs places the
  corpus does not carry. **Not verified**: the size of an answer on a real
  catalogue, there being none on the machine it was written on; the Tauri
  window was not opened.

- [~] #52 what is written of an author, and who wrote it. **The lookup
  landed** (`girsa_corpus::biography`, and a `biography` field on MCP
  `commentator`): a `biographies.json` at the corpus root, joined to the
  register by the register's own key, so the two spellings of one man find one
  entry and a name one letter away finds none. Every answer carries the
  **source** the words came from (the entry's own, else the file's) and the
  **version** of the file they were read out of; a file that cannot give both
  for every entry is refused whole rather than answered from in part, and so is
  one with two entries under one name. *No file*, *a refused file* and *a file
  silent about this name* are three answers and none of them is an empty text.
  Three mutation-table rows. **The author of a base text can be asked**
  (18 December): a standalone MCP `biography` tool asks the file by the
  register's normalized key without requiring a register entry, and reports
  `registered`; the Shulchan Arukh's author, whom `commentator` refuses, is
  told from a test-written file. **Left, and why the box is not ticked**: no
  biographies ship and nothing imports Otzaria's, so on every shelf today the
  answer is `no_file`; the window does not show it. **The file is cached by
  path**: `biography::answer` parses it once per unchanged metadata stamp and
  re-reads it after an edit, replacement or removal, held by
  `a_replaced_file_is_read_again_on_the_next_question`. On 18 December the
  standalone tool and the base-text author test were carried in the working
  tree; the ledger already said they were open.
  **Not verified**: the issue itself was not read (the list's one line and
  `triage.csv` were), so *versioned lookup with provenance* is this entry's
  reading of it, and the file's shape has met no real collection.

- [~] #22 the grab-bag, item 5 of 7 only: a Hebrew `.txt` off DOS is read as
  its letters. Windows-1255 was already written out; CP862 was not, and a DOS
  file read as Windows came back as punctuation — `ספק` as `'"—` — with no
  `U+FFFD` in it. `import::mine::decode` chooses between the two by which
  alphabet the bytes are spelled in and records `cp862` on the work.
  A file kept in visual order — the order the screen drew it — is told by its
  final letters opening words instead of closing them and **is turned round**
  (`turn_visual`, keeping letter points and Latin/digit runs forwards), with
  the work's edition saying it was turned. ISO-8859-8 is told from windows-1255
  by its own punctuation and decoded with it. **Item 4 landed 19 December**
  (`girsa_app::measure`, MCP `shiurim`): length and volume convert across the
  traditional ratios under both R. Chaim Naeh and the Chazon Ish, each answer
  names its opinion and source, both are shown when no opinion is given, and a
  length is refused as a volume rather than silently divided. Held by
  `shiurim_are_told_with_their_source.rs` (5 tests) and
  `shiurim_are_told_with_whose_opinion.rs` (1 over the wire), with two
  mutation-table rows. **Left**: items 1–3, 6 and 7 are untouched; the kezayit
  is deliberately not in the table because its published values are not one
  ratio of the anchors. **Not verified**: the turning met synthetic lines only;
  mirrored brackets in a visual line are not handled, and it has not run on a
  real shelf.

- [~] #47 two places somebody called parallel, side by side. **The relation
  was in the tree and nothing produces it**: `parallel-to` is an edge kind with
  provenance, the repair layer corrects it like any other link, both ends are
  re-resolved, and the shipped `girsa` lens shows it. No importer makes one
  (`EdgeType::from_sefaria` types a row as commentary, quotation, paraphrase
  or `references`), and nothing here reads two texts and decides they echo
  each other, so a parallel today is a link the reader drew or retyped.
  **The comparison landed** (`girsa_app::parallels`, MCP `parallels` and
  `compare`): given two refs it answers both places as they stand today, with
  their words and whose claim joins them, only when the graph holds a
  `parallel-to` link between the two that the reader has not rejected.
  Otherwise it refuses and says which it was: nothing joins them, links join
  them and none says parallel (naming what they do say), the claim is
  rejected, a place is gone, or both refs are one place now.
  **Never on the words**: the first line of Berakhot and the first mishnah
  share four words in a row and an untyped link, and are refused; the same two
  places open once somebody says parallel, and are refused again when that is
  taken back.
  **A comparison is its pair of refs**: asked again after upstream folded one
  place into its neighbour and pushed the other down a se'if, it opens where
  the words are and says each ref has moved. A place upstream deleted is
  refused by name, and the se'if now standing at its address is not compared
  in its place. The graph is asked from both places, so the answer is the same
  on a shelf whose landing index was never built.
  On the window's model a comparison is a tab of two columns, neither
  following the other (`Compared::seat`).
  Held by `shared_words_are_not_a_parallel.rs`, sixteen tests, where the shelf
  that changes under a claim is imported twice by the test; over the wire by
  `two_places_are_compared_over_the_wire_only_once_somebody_says_parallel`;
  and by nine mutation-table rows, the seven new ones each broken by hand and
  seen red. A drawn claim the reader rejects is refused as `Rejected` from both
  directions, the lane drops it, and undrawing it leaves the rejection standing
  (`a_drawn_parallel_the_reader_rejects_...`, 18 December); F22's fix in
  `Repairs::drawn` is what makes every record on a drawn pair replay.
  **Left, and why the box is not ticked**: no parallel is generated. The issue
  asks for our own echo detection, which needs a corpus and a judged sample to
  measure false parallels against, and its acceptance pair, Shemot 20:1 and
  Devarim 5:4, is not a verbal echo, so it needs an editorial claim or a
  ruling; `Method` has no value for a claim an algorithm made. The window
  cannot ask for a comparison: `seat` has no shell command and no button,
  which waits on #38. The pair in the Source Packet is a field on a
  cross-repository contract, STOP AND ASK (BUILDER.md §0.1).
  **Not verified**: a real shelf, where one place can carry many claims and a
  claim can be a run of segments; the Tauri window.

- [~] #21 hash-verified library updates: what is built is what makes an update
  safe to stop, and nothing yet goes looking for one. The issue asks for three
  things over a hash check: *delta, daily, offline*.
  **The hash check** landed 30 November (`b5bdd4a`, `e452248`, `e58a061`): an
  archive is unpacked only while it is the one whose sha256 was recorded when
  it was downloaded, and an archive with no record, or a record with no
  archive, is refused and not fetched over. Four mutation-table rows.
  **An update that can be stopped** landed 1 December. Read first, and
  `tools/build-a-shelf.mjs` had no update in it: a library was a folder with
  something in it and a step was a file with a date in it, so with a newer
  archive on the disk the run said *already unpacked*, said *already done*
  five times and ended on *Done* over the shelf it had found. The same yes
  was said of a third of a library left by an unpacking that stopped. Now the
  archive is unpacked beside the library and renamed into its place when it is
  whole, with a record of the archive it came from (`otzaria_latest.done`); a
  tree with no record is unpacked again; an unpacking that fails leaves the
  library that was there. Each step's marker names the library it was done
  for, and a step done for another library runs again. Each step writes
  `<step>.started` before it runs, so a run that stopped leaves a shelf that
  the next run, and `--dry-run`, describes step by step: done for which
  library, or begun and not finished. `--tools <folder>` runs binaries that
  are already built, and refuses before the first step if one is missing.
  `girsa-companions` was the one step that wrote its output in place, and
  `Shelf` passes over a line of that table that will not parse, so a stop in
  the write was a shelf with companions beside some seforim and none beside
  the rest; it goes beside and renames now.
  Held by `an_update_that_stopped_says_so_and_the_shelf_still_reads.rs`:
  six tests over the real tool and one over the real `girsa-companions`, all
  seven watched red first, and five
  mutation-table rows, each broken by hand and seen red in the test that
  names it. After a stop at each of the five steps the fixture shelf opens
  with every segment it had.
  Two more tests in that file hold the fetch, which the seven put on the disk
  by hand: the tool's one request is answered from a checked-in file,
  `crates/girsa-app/tests/stand-in/otzaria-release.response.json`. An archive
  that arrives whole is on the disk byte for byte with a record of its length
  and hash that the next run holds it to, and one that arrives a byte short
  of its `content-length` leaves no archive, no record and no library. Each
  was watched red with its guard broken by hand; neither has a mutation-table
  row. What answers is not a server, so no connection, redirect or TLS is
  under them, and nothing yet fetches a newer archive over an older one.
  **Left, of the three**: *delta*, nothing compares a release with what is
  here short of fetching all 1.28 GB of it, because the release publishes no
  hash; *daily*, nothing runs on a schedule, and a newer archive is asked for
  by removing the old one and its unpacked library by hand; *offline*, an
  archive carried in by hand has no recorded hash and is refused, on purpose,
  since taking the hash of whatever is there is the check this issue removed.
  **Not verified**: the five steps in that file are stand-ins that only say
  they ran, except `girsa-companions`, so what each real step leaves when it
  is stopped inside its own writing is that step's to hold. The importer
  writes every file beside and renames it. The link importer still rewrites
  its shards in place, but now invalidates every derived cache before the
  first shard is touched, so a stop leaves the incoming half unknown and no
  built marker over half-written shards (F19, `95681f30`); the shelf build's
  `.started` marker still names an unfinished links step. A library given by
  `--otzaria <path>` and OtzarLib's clone have no recorded hash, so a change
  to either is still not seen. The window does not say a shelf is between
  two libraries. Nothing was downloaded, so the path that brings a newer
  archive to the disk was not run, and none of it has run on a real library
  or on Windows.

- [~] #45 the sources a commentary quotes, as live references. The issue is
  five things: the quoted references of a unit kept as a property of it, the
  linkifier promoted from the reader's own writing to the corpus, an index
  from a source back to who quotes it, a reference that follows its source
  when the source moves, and the reference riding in the Source Packet.
  **The far end follows** landed 30 November (`dae88e9`, `463fb89`,
  `e2fa2ab`): a row of the links panel names the place at its other end where
  that place is now, after upstream folded it into its neighbour, cut it up
  or put a se'if above it, and a place upstream deleted is listed under its
  sefer alone, says so, and cannot be opened. `Shelf::moves` answers it
  without opening the far sefer.
  **The words of the line** landed 1 December. A mekor a commentary writes
  in its own text was ink: the graph knew the same thing as one row among
  forty, and nothing joined the two. `girsa_app::quoted::in_the_words` reads
  the line by linkify's three rules, with its brackets opened, and keeps a
  citation only where a link of the same line already lands inside the
  address it spells; what it answers is that link, on those words. So the
  rule that the corpus is never linkified by its words alone stands, and
  `Line::of` and its test are untouched: a mekor no link stands behind stays
  ink, and so does one whose only link the reader rejected. The words are
  held against the name the link was written with and answered with where
  the place is today. Pushed one down, it is followed, and the answer says it
  `moved`, because the address in the words is another se'if's now. Deleted,
  it is listed, says `gone`, and opens nothing. A citation of a whole siman
  or daf lists every place held inside it and chooses none. MCP `links`
  carries it as `quoted`, counted in the text `read` hands out, and says
  `quoted_read: false` on a corpus with no lexicon.
  **The chain follows as well.** Read as a sibling of the panel and found
  not to: a hop printed the address its row was written with, so a chain ran
  through `1:3` after `1:3` had become other words, and through the
  neighbour of a deleted se'if. `Names::of_stored` names a place out of the
  graph where it stands, and the chain panel's rows, `girsa-chain` and MCP
  `trace`, `path` and `fork` read it. A hop onto a deleted place stays in the
  chain with no address; in the window its button is disabled and it is not
  asked for its words.
  **A fork's sides and witness follow too.** The two sides of a fork and the
  later witness that quotes both go through `Names::of_stored`; a deleted side
  says `gone` with no address, a side pushed down follows its new address, and
  a deleted witness says `gone` and is named on the fork. Held by
  `a_fork_side_or_witness_that_moved_or_was_deleted_is_named_where_it_is`.
  Held by `a_quoted_source_in_the_words_is_a_live_reference.rs`, fifteen
  tests, and `a_mekor_in_the_words_is_told_with_where_it_leads.rs`, four;
  nine mutation-table rows; and four checks in the window's chain test. Every
  guard was broken by hand and seen red in the test that names it, and the
  chain was watched printing the stale address before it was changed.
  **Left, and why the box is not ticked**: the window does not draw a quoted
  mekor in the text. `Line::of` draws a page with no links in hand, reading
  a commentary's whole shard to draw one is a cost nobody has measured on a
  real shelf, and a new window surface waits on the ruling about the window
  like the others (item 4 of the ordered plan). The quoted references are
  not a stored property of a unit: they are worked out from the line and its
  links on each ask. The index from a source to who quotes it is
  `inbound.jsonl`, as it was, and nothing was added to it. The packet field
  is a Source Packet change, which is STOP AND ASK. A mekor that names two
  seforim stays ink even where the line's links would settle which. A mekor at
  the end of a sentence is read (F21, `95681f30`), and a pin on a link the
  reader drew comes back after reopening (F22, `95681f30`). The walk of a chain
  past a moved place runs in the names the rows were written with and was not
  changed.
  **Not verified**: none of it has met a real corpus, so how many of a
  commentary's written mekoros a link stands behind is unmeasured, and so is
  the cost of asking every far sefer of a long chain where its places are
  now. The window's change was type-checked and its two decisions checked
  under node; `eyes`, which would press the disabled button, was not run.
  The issue itself was not read: its five items are from the notes of the
  session that read it on 30 November.

## D — Needs a real shelf (about 15 GB and the network)

- [x] #20 corpus-based typo detection. **Landed 19 December in 904d69ce.** The queue still never writes text: every finding is a question in `personal/suspects.jsonl`, declining one leaves the correction layer at zero. Added context verification (`Suspect::verify_context`) over words two tokens either side of a first place, a persisted `context: Option<bool>` that is `None` when unchecked, page ranking that moves agreed rows up and disputed rows down, more edit classes (`split`, `final`), and `girsa-suspects` now prints how many candidates were context-checked and how many agreed with every run. Held by the expanded queue integration test and suspect unit tests. **Not yet**: no full real-corpus run in this pass; split/final detection is a class in the model, not every one produced by the one-edit walk.

- [ ] Not started: #18 plugins, #50 lanes. #18 and #50 are named in *What I would drop* in
  `docs/PLAN-2026-12-17.md`; #19 (embeddings) is closed as answered there and is
  off the open lines. Ordered plan items 18, 19, 20.

# Done — the ledger, clustered

## The corpus and the shelf

- [x] #16 re-ingest Otzaria (stale shelf). **Landed 18 December.** The union
  shelf is built and measured: 9,040 files → 8,743 works (8,623 Otzaria —
  5,806 from the 2024 mirror and 2,817 from the maintained 17 December release —
  plus 120 OtzarLib), imported as 9,324 works, 5,639 shared with Sefaria, 3,104
  Otzaria-only and 581 Sefaria-only; 4,558,236 links over 6,740 shards. Every
  work now carries its own source through `versions.json` and `read_otzaria`
  looks up `Library::version_of`, so OtzarLib's private-use terms are not
  absorbed into Otzaria's no-licence declaration; the build script writes the
  declaration when it unpacks a release. `docs/the-libraries.md` records the
  release asset table, the daily cadence, the `lines_snapshot.db.zst` ruling
  (not an import path: `.txt` stays the truth per spec §4.1) and the source-level
  licence flags. `docs/shelf/README.md` records the per-edition counts. A
  metadata-only re-catalogue of the real corpus (9,324 re-catalogued, 0 missing)
  carries the versions onto every Otzaria work; two new tests in
  `a_library_says_what_it_is.rs` hold per-file terms and a broken
  `versions.json`. `shelf.sh lock-check` still passes the same manifest hash.
  **Not claimed**: no public distribution is being made, and the source-level
  flags still need a file-level review before any text ships.

## The gate, the ledger and the documentation

- [x] #82 the command surface is named in tests and the adapter half is driven.
  Landed 19 December: `app/src-tauri/src/adapter_tests.rs` calls the real
  `#[tauri::command]` functions with the `tauri::State` a window holds, against
  `girsa-fixture` (`index` feature) on a fresh personal layer per test: settings
  and keys, buffers, desks, saved queries and folders, notes and marks,
  arrangement, source sheet, citations, links, chain walks, mefarshim, reading,
  search chips and scope, rungs, kept mefarshim, corpus choice, the OCR queue,
  the semantic lane, scans and their refusals. Each asserts the returned shape
  or the refusal code the window matches on.
  **The last two closed 21 December.** `lane_embed` takes no `AppHandle`
  parameter now — the lane's job thread reports through `State::lane_events` and
  refreshes coverage through `State::app`, both installed by the setup closure
  — so the command is callable on the mock runtime. The test runs it over a slow
  stub embedder, watches one batch enter the model, asserts a second job is
  refused `AlreadyWorking`, stops it, and pins that exactly one batch ran, the
  claim was released and the `done` event was reported. `check_for_update` asks
  through `State::check_release`, which defaults to `girsa_app::newer::check`;
  the test answers it from `crates/girsa-app/tests/stand-in/github-release.response.json`
  through `newer::release_from` and checks the `Newer` shape, then asserts an
  unreachable answer is refused as `Offline`. `tools/commands-manifest.json`'s
  `unfenced` register is now empty; `node tools/commands.mjs` reports 161/161
  declared-registered-called, 0 unfenced and 53 plumbing.
  **Not run here**: the shell adapter tests need `glib`/`webkit2gtk` and the
  `nix develop` devShell; they were type-checked and run in that shell, and the
  Tauri window was not opened.

- [x] #28 Rust↔TS command boundary generator/cross-check (unblocks safe renames). (Medium)
  Landed 2026-11-08: `tools/commands.mjs` reads the four lists of the same surface
  — the `#[tauri::command]` declarations in `lib.rs`, the `generate_handler![…]`
  registration, the `call<>(…)` sites in `app/src/api.ts`, and the browser shim's
  87 `case "…"` labels — and fails on any disagreement, in either direction, plus
  a duplicate in any of them. They agree today (138 / 138 / 138); nothing checked
  that they did. `--self-test` breaks each list in memory and demands the check
  notice (4/4), so the gate step cannot pass vacuously. `--where <name>` prints
  every site a rename has to touch — 9 for `recent`, including the dev-fixture
  `case` that a shell-only rename would leave behind and that no compiler sees.
  In the gate (`tools/verify.mjs`, two steps) and in the rust job's CI steps.
  Three prose counts had already drifted past the file they described — the
  module doc said "the twelve commands", `ci.yml` said "5,018 lines and all 100
  tauri commands", against 138 in a 6,914-line file — so the numbers are out of
  the prose and the tool prints them.

- [x] #33 resolving test for spec §N / W-needs citations (unblocks #35-class rot). (Low)
  Landed 2026-11-12 in `265cc97`, with #35: `a_citation_names_something_that_is_there.rs`
  reads every comment in the tree for `spec.md §N`, `BUILDER.md §N`, `W<n>` and
  `B<n>` and demands each number exist in the file it names. It found five
  things on the way — `W29`, `W44b`, a `§19` that was in no document, ~90 `B<n>`
  citations whose source file had been deleted, and one `§1.2` of nothing.

- [x] #68 the command layer was one 6,914-line file with `api.ts` as its twin.
  **Landed** as twenty-two domain modules under `app/src-tauri/src/commands/` plus
  `state.rs`, one domain per commit, pure movement, `node tools/commands.mjs` green
  at 140/140/140 after every one (#28 pins the surface, so the split was verified
  rather than trusted). `lib.rs` is 591 lines: the handler list, the plugins, `run`,
  and the two commands that open a corpus. The measurement moved with it —
  `shell-lines` walks the tree now (#72's shape, one split later). (Medium)

- [x] #72 both programs that recount the README counted `#[tauri::command]` in
  `lib.rs` alone, so #68's first move put the number one behind — and
  `tools/readme-numbers.sh` wrote the wrong one back. **Landed**: both walk the
  whole `app/src-tauri/src/` tree, and the rule is tested against a temporary
  tree (`a_command_declared_outside_lib_rs_is_counted`) rather than against this
  repository's current arrangement.

- [x] #35 the false `§12` citations — `5763a92`. Item 13's header was fixed by
  hand in November and held by a test; walking the same sentence found the
  address cited **twice more** in the same crate (*may a program write into your
  own layer*, and the test that asserts it), because §12 is Architecture and
  your own layer is §11. The rule that can be mechanised now is: a
  parenthesised citation on a line naming a subject a reader has been misled
  about must resolve to a section that says it. The half that cannot be checked
  by content (§12's storage sentence mentions *personal layer*, and mentioning a
  thing is not what may be written to it) is held by name, and the test says why
  rather than passing quietly.

- [x] #34 spec.md's own tables are guarded like the README's — `dc01a2c`. §2.3's
  union and Otzaria-only cells carry markers and `girsa-import` reads them out
  of the document instead of remembering `7576`/`978` beside it; §9.3's mode
  count is `girsa_search::Mode`'s variants, recounted. `spec.md` is in `PAGES`,
  so any marker in it must have a measurer — this tree's, a program the gate
  runs, or `MEASURED_ON_A_SHELF`, which holds the only thing a checkout can
  prove about a corpus number: that the program measuring it reads the number
  out of the document.

- [x] #78/#79 the mutation tool's debris, and what it put into HEAD — `a ledger,
  a sweep and a gate that refuses`. `tools/mutation.mjs` restores in a `finally`,
  which covers a throw and not a signal, and a killed run left two guards broken
  in the working tree; `git add -A` then published them (`if false =>` in the
  read-only MCP door, and the importer's `lexicon.tsv` write). The checker that
  would have caught it was right all along — `check-coverage.mjs` names the
  missing guard — it had simply been run on a tree that changed a minute later.
  So: a ledger of original bytes under `tools/.mutation-in-flight/` (gitignored)
  written before the first break and swept at the next start, `--restore` to do
  only that, handlers for `SIGINT`/`SIGTERM`, a `--self-test` that proves the
  restore in a scratch directory (a gate step, because this code only runs when
  something has already gone wrong), and `node tools/verify.mjs` now refuses to
  gate a tree holding a ledger. Not fixed: a person can still run the gate and
  then mutate the tree; a pre-commit hook is a tooling decision, not this patch.

- [x] #32 the audit volumes are history, and their conclusions are a page —
  `audit/README.md`. Four documents, ~165 KB of narrative that nothing ran and
  nothing cross-checked, replaced by 2–3 conclusions each: the performance
  audit's *two findings were one story* and its lanes; the correctness audit's
  *the seams between two processes and the paths a guard does not reach*;
  the graded audit's *a diff, not a verdict*; and lamdan's §3, which is worth
  keeping because it was right and it is now fixed. Each section says which of
  its conclusions still stands. The doc-link walk now enters `audit/` as well,
  because a directory the walk does not enter is unchecked links.
  **The fifth volume went on 1 December.** `AUDIT-lamdan-2026-08-30.md` had
  stayed at the root because its items were open issues and tests cited it by
  number. Its thirteen numbered items (#23 to #35) each have an answer in the
  tree, so it is a section of `audit/README.md` with a row for each: ten fixed
  and held by a test or a gate step, and three answered in part, with the part
  that is not said in the row (#26 the feature gate declined, #27 the header's
  *Nothing is decided in this crate*, #30 a document no row names). Comments
  cite a row as `lamdan item N`. `a_citation_names_something_that_is_there.rs`
  refuses a number the table does not have, a row that does not say where it
  stands, a volume the page calls history that is still in the tree, and a
  comment that names a volume by its file; six comments did, and one coverage
  row breaks the table to prove it. **Not verified**: whether #29, #30 and #31
  are closed on GitHub, which was not looked at. The three items about the seam
  (#36, #37, #38) are not retired; they stay open below.

- [x] #26 the leaf, and the three copies of one list — `WRITES`. The audit asked
  for a re-framing and a feature gate. The re-framing is in the crate header: the
  third surface, the only one nothing in this tree calls, the cost of that said
  out loud. The feature gate is *declined*, recorded rather than omitted — it
  would put ten tools and their tests behind a flag nobody sets, which is the
  vacuous gate the tree names elsewhere. What was actually wrong in the crate was
  smaller and worse: **ten write tools written out three times** (the catalogue's
  second half, the door's alternation, the refusal test's table) and described as
  *three* in two headers. `tools::WRITES` is the list now; the door reads it, the
  catalogue is built from it, and a test compares the two catalogues — the
  difference *is* `WRITES`, in both directions, as a comparison rather than a
  fourth copy. Its weight claim did not survive `cargo tree`: the lane and the
  index belong to default members.

- [x] Found and not filed, the docs and tooling ones (`FINDINGS.md`) — all
  done: F5 `docs/architecture.md` §7's mode table was right by hand and held
  by nothing; F7 `tools/readme-numbers.sh` wrote padded numbers on macOS; F8
  the window's tree-walking test failed in a checkout with `.ink/` worktrees;
  F10 `girsa-index build` failed on a personal layer with no seforim of the
  reader's own in it, after indexing everything else; F13 `docs/coverage.md`
  counted in words and a dozen of the words were stale; F14 the terminal said
  *1 results*.

- [x] #29 the order the shelf is built in is the program's — `45aaf0f`. Four venues
  restate it and `the_shelf_build_order_is_written_once.rs` holds each to
  `tools/build-a-shelf.mjs`, in sequence. Ticked 1 December on the commit and a green
  run; the box had been left open when it landed.

- [x] #31 the companions list could be short with nothing saying so — `053162c`.
  `a_shelf_built_by_the_documented_step_offers_the_graph.rs` runs the documented step
  on a fixture shelf and names a sefer no schema declares. Ticked 1 December, as above.

- [x] #30 the document gate reached two documents — `6c3b8c1` added four coverage
  rows, two of them guards that are lines of prose. **And the ledger itself**, 1
  December: this file listed six finished issues as open and four partly finished ones
  as untouched. `the_plan_says_each_thing_once.rs` refuses an issue that has an entry
  of its own and also stands on an open line, and refuses an unfinished item that the
  ordered plan leaves out. It does not know whether a ticked box is true: a commit that
  closes an issue and ticks nothing still gets past it, which is how these three boxes
  stayed open.

- [x] #12 the OCR harness kept its own copy of the normalizer — `e2862d0`. It cannot be
  deleted, because the harness is node on a machine that may have no cargo, so
  `the_ocr_harness_normalizes_like_the_crate.rs` pins the copy to the crate. Ticked 1
  December on the commit and a green run.

## The startable cluster (B), 18 December

- [x] #87 the shell lane of the gate was red at HEAD from two unused imports
  in `app/src-tauri/src/lib.rs` (`HashMap`, `Opened`). Removed in `95681f30`;
  shell clippy/fmt were run against the tree.

- [x] #80/#89 the shelf unpacking. `unzip` in `tools/build-a-shelf.mjs` now
  chooses candidates by extension, gives each child a UTF-8 locale so a Hebrew
  folder name survives bsdtar (#80), and keeps each candidate's stderr out of
  the transcript until every candidate has failed (#89). `rar`/`unar` are among
  the candidates for #91. Held in `the_shelf_build_order_is_written_once.rs`.

- [x] #90 the shelf build asks the maintained `Otzaria/otzaria-library` through
  the GitHub releases API instead of the two-year-old mirror's `latest` tag,
  checks `otzaria_release_provenance.json` (sha256 and size) before unpacking,
  deletes a partial download, and records the release in the lock and docs.
  The stand-in answers the API and archive from checked-in files.

- [x] #91 `--otzarlib` detects Git LFS pointer files and refuses instead of
  laying out 133-byte pointers; RAR5 archives are extracted with `unar`, and
  `tools/lay-out-otzarlib.mjs` reports skipped non-`.txt`/`.docx` kinds.

- [x] #93/#92/#88 the §2 numbers are now a measurement of named releases: both
  Otzaria releases plus OtzarLib, collapsed to 8,743 works by the union tool,
  give 9,324 union works, 5,639 shared with Sefaria, 3,104 Otzaria-only and 581
  Sefaria-only. The maintained release's different segmentation is handled by
  the union shelf rather than changing the URL alone; `spec.md` §2, the lock and
  `girsa-import`'s checked counts agree (`9324 = 5639 + 3104 + 581`).

- [x] #86 equal scores now have a total order in the index: a custom Tantivy
  collector (`ByScoreThenIdComparison`) orders equal scores by parsed
  `SegmentId` work and numeric dotted ordinal, so a page boundary cannot show
  one row twice and miss another. Held in
  `a_word_and_every_place_it_is_said.rs`.

- [x] #84 the same word typed twice is one word in every mode: plan, regex
  parse and scan oracle dedupe repeats in first-seen order, with parity held in
  `every_mode_agrees_with_a_scan_of_the_same_words.rs`.

- [x] #85 the update fixture zip declares Unix (host byte 3) instead of MS-DOS,
  so unzip decodes its Hebrew names as UTF-8 on Linux.

- [x] #83 `spec.md` §14 now names the three sanctioned network uses (corpus
  update, model download, release check) and `tools/offline.mjs` fences all
  three and the local-only fixture/harness paths.

- [x] F19–F22 fixed beside the cluster: link-import invalidates derived caches
  before the first shard (`95681f30`); CI packs `girsa-companions` (F20); a
  citation ending in `.`/`;`/`:` reads (`citing.rs`); a drawn link's pin and
  other records replay on reopen (`Repairs::drawn`). Tests: `a_stopped_link_import_never_leaves_a_built_marker.rs`,
  `the_shelf_build_order_is_written_once.rs`, `the_links_on_this_line.rs`,
  `the_data_is_wrong_and_you_can_say_so.rs`.

## Corpus, import and the shelf

- [x] #24 byte-exact re-import matcher — **verified held**: `296e4ad` compares
  through `normalize`, so a nikud edit costs no name.

- [x] #69 the lexicon holds Sefaria's spellings, not the reader's: `brachos`,
  `rambam hilchos teshuva`, `mishnayos peah`, `shulchan aruch orech chaim` all
  come back unresolved against the shipped `corpus/lexicon.tsv` (measured, #63).
  **Landed** in `girsa_corpus::lexicon::reader_spellings`, applied by
  `build-lexicon` rather than to the shipped file: substitutions to a fixed
  point plus the Rambam prefix, with a negative test that `Bava Basra` makes
  nothing.

- [x] #67 A6 the catalogue as a list a reader can take away: `girsa-shelf
  corpus personal list` writes one line of CSV per sefer, the reader's own
  included, from `girsa_corpus::listing`. A field the catalogue does not state
  is blank. `shelf` is where the bookcase stands the sefer, read off the same
  tree the window draws (`Shelf::standing`), so a move shows in the list, and
  the rows are in the order that tree is read, not the order of the index. `list <file>` writes the file itself, with a byte-order mark in
  front so that Excel reads the Hebrew; with no file the same lines go down
  the pipe unmarked. Held by `the_shelf_is_a_list_you_can_take_away.rs`, which
  runs the binary over the fixture shelf. **Not verified**: it has not run on
  a real shelf, and Excel was not there to open the file. The box on the issue
  is not ticked; `gh` was signed out.

## Search, words and places

- [x] #17 a word and what it wears, and a word that was typed wrong.
  **Endings** (`girsa_search::endings`, `Rung::Endings`): `כתב` reaches `כתבו`,
  `ספר` reaches `ספרים`, a typed `ספרים` reaches `ספר`. A closed table and
  three floors, not morphology — §9.4 stands and the root rung is still
  deferred.
  **Spellings** (`girsa_search::spellings`): every `ו` and `י` inside a word at
  once, where `girsa-hebrew`'s rung moved one — `דבר` reaches `דיבור`. A `ו` is
  never a `י`, and a word of two letters is neither end of it, which is
  narrower than it was, on purpose (`יום` reached `ים`).
  **The three meet on one word** (`Rule::Shaped`): `והכוהנים` answers `כהן`.
  One alternative where there were eight, so a Smart phrase of four words
  answers where it was refused.
  **A sixth mode, Mistyped** (`girsa_search::mistyped`, `--mistyped`): one
  mistake a word forgiven — a letter for one that sounds like it, or two the
  wrong way round — and nothing else. Not a rung, never applied by Smart;
  offered with its count on a literal zero. **This amends spec.md §16** (6,
  and a new 6c): the ruling was delegated with the work.
  **Count-reporting, in the window**: what a search did crosses as data
  (`bar::Note`) and the window says it in its own words, with *[exact form
  only]*. It had been drawing every Smart search as *the action failed*.
  Five mutation-table rows between them, each broken by hand and seen red.
  **Not verified**: none of it has run on a real shelf — the cost of the wider
  patterns and how much they drown are unmeasured — and the Tauri window was
  not opened; the window half is held by a browser against a pretend shell.
  Otzaria's *slop of two* in its fuzzy mode is not taken: how the words stand
  is a chip here. Closed on GitHub 21 December 2026.

- [x] #2 search recall/pagination/identity bundle, #3 stale races/blocking, #7
  validation consistency — all three closed 2026-08-27; the audit's successors
  live in this plan (`#59`–`#62`).

- [x] #62 unbounded regex bound — `378c781`. `Query::parse` checked what a pattern
  said and never how much of it there was; `MOST_PATTERNS` (16) and
  `MOST_PATTERN_CHARS` (200) are refused rather than trimmed, and the automaton
  size limit that is tantivy's is named in the module docs so nobody hunts for it.

- [x] #48 a word and **every** place the shelf says it. **Engine half**
  (`girsa_search::concordance`, `girsa-index concordance`, MCP `concordance`): no
  second store was needed — the term dictionary is `form → segments`, and one term
  in address order is that map read out (975 places for `כארי` in 457 seforim off
  the 5M-segment index, 0.25 s). Not a search: it does not rank (all hits matched
  the same form), does not page (a bounded list says it was cut), and does not
  widen (`כאריי` is one letter from 975 places and answers zero).
  **Window half landed**: highlight a word, `Ctrl+Shift+A`. The word is lit in
  every sefer on screen and a column beside the reading lists the places — the
  shelf, or the sefer in front of you — and a place that is opened lands on the
  word. Three things had to be true for that and were not:
  the page and the list have to mean the same word (`girsa_app::inside::said`
  asks the index's own tokenizer and never looks inside a word; a test in
  `girsa-mcp` holds the two to each other for every word of every fixture
  sefer); the word has to be read off the **sefer** and not the page, which by
  default draws `אלקים` where the shelf says `אלהים` (`inside::written_at`); and
  the marks have to follow the reader (`PaneView` keeps the places and paints
  lines as they load). Two defects in the half that landed on 25 November went
  with it: a match that was the whole of a run got no mark, and a match across
  two runs was marked in the first only. Neither could be seen from `app/test`,
  which has no document, so `eyes` now runs `pane.ts` and `concordanceview.ts`
  in a browser against a pretend shell (25 checks; 6 of them go red with the
  old `cutRuns` and `paint` put back).
  Not done, and said: the Tauri window itself was not driven — the shell's three
  commands are type-checked and their arguments cross-checked, not run — and
  nothing here has seen WebKit.
  **The acceptance, past 500 places** (28 November, after reading the commit
  back): *lists every occurrence* was not true of the issue's own example. The
  list stopped at 500 with no way on, the 500 were the search's top-ranked
  rather than the first, and the page stopped lighting — and landing on the
  word — after 500 places in a sefer. Now an answer is a stretch of the list in
  reading order and `from` reaches the next one (window *more*, `--from`, MCP
  `from`), cut by walking the seforim in order rather than off ranked pages;
  `inside::said` marks every place; and the find bar and the concordance each
  keep their own lit places instead of wiping each other's. Pinned by a walk of
  1,350 places through three seforim, by `said` over 1,502, and by seven more
  checks in a browser. Still narrower than it sounds, and in
  `docs/record/the-shelf-and-the-search.md`: a place is a line, the seforim are
  in slug order, and only the keyboard opens it.

- [x] #74 nav asks the wrong questions twice — `7b7ff4d`. `bare_place` reads
  Hebrew numerals through `girsa_ref`'s reader (strict enough that a word that
  merely sums to a number, like `ייחוד`, does not become a "which sefer?"), and
  `Nav::Several` carries `unread` so one ambiguous member no longer sinks the
  whole list: the refs that resolved are answered, the rest is named, three ways. (Low)

- [x] #51 *in this sefer*, and *these words and not their near forms* —
  `mekoros::Asking`. Whole-word as a *rung* turned out to be here already (the
  matching chip's `the word` is `Match::Word`, and it is the default); what was
  missing was the **phrase search** saying it. `where_from` took four positional
  arguments and had no way to hear either question, so a Sources panel was
  offered near matches it had not asked for and could not turn off. `Asking`
  carries `except`, `scope`, `whole_word` and `limit`; `whole_word` stops the
  ladder and `Found.as_typed` makes *these words are in no sefer* a different
  sentence from *too long to widen*; `scope` narrows through the same `Scope` the
  window's chip builds, with `except` applied on top. Reached from three
  surfaces in this repo — `girsa-index --in/--whole-word`, the MCP tool's `in_`/
  `whole_word`, and `POST /where-from`'s `in`/`wholeWord` — with a slug that is
  not on the shelf refused rather than searched. What is left is Ksav's own UI,
  in the other repository.

- [x] Features: #63 smart navigation — all four surfaces. `girsa_app::nav` reads
  the address; `girsa_app::meant` answers *which sefer is that name* when the
  lexicon has nothing (folded titles and slugs, the worst word deciding,
  `One`/`Several`/`None` and never a guess); `nav::suggest` is the layer that asks
  the second question **only** where the first was silent, and hands back the
  reader's own line with the name corrected; `Ctrl+G` opens `navbox.ts` over the
  pane, which offers those lines as choices and asks again on a click; and
  `girsa_app::source_sheet` assembles a parenthesised list into one docked column
  (`sheetview.ts`), with each reference that could not be read drawn where the
  passage would have been. 19 tests across the four, and the two unbuildable-here
  shell adapters noted on the issue. What is left is Ksav's half: the combined-block
  insertion that mirrors the sheet.

- [x] #67 F8 the site's reference-jump cases as a regression list:
  `a_place_typed_into_the_box_opens_there.rs` types them into the search
  bar's citation mode (`Citations::look_up`) over a lexicon made by
  `lexicon::from_schemas` from Sefaria's own spellings of three works. The
  three quoted lines, the abbreviations with each gershayim character, the
  numerals and both sides of a daf all open the right segment; nothing in the
  resolver had to change. **Not verified**: the shipped lexicon, where a
  short name can belong to a second sefer and the line becomes a choice. The
  box on the issue is not ticked; `gh` was signed out.

- [x] #67 A4–A5, I5 a sefer's own page and the credits that follow it:
  `girsa_app::book` builds one `BookView` from the work record and shelf —
  identity (author, era, date, topics), edition, provenance, licence, segment
  and page counts, OCR/proof status and your corrections, where it stands and
  the file it came from, the reader's own note kept in
  `personal/book-notes.json`, and a Sources & credits list generated from the
  catalogue record. The same generated `Credit::lines` feed the print sheet and
  the `.docx` export header, so the panel, the sheet and the export cannot
  disagree. The window opens it from a shelf row's info glyph or a pane's
  *About this sefer* button; only the note is editable, and an unreadable notes
  file is moved aside and reported like the other personal stores. Held by
  `bookview.test.mjs`, the `book` unit tests and the shell adapter tests for
  `book_details`/`book_note`. **Not verified**: the Tauri window was not driven,
  and the browser fixture's page carries only the sample card's fields; writing a
  note there refuses because a browser has no personal layer. The box on the
  issue is not ticked; `gh` was signed out.

- [x] #67 C12 "always open at this page": a declared start page per sefer in
  `personal/starts.json` (`girsa_app::starts`, beside the arrangement and kept
  mefarshim). A pane's `Always open here` button sets it to the current text
  segment or scan page; clicking again on that page clears it back to *last
  position*. `open_tab` and `scan` prefer the declared page over the session's
  remembered position, so the daf being learned opens on its daf even after the
  reader scrolled elsewhere, and a fresh window reads it back. An unknown sefer
  or another sefer's segment is refused (`no-sefer`, `no-such`); an unreadable
  file is kept aside and reported (`unreadable`). Held by the `starts` unit
  tests, the shell adapter test for `start_page`/`set_start_page`, and the
  window suite. The page context menu (C10) offers the same action on a text
  page. **Not verified**: the Tauri window was not driven; the browser
  shim has no personal layer, so setting there refuses and reading answers
  none. The box on the issue is not ticked; `gh` was signed out.

- [x] #67 K6 reduced motion: the stylesheet now honours
  `prefers-reduced-motion: reduce`, collapsing every animation and transition to
  a single instant and disabling smooth scrolling, so a reader whose system asks
  for less motion does not get a shorter animation instead. `styles.test.mjs`
  holds the media query in place. The shell adapter test fixtures are now
  explicitly out of the runtime sentence and Ksav-markup source scans, because
  `adapter_tests.rs` is compiled only under `#[cfg(test)]` and its Hebrew sample
  text and `#ציטוט` assertion are test data rather than a second sentence writer
  or Ksav writer; `the_rules_this_repository_wrote_down.rs` passes 27/27 again.
  **Not verified**: the Tauri window was not driven; `gh` was signed out and the
  box not ticked.

- [x] #67 D2–E3 links grouped by what kind of book is speaking: a corpus-class
  facet over the existing link rows, derived from each work's own taxonomy
  (`girsa_corpus::taxonomy::class_of`, `CLASSES`) and never hand-tagged per
  edge. The fourteen classes plus `other` have a deliberate order (commentaries,
  targumim, Tanakh, Mishnah, Tosefta, Talmud, Midrash, Halacha, Responsa,
  Kabbalah, Chasidut, Machshava, Mussar, Siddur), and the links panel draws a
  class header with its edge count above the existing sefer groups, so a daf
  with hundreds of edges can answer *which kinds of sefer are talking about this
  line* before *which sefer*. The sefer grouping and inline words are unchanged
  inside each class; a targum is its own class even where the shelf files it
  under commentary, a declared/shelf commentary is `mefarshim`, and an unfiled
  work is `other` rather than dropped. Held by the taxonomy class tests, the
  `links.test.mjs` grouping checks, and the wire test. **Not verified**: the
  Tauri window was not driven, and the browser fixture's sample rows have no
  class field so they all fall under `other`. The box on the issue is not
  ticked; `gh` was signed out.

- [x] #67 D4 the commentary a reader pins first: `personal/pinned.json` maps a
  base sefer to one commentary (`girsa_app::pinned::Pinned`, written before
  memory moves and moved aside with `Code::Unreadable` if damaged). `pin_mefaresh`
  takes the line the reader is on and a work or `null`; `links` reports the pin
  and moves that sefer's group to the front **after** the lens filter, so the
  preference changes order and never inclusion. In the links panel each sefer
  summary carries a star that pins or clears it; the pinned sefer and its lit
  star come back together from the next `links` answer. A stale pin naming a
  work that has left the shelf is ignored rather than shown as a ghost, and a
  base or commentary that is not on the shelf is refused. Held by pinned unit
  tests, the adapter test driving `pin_mefaresh` and `links`, the wire interface
  and the panel's class grouping. **Not verified**: the Tauri window was not
  driven and the star's pressed state was not clicked in a browser; `gh` was
  signed out and the box on the issue is not ticked.

- [x] #67 C8 the reading ruler: a fixed band that follows the pointer and dims
  everything outside it, toggled from the toolbar or `Alt+R` and persisted as
  `Look::ruler` in the personal session (off by default, per reader and not per
  book). The window's `ruler.ts` owns the overlay and the stylesheet owns the
  band; the settings panel has the same on/off row so the gesture is
  discoverable, and the toolbar button carries pressed state. **Not verified**:
  the Tauri window was not driven and the ruler's pointer feel was not watched;
  `gh` was signed out and the box on the issue is not ticked.

- [x] #67 C3 paper, per-book font and width presets: `Look::paper` is
  `theme` by default (the reader's theme is untouched) plus `light`, `sepia`
  and `night`; the stylesheet owns the three tints and multiplies `--scan-tint`
  over scans in `.scan-sheet::after`, so black ink stays black. The settings
  panel offers the paper tint and four width presets (narrow, standard, wide,
  unlimited) beside the existing measure box. A per-sefer Hebrew font lives in
  `personal/book-fonts.json` (`girsa_app::book_fonts::BookFonts`, written before
  memory moves, damaged files kept aside with `Code::Unreadable`); the book's
  own page shows a font chooser, `set_book_font` returns the page, and the
  opening state carries the slug → font map so each pane sets
  `--hebrew-chosen` on its slot without changing the window's global font.
  Held by book-fonts unit tests, the session paper test, the adapter test
  driving `set_book_font` and restart, and the window's wire/type checks.
  **Not verified**: the Tauri window was not driven and the scan multiply was
  not watched on a real scan; `gh` was signed out and the box on the issue is
  not ticked.

- [x] #67 D3, D5 open a class in panes and peek before opening: each corpus-class
  header has *Open all*, which asks once and names the count, caps the gesture
  at eight seforim, opens them as panes (not tabs) beside the focused pane, and
  lands each at its first linked place; seforim already open are skipped and
  the window says when there are none left. Hovering a sefer group or a row's
  place shows a fixed peek card with its title, reference and up to six lines,
  fetched on demand and cached per place; the card can be clicked to open, and
  nothing opens on hover. Held by the browser helpers' tests (`openAllOf`,
  `peekLines`) and the wire/type checks. **Not verified**: the Tauri window was
  not driven and the peek card's placement was not watched; `gh` was signed out
  and the box on the issue is not ticked.

- [x] #67 F5 save a result set as a folder: the search panel offers *Save these
  results as a folder* on any page with hits, asks for a name defaulting to the
  query, and puts each distinct sefer into that folder through the personal
  layer's `folder_edit` (making the folder if it does not exist). The count and
  folder name are said back, and a refusal goes through `trouble` with its own
  doing (`save_folder`). Held by `hitWorks` in the browser tests, the label and
  hole checks, and the adapter's existing folder coverage. **Not verified**: the
  Tauri window was not driven; `gh` was signed out and the box on the issue is
  not ticked.

- [x] #67 F4 scope a search to one of your folders: the scope panel lists the
  reader's folders as tickable rows with a distinct-sefer count; ticking one
  narrows through the new `find_scope_folder` command (which reduces folder
  places to their sefer, ignores queries and seforim not on the shelf, and
  refuses a missing or empty folder) and the scope sentence and chips name the
  folder's title, so the header says where the search is looking. Unticking
  drops the step. Held by the adapter's scope test, the browser scope helper
  tests and the command-shape checks. **Not verified**: the Tauri window was
  not driven; `gh` was signed out and the box on the issue is not ticked.

- [x] #67 C11 tab verbs: the tab strip already dragged to reorder; it now also
  closes on middle-click, offers *close others* when more than one tab is open
  (sent highest-index-first so every original index stays valid until its turn),
  and shows an *all open books* menu once the strip is longer than a quick scan
  (`TAB_OVERFLOW = 8`). Held by `closeOthersOrder`/`overflowing` in the browser
  tests and the label checks. **Not verified**: the Tauri window was not driven;
  `gh` was signed out and the box on the issue is not ticked.

- [x] #67 B2 the library map: the shelf bar offers a *Map* toggle that draws
  the same `Branch` tree expanded as one zoomed-out map, with the same counts
  and a filter that keeps a shelf whose title matches or that has a matching
  shelf under it (and leaves out the gathered-seforim pseudo-shelf). Clicking a
  map row selects it and lists its seforim in the column beside the map. Held by
  `mapped` in the shelf tests and the label checks. **Not verified**: the Tauri
  window was not driven; `gh` was signed out and the box on the issue is not
  ticked.

- [x] #67 C5 text mode for a scan: the scan's bar offers *Text* to show the
  page's read text beside its photograph, with its OCR/file badge, what read it
  (machine or file text), and a *Copy page text* button that says when the page
  has not been read yet or the clipboard refuses. Correcting a word updates the
  text beside the image too. Held by `pageText` in the browser tests and the
  label checks. **Not verified**: the Tauri window was not driven; `gh` was
  signed out and the box on the issue is not ticked.

- [x] #67 C4 page images on demand: a scan page's render width is DPR-aware
  and quantised to steps so a resize does not re-render for every pixel, its
  aspect ratio is remembered per sefer so the canvas reserves its shape before
  the render lands, and the next page (plus the current page of other open tabs,
  one at a time) is warmed in the background. Held by `quantizedWidth` and
  `aspectRatio` in the browser tests. **Not verified**: the Tauri window was
  not driven; `gh` was signed out and the box on the issue is not ticked.

- [x] #67 B4 the book context menu: right-clicking a sefer in the shelf list
  opens a menu at the pointer with *Open*, *Open in a new tab*, *Open here,
  beside what I am reading*, and *About this sefer* — the same doors as the row
  and its buttons, with Escape/outside-click closing and the first item focused.
  The site's per-book *pin* is not included because Girsa has no book-pin model
  (only shelves and pinned commentaries). **Not verified**: the Tauri window was
  not driven; `gh` was signed out and the box on the issue is not ticked.

- [x] #67 C7 two-page spread for scans: the scan bar offers *Spread* to show
  the current page and the next side by side, each page rendered at half the
  space and keeping its own aspect box; a spread's next/previous steps by two
  pages, and the last page does not show a dangling empty second sheet. Held by
  `spreadPair` in the browser tests and the label checks. **Not verified**: the
  Tauri window was not driven; `gh` was signed out and the box on the issue is
  not ticked.

- [x] #67 C6 page and amud navigation: the table of contents shows a compact
  daf/amud grid for works whose entries are printed dapim (`דף ב.` / `דף ב:`),
  pairing each daf with its alef and bet buttons and leaving a missing amud
  disabled; clicking jumps straight to that amud. The toolbar's go-to box is
  unchanged. Held by `dafGrid` in the TOC tests and the label checks. **Not
  verified**: the Tauri window was not driven; `gh` was signed out and the box on
  the issue is not ticked.

- [x] #67 D6 the back stack: navigation through a link, commentary, contents row
  or citation records a per-tab return point (tab, focused pane, sefer, segment,
  and whether the links panel was open plus the line it showed); the toolbar
  offers *Back to …* naming the destination, and pressing it pops the stack,
  focuses the old pane (or reopens its sefer if the pane is gone), returns to the
  segment, and restores the links panel at the line it was showing. Stack state
  is cleared when tabs are closed, reordered, or a desk replaces the workspace;
  duplicate returns are not stacked. Held by `Backs`/`sameReturn` in the browser
  tests and the label checks. **Not verified**: the Tauri window was not driven;
  `gh` was signed out and the box on the issue is not ticked.

- [x] #67 B1 a search-first home: the no-sefer-open surface now leads with a
  search box (phrase search through the same `find.showPhrase` door), then
  *Continue reading* from `api.recent()`, *Today's learning* from the existing
  luach (both tracks, with an honest not-on-shelf sentence), the open/browse
  doors, and the three-step five-minute loop. The shelf remains the default for
  a reader with something open, and the no-corpus door is unchanged. Held by
  `homeRecent`/`homeLearning` in the browser tests and the label checks. **Not
  verified**: the Tauri window was not driven; `gh` was signed out and the box on
  the issue is not ticked.

- [x] #67 C10 right-click on a text page opens the page menu: copy the passage
  with its citation, add a note, mark the selected words, bookmark the place,
  correct a word, and open the links on the line — the existing commands, put at
  the pointer instead of spread across panels. A right-click first focuses that
  pane; Escape, an outside click, or choosing an item closes it. Kept out of
  inputs and menus, and it has its own fixed class so `collision.test.mjs` still
  knows one module owns it. **Not verified**: the Tauri window was not driven;
  `gh` was signed out and the box on the issue is not ticked.

- [x] #67 C9 select a region of a scan: the scan bar's *Select region* toggle
  lets the reader drag a rectangle over the photograph; the page's OCR word
  boxes are filtered to those overlapping the rectangle (`regionText`, same
  reading-order line grouping as the whole page), and the result panel shows the
  text with *Copy text*, *Search this region* (opens the search panel with the
  phrase), and *Save image* (crops the rendered canvas to a PNG download), plus
  a clear action. A page nobody has read says so instead of inventing text, and
  a rectangle over no words says there is nothing recognized there. The
  selection box is drawn in percentages of the page and survives redraws.
  **Not verified**: the Tauri window and a real drag were not driven in this
  session; the browser suite holds `regionText` directly, and `gh` was signed
  out so the box is not ticked.

- [x] #67 F1–F3 search results shaping and disclosure: *Group by sefer* toggles
  a second projection of the same hits (order of first appearance, per-sefer
  count, group header opens the first place; `groupByWork` in the browser
  tests); each answer shows its measured round-trip in milliseconds on the
  header; and the empty search panel documents the four sigils it already reads
  (`/`, `-`, `*`, `?`, `"…"`) with the chips still showing how the query was
  read. **Not verified**: the Tauri window was not driven; `gh` was signed out
  and the boxes are not ticked.

- [x] #67 G6 recent searches: the search bar carries a recent-question menu
  (`rememberQuery`/`parseRecent`, capped and deduplicated in the window's own
  storage), with a clear action; saved queries stay the durable object. `search.test.mjs`
  holds the helper and the browser suite stays green.
- [x] #67 I3/I6 provenance and OCR honesty: a sefer's proof section states the
  measured OCR degradation (89.9% clean, 29.4% with all simulated damage at
  once, a floor and not a guarantee), and Settings carries one short
  where-this-comes-from note pointing at each sefer's source/licence and the
  project docs. **Not verified**: Tauri window not driven; `gh` signed out.
- [x] #67 G11/I4 report bundle: the page menu offers *Report a problem* on
  text and scans; `girsa-app::report::save` writes `personal/reports/girsa-report-*.txt`
  with the running version at its head, never overwriting an earlier report, and
  refuses an empty or oversized body. The window composes the sefer, slug, place,
  selected words (for text), the line or scan page as passage (capped) and the
  last refusal, and says where the file went. Held by `report.rs` unit tests,
  `report.test.mjs`, and the shell adapter test. **Not verified**: the Tauri
  window was not driven; `gh` was signed out and the box is not ticked.

- [x] #67 G12 print range and marks: the print action opens a small dialog with
  two place fields (a segment id or a citation the same resolver opens) and an
  *Include my marks* checkbox. `girsa-app::printing::run_between` takes the
  ordered half-open run between two places in one sefer; `sefer_sheet_range`
  returns the same header, credits and lines as a section sheet; the print sheet
  lists live highlights on the printed lines when asked, and refuses a range
  across two seforim. Held by printing unit tests, `printview.test.mjs`'s
  `marksOn`, and the shell adapter test. **Not verified**: the Tauri window,
  a real printer and a citation typed into the range fields were not driven;
  `gh` was signed out and the box is not ticked.

- [x] #67 F11 best-form sort: the search header offers *Best form first*, which
  orders hits by reading surface (typeset, text, OCR-read text, raw scan) and
  keeps the engine's order inside each kind (`bestFormRank`/`bestFormFirst` in
  the browser tests). **Not verified**: Tauri window not driven; `gh` signed out.

- [x] #67 K3 narrow-window toolbar disclosure: below 760px the advanced toolbar
  controls (today's daf, theme, ruler, pointing, showing, settings, send) are
  hidden behind one *More* button with `aria-expanded`; letter size and the
  toolbar note stay visible. **Not verified**: a real narrow Tauri window was not
  resized and looked at; the CSS check and type check passed.

- [x] #67 K5 mixed-title regression: `names.test.mjs` holds a title carrying
  both Hebrew and English in either interface language, so the direction switch
  cannot split or reverse one name.

- [x] #67 H3 date converter (civil ↔ Hebrew): `girsa-app::dates` converts both
  ways from the existing calendar crate, validates the source date and the
  round trip, and refuses a date that does not exist instead of nudging it.
  The toolbar's advanced *Dates* dialog takes a civil or Hebrew date and shows
  the other calendar and weekday. Held by `dates` unit tests and the shell
  adapter test. **Not verified**: the Tauri window was not driven; `gh` was
  signed out and the box is not ticked. Lifecycle/yahrzeit/aveilut/bar-mitzvah
  dates are not built.

- [x] #67 G10/A8 import duplicate warning: `Shelf::looks_like_duplicate` compares
  incoming titles against the shelf on a normalized (pointing/punctuation/case
  folded) key; `add_mine` reports `Dropped.duplicates` with the existing card
  while still adding the file, and the window shows the possible duplicate
  beside the drop notice. Held by `duplicate_tests` and `shelf.test.mjs`.
  **Not verified**: the Tauri window was not driven; hidden-vs-removed status
  metadata and a full metadata form were not added.

- [x] #67 K2 per-book paper and width override: `girsa-app::book_looks` keeps
  `personal/book-looks.json` (damaged file moved aside and reported), and the
  sefer page's *Look for this sefer* section chooses a paper tone or clears it
  to the global one and sets a measure (0–200 characters; empty/0 falls back).
  The opening state carries the map and each pane applies it to its own slot.
  Held by `book_looks` unit tests and the shell adapter test. **Not verified**:
  the Tauri window was not driven and no narrow pane was looked at; `gh` was
  signed out and the box is not ticked.

- [x] #67 I1 page proof status: `girsa-app::proof` keeps the reader's own page
  levels (1 checked, 2 read against the image) in `personal/proof-levels.json`
  (damaged file moved aside and reported), summarises a scan as checked/read
  counts and a percentage, and refuses a page the work does not have or a level
  outside the three states. `book_details` carries the scan's aggregate, the
  sefer page shows it, and each scan page has a level picker plus a short badge
  (✓ / ✓✓ / percentage) in its header. Held by `proof` unit tests and the shell
  adapter refusals. **Not verified**: the Tauri window was not driven and no
  scan page was clicked through; proof badges in shelf/tab/search rows and the
  I2 proofing workplace were not built; `gh` was signed out and the box is not
  ticked.

- [x] #73 the ≥95% resolution promise rested on a number nobody ran. Measured: **99.98%
  exact, 0.01% ambiguous, 0 unresolved** over 20,000 real Sefaria citations.
  `tools/resolver.mjs` holds it as a gate step (`--record` to move it) and says out loud
  when `corpus/` is absent; the corpus-free half that keeps a sefer's name out of an
  address is `girsa_app::nav`'s `is_a_place`. (Medium)

## Corrections, links and durability

- [x] #43 anchor ref+range binding surviving re-segmentation (unblocks #44–#48). (High)
  Landed 2026-10-05: `girsa_corpus::span::Anchored { at, span, was }` is one rule
  for "which segment, which words", and every stored range in the tree goes
  through it. Three silent misplacements fixed — the mined anchor's offset read
  against the text you have corrected, a pin with no words to be found again by,
  and a pin's offsets placed on a piece of a cut parent that does not hold them.
  `span_on` asks `Standing` and takes the printed text as well as the drawn one.

- [x] #55 poisoned fetch queue reports success. (High → **Low**, and the reason
  is in the commit: `run` cannot poison its own queue, so the defect was the
  *type*. `next_target` returned `Option`, which cannot say "broken", so the
  invariant lived in a comment — and the comment named the exact failure the
  line below it caused. Now `Result<Option<Target>, usize>`, propagated as
  `FetchError::QueuePoisoned { skipped }`. The resolving test needs no network
  and no corpus, which needed a seam: the worker loop is `drive()` now and `run`
  builds the queue.)

- [x] #56 one bad line disables whole landing index. (High → **Low**, and the
  issue's fix is rejected: skipping a row drops the byte range every edge landing
  on one place lives in, so the index answers with *fewer* links than the gate
  and breaks the one property licensing a second read path —
  `the_index_and_the_gate_answer_alike_for_every_place`. `mutation.mjs` breaks
  the guard *into the shape the issue proposed* so the thing asked for is the
  thing proved wrong. The defect was four facts behind one `Option`; they are
  now four, and the damaged case reaches the reader as *slow, not short*.)

- [x] #54 corrupt session.json resets then overwrites. (High)
  Landed 2026-11-12 in `9d11125`: a file that will not read is kept, not
  replaced, and the window says where it went.

- [x] #53 MCP read re-parses whole sefer per call. (High)
  Landed 2026-11-18 in `57cd36f`: `Server::sefer` holds the parsed sefer in
  `girsa_app::held::Held`, the cache the window already had, and `fix`/`unfix`
  forget it in the turn they write. `a_sefer_is_parsed_once.rs` asserts the
  sharing with `Arc::ptr_eq` and the invalidation by reading after a correction;
  both were watched failing.

- [x] #59 merge drops unserializable, #58 negative-cache poison, #57 anchor
  substring-match — all three landed: `ffe186a` (a record that will not write is
  refused rather than written as an empty line, so a merge can no longer count
  two unreadable records as one it already had), `d523bf1` (three caches stopped
  remembering absence — the shelf and the citation bar both held *I could not
  find it* as *there is none*, and the shelf grows mid-session), `10e449e`
  (`data-order` no longer matches inside `xdata-order`).

- [x] #60 SegmentStore O(n) — `526a1e3`. The nth segment was `live.keys().nth(n)`,
  so a sweep of a sefer was quadratic: twice the sefer cost 4.1× the sweep. The
  order is kept beside the map now, and `resolve_into` carries a visited set so a
  redirect diamond is walked once per id rather than once per path.

- [x] #61 a drawer that would not list was an empty drawer, and a document that
  would not read was left out of *who cites this*. **Verified 1 December, and
  half of the closing does not hold.** The issue was read on its page: filed
  2026-09-09 as Medium/perf against `crates/girsa-desk/src/buffer.rs` and closed
  nine minutes later as *INVALID*, *correct for note-sized buffers, no hot-loop*.
  It made two claims and the closing answers one.
  **`Buffer::insert` is O(n) a keystroke, and `list` reads the directory on
  every call**: the closing holds, for a stronger reason than it gave. Nothing
  on a keystroke calls `insert` at all (the window types into its own box and
  sends the whole text to `buffer_save`; its callers are an example and
  tests), and `list` is asked when the drawer opens and on a click. That is
  read off the code. No test holds it and none is owed.
  **`list` collapses I/O errors into no buffers**: the closing does not mention
  it, and it was true. `read_dir(…).into_iter().flatten()` made a drawer that
  will not open a drawer with nothing in it, and `who_cites` then passed over
  any buffer that would not read, so *nothing of yours cites this place* was
  said of documents nobody had opened. That is the defect of the three caches
  that stopped remembering absence, in the one layer that cannot be downloaded
  again. Now `Buffer::list` is a `Result` (a drawer not made yet is still
  empty, and a hidden file is not listed), and `girsa_desk::Cited` is two
  lists, `by` and `unread`, so no caller can count the second as the first.
  On every surface that asks: MCP `who_cites` always sends `unread`;
  `girsa-notes cites` says it on stderr and then says *nothing that could be
  read*; the links panel draws the rows that read, puts the refusal in its
  note, and says *none* only when every document was read (`whoCitesSaid`);
  and the writing drawer says why it opened today's document and not the last
  one written.
  Held by `a_drawer_that_will_not_open_is_not_an_empty_drawer` and
  `who_cites_says_which_of_your_documents_it_could_not_read`, a mutation-table
  row each, broken by hand and seen red; three more tests in the crate, one
  more over the wire, and five checks in `links.test.mjs`, four of them seen
  red with the function broken by hand.
  **Not verified**: no browser drew either change to the window, which the
  type check and the node suite passed, and the Tauri window was not opened.
  **Not changed**: a `.ksav` in the drawer whose name is not Unicode is still
  passed over, because nothing can open it by a name. The issue stays closed
  on GitHub under the label that was half right; nothing was written there.

- [x] #77 correcting a typo on a corrected sefer cost 5x what it costs on an
  empty one, and half of that was work done twice. Landed 2026-11-18 in
  `1b59fbd`: `replay` asked every line whether it was a tombstone, parsing it
  whole to find out (a third of the layer open), and `Layer::apply` built a
  `Vec` per segment for 18,120 segments. And the guardrail itself: at sixteen
  thousand corrections the empty layer is not the other end of a ratio, so the
  top measurement is a doubling (8k against 16k, allowance 3, measured 1.44–1.56).

- [x] #49 a mitzvot registry. **Landed 18 December.** `girsa_corpus::mitzvot`
  reads a versioned `mitzvot.json` at the corpus root (rows naming a verse
  segment id, a numbering — `rambam`, `chinuch`, `smag`, `smak`, `rasag` — a
  kind (`positive`/`negative`, or a halakhic row with no count), an optional
  number, an optional `ref` to where the mitzvah is stated, and the source of
  the row or file). A verse answers with **both numberings kept side by side**
  and every row says its source and the file's version; a verse the file does
  not hold answers `silent`; a file with no edition, a row with no source, or a
  row with a bad verse/ref is **refused whole** rather than answered in part.
  Both directions survive re-segmentation through `Moves` (`for_verse_after`,
  `for_mitzvah_after`). The MCP `mitzvot` tool asks a verse, a numbered
  mitzvah, or the registry itself. Held by
  `a_mitzvot_registry_says_where_it_came_from` (8 tests) and
  `mitzvot_are_told_with_their_source` (over the wire), six coverage rows and
  mutation entries. **Not yet**: no `mitzvot.json` ships, so on every shelf
  today the answer is `no_file`; the window does not show mitzvot. **Not
  verified**: the file shape has met no real collection.

## The window, the commands and the services

- [x] #15 an edge paints what it added — `6600d50`. `grown` bounded the page and
  nothing bounded the work of adding to it: every `extend()` repainted the whole
  window (1000 rows) and asked `querySelector` about every mark in the sefer.
  `added()` and `byLine()` are functions now, `paint(rows)` is the scoped half,
  and 240 edges cost 72,400 row visits instead of 243,900.

- [x] #14 the words of a chain are one request: the chain panel sent a
  `link_words` request for each sefer its walk reached (already a list of
  places per sefer, never a request per hop); it sends one for the walk now,
  and `link_words` takes `(sefer, places)` pairs. The loop is
  `girsa_app::link_words::across`, held by
  `the_words_of_a_chain_are_one_request.rs` over every walk of the fixture
  shelf: 42 walks, 80 requests before and 42 after, the same rows in the same
  order, and 80 seforim opened either way. The panel's own count is in
  `tools/eyes.mjs`. The command no longer holds the state lock while a sefer
  is read. **Not verified**: a real shelf, where walks are wider and a read is
  slower. The cost is that the words land together and not sefer by sefer.
  The links panel had the same shape one step over: every sefer with four
  rows or fewer is drawn open and asked for its own words as the panel was
  drawn. Those are one request now (`wordsOf`, `drawnOpen` in `linksview.ts`);
  a sefer the reader opens still asks alone. The real `LinksView` over all 38
  panels of the fixture shelf: 63 requests before, 38 after, 63 seforim asked
  about either way, the list's HTML identical for all 38. Held by
  `tools/eyes.mjs` and `links.test.mjs`. Same limit and the same cost.

- [x] #11 a shelf that could not be read drew an empty scope tree — `a0aee5e`, closed
  2026-09-03 and **verified 1 December**: `app/test/scope.test.mjs` is there and passes
  with the rest of the window's tests.

## Routing rule for new issues
Any AI opening an issue here MUST insert it into `docs/PLAN-2026-12-17.md`
under the cluster it belongs in (A questions, B startable, C half-built, D
shelf-blocked), and give it an entry here. A ruling or boundary item goes in A
even if filed later; never append a feature above a correctness fix. See
AI_ISSUE_ROUTING.md.
