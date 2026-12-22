# Where this tree is tested, and where it is not

The audits said where they were thin. [`audit/README.md`](../audit/README.md),
*Coverage, and what this audit did not reach*, named the surfaces that were read
for shape only and the suites that were sampled rather than swept — and then
said the question worth asking of every test was *which of these tests would
still pass if the thing they name were broken?*

This page is the answer to the first of those, written as a map, and the two
tools beside it are the answer to the second.

* **`tools/coverage-manifest.json`** — the map, machine-readable: every
  surface, where it is tested, the highest-risk invariants and the test
  that pins each one, and the honest rows that are not swept.
* **`node tools/check-coverage.mjs`** — a step of `node tools/verify.mjs`. It reads the
  map and the tree and demands they still agree: a named test file that has
  been deleted, a pinning test that no longer mentions what it pins, a guard
  the manifest's mutation no longer applies to — any of those is a red step.
  It also prints the uncovered and platform-gated rows **every run**, so a
  green gate is a gate that has said out loud what it did not reach.
* **`node tools/offline.mjs`** — spec.md §14, measured: which crates can open a
  socket and which sentence sanctions each one, every Rust and TypeScript site
  that reaches for the network, the window's `connect-src`, the plugins that
  own network paths, and every binary started under `strace` with no `connect()`
  to another host. Its `--self-test` breaks all twelve of its rules in memory
  and demands each one go red, because a check that has never failed is a check
  nobody knows works.
* **`node tools/shape.mjs`** — the tree's shape, measured: every workspace crate
  reached from a binary, and every binary either named by a page a reader opens
  or declared in `tools/shape-manifest.json` as deliberately not a tool. The
  direction the docs already had (`the_documentation_names_things_that_exist`
  reads every `-p … --bin …` and demands the binary exists) is the other half.
* **`node tools/notices.mjs`** — what ships against what the notices say ships:
  every dependency in `app/package.json` is bundled into every installer by
  `vite build`, so every one has to be named in `THIRD-PARTY-NOTICES.md` or
  covered by a declared section; every licence file named exists and every
  licence file present is named; no `corpus/` path is committed. Its `--self-test`
  breaks all seven rules. The dependency graph's own licences — the page's *"no
  AGPL or GPL code"* claim — print as a skip on this machine, with the command
  that would settle it.
* **`node tools/mutation.mjs`** — the negative-control half. It breaks each
  guard and demands the pinning test fail. A mutation the test does not catch
  is a red row. Not in the gate — each mutation recompiles — but the record
  asks for it when a guard drifts. It leaves a ledger in
  `tools/.mutation-in-flight/` while a guard is broken, so a run that is killed
  is restored by the next one, and `node tools/mutation.mjs --restore` does
  only that (#78). Its `--self-test` — the same break, sweep and check in a
  scratch directory — *is* a gate step, because the restore path otherwise
  runs only when something has already gone wrong.

If this page and the manifest ever disagree, **the manifest is right and this
page has rotted** — the checker is what enforces it, and it is the one that
runs.

---

## The surfaces

| Surface | What it owns | Where it is tested |
|---|---|---|
| girsa-plain | plaintext reading and normalization | unit tests in the crate |
| girsa-personal | the personal layer: append-only logs, tombstones, compaction, six stores | unit tests in the crate, including M2/M3 |
| girsa-corpus | import, continuity, sections, taxonomy, work, redirects | **10**<!--=integration-girsa-corpus--> integration files, including the re-import invariants |
| girsa-search | the index, citation, facets, the widening ladder, proximity, the concordance | **23**<!--=integration-girsa-search--> integration files |
| girsa-link | the link graph, inbound caches, repair | **6**<!--=integration-girsa-link--> integration files |
| girsa-fix | corrections and their application | unit tests and **3**<!--=integration-girsa-fix--> integration files |
| girsa-note | notes, marks, saved queries, two people's layers | **1**<!--=integration-girsa-note--> integration file and unit tests |
| girsa-scan | OCR, paging schemes, anchors, the daf a page is | **3**<!--=integration-girsa-scan--> integration files and unit tests |
| girsa-lane | the semantic lane: vectors, signatures, coverage | unit tests in the crate, plus **1**<!--=integration-girsa-lane--> integration file |
| girsa-app | the library the shell calls: sending, held, workspace, gedolah, luach, arrangement, session | **42**<!--=integration-girsa-app--> integration files, including the gates that read the whole tree |
| girsa-export | fixed seforim out to text and word files | **2**<!--=integration-girsa-export--> integration files |
| girsa-nearby | adjacency and what you have not seen | **1**<!--=integration-girsa-nearby--> integration file and unit tests |
| girsa-desk | the desk: sessions, refreshing, citing, documents | unit tests in the crate, plus **1**<!--=integration-girsa-desk--> integration file |
| girsa-mcp | the MCP server and its tool surface | **8**<!--=integration-girsa-mcp--> integration files and unit tests — one of them holds the page and the list of a concordance to each other, because this is the only crate with both |
| girsa-fixture | the test shelf every other crate stands on | unit tests in the crate |
| app/src-tauri | the Tauri shell: commands, refusal codes, post, clipboard | `adapter_tests.rs` drives 108 commands against the fixture shelf; held by shell clippy, shell fmt, the wire tests and the **27**<!--=rules--> checks that read this repository's own source |
| app/src (the window) | **50**<!--=window-modules--> TypeScript modules | **41**<!--=window-tests--> window test files; how many checks they make is the last line `npm test` prints |

Every number in that table is marked and recounted —
`the_numbers_in_the_readme_are_measurements` fails when one of them stops being
what the tree has, and `tools/readme-numbers.sh` writes them back. They were
words once, *"twenty-four integration files"*, and a word cannot be recounted:
a dozen of them were stale at the same time, on this page of all pages. The one
count that is not here is how many checks the window's suite makes, because
that is known by running it and not by reading the tree.

## The highest-risk invariants, and what pins each

| Invariant | The guard | The test that must fail if the guard breaks |
|---|---|---|
| Near is a per-gap contract | `crates/girsa-search/src/proximity.rs` — `step: gap.saturating_add(1)` | `near_is_a_per_gap_contract_for_three_words_too` |
| OCR structural rows are not words | `crates/girsa-scan/src/engine.rs` — the empty-text skip | `the_structural_rows_are_not_words_and_the_boxes_are_fractions_of_the_page` |
| Repairs attribute by time, not by key order | `crates/girsa-link/src/repair.rs` — `records.sort_by_key(\|record\| record.when)` | `attribution_after_a_restart_goes_to_the_latest_action_not_the_kind_that_sorts_last` |
| An anchor counts for the page it is on, and never a page before it | `crates/girsa-scan/src/paging.rs` — `a.page <= page` | `an_anchor_counts_for_the_page_it_is_on` |
| A small layer is never rewritten | `crates/girsa-personal/src/log.rs` — `const FLOOR: usize = 64` | `a_small_layer_is_never_rewritten_for_a_stray_deletion` |
| A read-only MCP server refuses writes at the door | `crates/girsa-mcp/src/tools.rs` — `if !server.is_writable() && WRITES.contains(&name)` | `a_write_against_a_read_only_server_is_refused_at_the_door` |
| The writes are one list, and the catalogue is built from it | `crates/girsa-mcp/src/tools.rs` — `list.extend(writing());` | `the_catalogue_adds_exactly_the_tools_the_door_refuses` |
| The words as typed are an answer, and the ladder is not climbed | `crates/girsa-search/src/mekoros.rs` — `if whole_word {` | `the_words_as_typed_are_an_answer_and_the_ladder_is_not_climbed` |
| A phrase search answers inside the scope it was given | `crates/girsa-search/src/mekoros.rs` — `let mut scope = scope.unwrap_or_else(Scope::everything);` | `a_scope_answers_in_the_sefer_it_names_and_nowhere_else` |
| A phrase is searched as words, not as query-bar syntax | `crates/girsa-search/src/mekoros.rs` — `match bar.ask_as_written(` | `whole_words_are_not_found_inside_a_longer_word` |
| A scope that names no sefer is refused, not searched as the whole shelf | `crates/girsa-search/src/mekoros.rs` — `if scope.as_ref().is_some_and(Scope::is_everything) {` | `a_scope_that_names_no_sefer_is_refused_and_not_the_whole_shelf` |
| A name nobody on the shelf is called is not matched to the nearest one | `crates/girsa-app/src/meant.rs` — `const AS_CLOSE_AS: f32 = 0.4;` | `a_name_that_is_on_no_sefer_comes_back_as_none_and_not_as_the_nearest` |
| The worst word decides whether two names are one name | `crates/girsa-app/src/meant.rs` — `.fold(0.0_f32, f32::max)` | `two_masechtot_that_share_a_word_are_never_confused_for_each_other` |
| A sefer is not renamed by what follows its name | `crates/girsa-app/src/meant.rs` — `.zip(&name[..take])` | `two_seforim_called_berakhot_is_a_question_and_not_a_choice` |
| A name the lexicon reads is not second-guessed by a nearer spelling | `crates/girsa-app/src/nav.rs` — `if read != Nav::Nothing {` | `a_name_the_lexicon_reads_is_not_second_guessed_by_a_nearer_spelling` |
| A name the lexicon does not hold is a question and never a landing | `crates/girsa-app/src/nav.rs` — `Suggest::DidYouMean {` | `a_name_the_lexicon_does_not_hold_comes_back_as_a_question_naming_the_sefer` |
| A stored range is placed by its words and its Standing | `crates/girsa-corpus/src/span.rs` — `if !at.named_by(&self.at) {` | `a_mark_belonging_to_another_seif_places_nothing` |
| A broken queue is not an empty queue | `crates/girsa-corpus/src/fetch.rs` — `Err(poisoned) => Err(poisoned.into_inner().len()),` | `a_run_that_stopped_early_is_an_error_and_not_a_complete_one` |
| A damaged index refuses rather than answering with less | `crates/girsa-link/src/inbound.rs` — `let row: Line = serde_json::from_str(line).map_err(\|_\| Unusable::Row)?;` | `a_corrupt_row_costs_the_reader_nothing_and_is_told_about` |
| A citation resolves against the document it names | `spec.md` — `### 9.4 Morphology` | `every_section_a_comment_cites_is_a_section` |
| The shelf's steps are the program's, and the prose agrees in order | `tools/build-a-shelf.mjs` — `runStep("companions", tool("girsa-companions"), [corpus])` | `the_program_performs_six_steps_and_this_is_their_order` |
| An archive that is not the one recorded is refused before it is unpacked | `tools/build-a-shelf.mjs` — `if (found.sha256 !== record.sha256)` | `an_archive_changed_since_it_was_verified_is_refused_and_told_why` |
| An archive with no recorded hash is refused, whatever else its marker says | `tools/build-a-shelf.mjs` — `if (record.lacks)` | `an_archive_with_no_recorded_hash_is_refused_though_its_length_agrees` |
| A record whose archive has disappeared is refused, not quietly fetched again | `tools/build-a-shelf.mjs` — `if (!existsSync(zip) && !existsSync(settled))` | `an_archive_that_has_disappeared_from_under_its_record_is_refused_and_not_replaced` |
| An archive with no record beside it is refused and left where it is | `tools/build-a-shelf.mjs` — `if (!existsSync(marker)) return { lacks: … }` | `an_archive_with_no_record_beside_it_is_refused_and_left_where_it_is` |
| A list that reaches the caches reaches the companions step | `docs/the-libraries.md` — the fourth line of the shelf block | `a_list_that_reaches_the_caches_reaches_companions` |
| The lexicon the link importer needs is written by the import | `crates/girsa-corpus/src/bin/girsa-import.rs` — `beside::write(&root.join("lexicon.tsv"), built.tsv)?` | `the_work_index_is_written_beside_and_renamed` |
| The OCR harness makes words the way the crate does | `tools/degraded-ocr.mjs` — `FINAL[character]` | `the_agreed_listing_has_the_nikud_off_and_the_final_forms_folded` |
| A word inside another word is not that word | `crates/girsa-app/src/inside.rs` — `if word != form` | `a_word_inside_another_word_is_not_that_word` |
| A concordance row holds the word it is listed under | `crates/girsa-app/src/enough.rs` — `at.saturating_sub(width / 4)` | `a_long_line_is_cut_around_the_word_and_not_from_its_opening` |
| A stretch of a concordance is cut out of reading order | `crates/girsa-search/src/concordance.rs` — `places.sort_by(|a, b| a.id.cmp(&b.id))` | `every_place_is_reached_by_walking_and_none_of_them_twice` |
| An ending of one letter is never taken off a typed word | `crates/girsa-search/src/endings.rs` — `if letters < SHORTEST_TAKEN_OFF {` | `an_ending_of_one_letter_is_never_taken_off` |
| What an ending leaves behind is never a particle | `crates/girsa-search/src/endings.rs` — `if stem.chars().count() >= LEAST_LEFT {` | `what_is_left_under_an_ending_is_never_a_particle` |
| A word of two letters has no spellings and is not one | `crates/girsa-search/src/spellings.rs` — `if letters.len() < LEAST_LETTERS \|\| …` | `a_word_of_two_letters_is_never_the_answer_and_never_the_question` |
| A word of two letters is forgiven no mistake | `crates/girsa-search/src/mistyped.rs` — `if letters.len() < LEAST_LETTERS \|\| …` | `one_mistake_is_forgiven_and_two_are_not` |
| Alef and heh are one sound only at the end of a word | `crates/girsa-search/src/mistyped.rs` — `for meant in sounds_like(*letter, at == last)` | `alef_and_heh_are_one_sound_only_at_the_end` |
| A commentator with nothing on this sefer is absent, and is not a shut column | `crates/girsa-app/src/workspace.rs` — `return Standing::Absent;` | `a_class_with_nothing_on_this_sefer_is_still_a_class_of_its_gedolah` |
| Keeping again does not drop the commentator who has nothing here | `crates/girsa-app/src/gedolah.rs` — `if tab.standing(class) != Standing::Shut {` | `keeping_again_from_a_gedolah_does_not_drop_the_class_that_has_nothing_here` |
| A sefer that is already open is gone to, and is not given its columns back | `crates/girsa-app/src/gedolah.rs` — `if workspace.tabs.len() > before {` | `a_sefer_that_is_already_open_is_gone_to_and_not_seated_a_second_time` |
| The nearest shelf with anything kept decides | `crates/girsa-app/src/gedolah.rs` — `.iter().find_map(\|key\| self.of.get(key)…` | `the_nearest_shelf_with_anything_kept_is_the_one_that_applies` |
| An abbreviation is a name only because the schema's own spellings are read | `crates/girsa-corpus/src/lexicon.rs` — `.pointer("/schema/titles")` | `an_abbreviation_reaches_its_sefer_whichever_mark_it_was_typed_with` |
| A place is put above the hits only when it is really there | `crates/girsa-search/src/bar.rs` — `(!landing.places.is_empty()).then(…)` | `with_no_mode_chosen_a_line_that_names_nothing_here_is_offered_nothing` |
| An abbreviation typed with no mark is read as the name it is | `crates/girsa-search/src/citation.rs` — `Lexicon::from_tsv(&bare_rows(…))` | `an_abbreviation_typed_with_no_mark_at_all_reaches_its_sefer` |
| Bare letters are a name only when numbers follow them | `crates/girsa-search/src/citation.rs` — `a_name_and_numbers.then_some(read)` | `bare_letters_with_no_number_after_them_are_not_a_name` |
| An answer the shelf could not refute is not replaced by a bare reading | `crates/girsa-search/src/citation.rs` — `.any(\|n\| matches!(n, NearMiss::NotOnTheShelf { .. }))` | `where_the_reader_is_standing_does_not_take_the_bare_name_for_a_section` |
| A bare reading is not offered over a search that found its words | `crates/girsa-search/src/bar.rs` — `.filter(\|landing\| !landing.bare \|\| results.total == 0)` | `with_no_mode_chosen_bare_letters_the_search_found_are_words` |
| The lexicon running text is read with holds no bare abbreviation | `crates/girsa-corpus/src/lexicon.rs` — `out.extend(reader_spellings(&out));` | `letters_that_are_an_abbreviation_with_its_mark_left_off_are_not_a_link` |
| One request for a chain answers every sefer in it | `crates/girsa-app/src/link_words.rs` — `out.extend(in_sefer(…))` | `one_request_for_a_walk_says_what_a_request_for_each_sefer_says` |
| A commentator on two seforim shows both places | `crates/girsa-corpus/src/commentator.rs` — `if !on.contains(base) {` | `one_name_on_two_seforim_is_one_entry_that_shows_both_places` |
| One commentator spelled two ways is one entry | `crates/girsa-corpus/src/commentator.rs` — `.then(\|\| girsa_hebrew::normalize(written))` | `the_whole_register_is_one_list_in_the_order_of_time_and_says_where_each_one_comments` |
| A name with no place recorded is named, and is not unknown | `crates/girsa-corpus/src/commentator.rs` — `.filter(\|(key, _)\| !index.contains_key(key))` | `a_name_with_no_place_recorded_is_named_and_is_given_no_place` |
| The ledger does not call one issue finished and open | `PLAN.md` — the open line that names #16 | `an_issue_with_an_entry_of_its_own_is_not_also_on_an_open_line` |
| An unfinished item is not left out of the ordered plan | `docs/PLAN-2026-12-17.md` — the heading of item 3 | `every_unfinished_issue_is_placed_in_the_ordered_plan` |
| An audit item a comment cites is a row of the audits page | `audit/README.md` — the row of item 7 | `every_audit_item_a_comment_cites_is_an_item_the_audits_page_gives_a_status` |
| Two biographies under one name are refused, and neither is chosen | `crates/girsa-corpus/src/biography.rs` — `if let Some(already) = by_key.get(&key) {` | `two_lives_under_one_name_are_refused_and_neither_is_chosen` |
| A biographies file that was refused is not an absent one | `crates/girsa-corpus/src/biography.rs` — `Ok(json) => Self::read(&json).map(Some),` | `no_file_a_refused_file_and_a_silent_file_are_three_answers` |
| Words with no edition of their file are not answered from | `crates/girsa-corpus/src/biography.rs` — `stated(on_disk.version).ok_or(Refused::NoVersion)?` | `who_is_this_mefaresh_says_what_is_written_of_him_and_who_wrote_it` |
| A link the corpus left untyped is not a parallel | `crates/girsa-link/src/lib.rs` — `_ => Self::References,` | `a_link_that_does_not_say_parallel_is_not_one_however_alike_the_words` |
| The lens for parallels takes no weaker kind of link | `crates/girsa-app/src/lens.rs` — `&[EdgeType::Emends, EdgeType::ParallelTo],` | `the_lens_for_parallels_lets_no_weaker_link_through` |
| A drawer that will not open is not an empty drawer | `crates/girsa-desk/src/buffer.rs` — `Err(source) => return Err(unlisted(source)),` | `a_drawer_that_will_not_open_is_not_an_empty_drawer` |
| A document that would not read is said, and is not left out | `crates/girsa-desk/src/citing.rs` — `cited.unread.push(Unread::of(name, &why));` | `who_cites_says_which_of_your_documents_it_could_not_read` |
| A link that does not say parallel puts nothing side by side | `crates/girsa-app/src/parallels.rs` — `link.repaired.edge.edge_type == EdgeType::ParallelTo && …` | `an_untyped_link_does_not_put_two_places_side_by_side` |
| A claim the reader rejected puts nothing side by side | `crates/girsa-app/src/parallels.rs` — `… && !link.repaired.rejected` | `a_claim_the_reader_rejected_puts_nothing_side_by_side` |
| A claim stored once is found from either place | `crates/girsa-app/src/parallels.rs` — `joining.extend(joined(shelf, &right_stands, &left_stands));` | `a_claim_written_from_the_other_place_is_found_with_no_landing_index` |
| A place upstream deleted is said to be gone | `crates/girsa-app/src/parallels.rs` — `if shelf.moves(slug).of(asked) == Moved::Gone {` | `a_comparison_with_a_place_upstream_deleted_says_so_and_opens_nothing` |
| Two refs that are one place now are not compared | `crates/girsa-app/src/parallels.rs` — `if left.at == right.at {` | `two_places_upstream_folded_into_one_are_not_compared_with_themselves` |
| Neither column of a comparison follows the other | `crates/girsa-app/src/parallels.rs` — `workspace.split(left, Axis::Vertical, self.right.at.work(), false)?` | `a_parallel_somebody_claimed_puts_the_two_places_side_by_side` |
| A comparison opens where its places are today | `crates/girsa-app/src/parallels.rs` — `.position_of(asked)` | `a_comparison_follows_both_places_through_a_resegmentation` |
| A library is unpacked beside its place and takes its name when it is whole | `tools/build-a-shelf.mjs` — the library that stands is not removed before the new one is whole | `an_unpacking_that_fails_leaves_the_library_that_was_there` |
| A library unpacked from another archive is not taken for this one | `tools/build-a-shelf.mjs` — `standing.sha256 === archive.sha256` | `a_newer_archive_is_unpacked_in_place_of_the_library_the_older_one_left` |
| A step done for another library is not done for this one | `tools/build-a-shelf.mjs` — `marker.library === library` | `a_step_done_for_another_library_is_run_again_for_this_one` |
| A step that begins is written down before it runs | `tools/build-a-shelf.mjs` — `mark(begunAt(step))` | `an_update_stopped_at_any_step_says_where_and_the_shelf_still_reads` |
| The companions table is the one before or the whole new one | `crates/girsa-app/src/bin/girsa-companions.rs` — `girsa_corpus::beside::write(&out, body)` | `the_companions_that_were_there_are_whole_until_the_new_ones_are` |
| A mekor in a line's words is live only where a link of the line lands in it | `crates/girsa-app/src/quoted.rs` — `inside(stored.from.path(), &spelled)` | `a_mekor_no_link_stands_behind_stays_plain_text` |
| A mekor is held against the name its link was written with | `crates/girsa-app/src/quoted.rs` — `stored_far_end(link)` | `a_quoted_seif_pushed_down_is_followed_and_said_to_have_moved` |
| A place that left the address the words spell is said to have moved | `crates/girsa-app/src/quoted.rs` — `moved` | `a_quoted_seif_pushed_down_is_followed_and_said_to_have_moved` |
| A mekor whose place the corpus deleted opens nothing | `crates/girsa-app/src/quoted.rs` — `Place::opens` | `a_quoted_seif_upstream_deleted_says_so_and_opens_nothing` |
| A link the reader rejected is not put back on the words | `crates/girsa-app/src/quoted.rs` — `link.repaired.rejected` | `a_link_the_reader_rejected_holds_nothing` |
| A chain hop is named where its place stands today | `crates/girsa-app/src/naming.rs` — `Names::of_stored` | `a_chain_hop_onto_a_place_that_moved_is_named_where_it_is` |
| A chain hop onto a deleted place has no address | `crates/girsa-app/src/naming.rs` — the address of a place that is gone | `a_chain_hop_onto_a_place_that_was_deleted_says_so_and_has_no_address` |
| A program is told a mekor's offsets in the text it was handed | `crates/girsa-mcp/src/tools.rs` — `drawn.text()` | `the_mekor_is_told_on_the_words_read_hands_out` |
| Every se'if in the corpus is reached by the citation that names it, two levels and all | `crates/girsa-corpus/src/index.rs` — `work.at(reference.from())` | `every_seif_in_the_corpus_is_reached_by_the_citation_that_names_it` |
| The nearest neighbours are the ones an exact dot product puts first | `crates/girsa-lane/src/vectors.rs` — `partition_point(|(_, held)| *held >= near)` | `the_neighbours_are_the_ones_a_cosine_puts_first` |
| A row's score rises with the word count and falls with the length | `crates/girsa-search/src/index.rs` — `Hit { …, score, … }` | `more_of_the_word_ranks_higher_and_a_shorter_line_ranks_higher` |
| The desk remembers what it was told, and says when a document has gone | `crates/girsa-desk/src/documents.rs` — `self.log.append(&row)` | `every_document_the_desk_was_told_about_is_there_after_a_restart` |
| Four read-only commands answer with the state the window manages | `app/src-tauri/src/state.rs` — `State::from_opened` | `four_read_only_commands_answer_the_window_without_a_shelf` |
| Every daf in the corpus is reached by the citation that names it | `crates/girsa-search/src/citation.rs` — `places.push(Place { reference, run })` | `every_daf_in_the_corpus_is_reached_by_the_citation_that_names_it` |
| A page is a slice of the whole answer and no boundary repeats or drops a row | `crates/girsa-search/src/index.rs` — `.and_offset(paging.from)` | `the_rows_come_back_ranked_and_no_page_repeats_or_drops_one` |
| Every format the importer reads carries every shape of sefer and gives its words back | `crates/girsa-export/src/lib.rs` — `paragraph(&line.words, line.heading, false)` | `every_format_the_importer_reads_carries_every_shape_and_gives_back_its_words` |
| A phrase is adjacent and a pattern is a whole term, against a scan of the same words | `crates/girsa-search/src/index.rs` — `Together::Phrase => self.exactly(` … `0,` | `a_phrase_is_found_where_it_is_adjacent_and_nowhere_it_is_merely_present` |
| A stored reference still reaches the words it named after an upstream edit | `crates/girsa-corpus/src/import/continuity.rs` — `let old_once = once_by_text(previous.iter().map(|p| p.text.as_str()));` | `each_edit_kind_on_its_own_leaves_every_reference_reaching_its_words` |
| A corpus with no lexicon says the words were not read | `crates/girsa-mcp/src/tools.rs` — `quoted_read` | `a_corpus_with_no_lexicon_says_the_words_were_not_read` |
| A mitzvot registry keeps both numberings and refuses a row without a source | `crates/girsa-corpus/src/mitzvot.rs` — `.or_else(\|\| file_source.clone())` | `a_verse_answers_with_every_numbering_and_each_row_names_its_source` |
| A file with no edition and a row without a source are refused whole | `crates/girsa-corpus/src/mitzvot.rs` — `stated(on_disk.version).ok_or(Refused::NoVersion)?` | `a_file_with_no_version_or_a_row_with_no_source_is_refused` |
| A verse the registry does not hold says so rather than answering empty | `crates/girsa-corpus/src/mitzvot.rs` — `if rows.is_empty() {` | `the_verse_file_does_not_hold_says_so` |
| Two numberings that disagree are both shown and neither is chosen | `crates/girsa-corpus/src/mitzvot.rs` — `numberings_for_verse` | `both_numberings_that_disagree_are_shown_and_neither_is_chosen` |
| Both registry directions survive a corpus re-segmentation | `crates/girsa-corpus/src/mitzvot.rs` — `for_verse_after` | `both_directions_survive_a_corpus_resegmentation` |
| The mitzvot tool answers a verse under every numbering and names each row's source | `crates/girsa-mcp/src/tools.rs` — `mitzvot` | `a_verse_answers_under_both_numberings_and_the_file_says_when_it_does_not_hold_one` |
| A measure is shown under both readings and neither is chosen | `crates/girsa-app/src/measure.rs` — `out.push(convert(value, from, to, opinion)?);` | `both_opinions_are_shown_when_nobody_says_which` |
| A length does not convert into a volume | `crates/girsa-app/src/measure.rs` — `if target.kind != unit.kind {` | `a_unit_that_is_not_known_or_crosses_kinds_is_refused` |

`node tools/mutation.mjs --list` prints the exact break each mutation applies,
and `node tools/mutation.mjs` applies them, one at a time, and demands the
failure. These are the invariants that have a single-line guard; the rest of the
tree is pinned by the suites in the table above and the audit's regression
tests, which is a different and weaker claim than a mutation run, and this page
does not pretend otherwise.

**Some of them break a document and not a program** — the shelf's order in
`tools/build-a-shelf.mjs`'s prose venues, the list in `docs/the-libraries.md`,
a line of `PLAN.md`, a heading of the ordered plan and a row of
`audit/README.md`. That was lamdan item 8's ask
([`audit/README.md`](../audit/README.md)): the machine that
keeps prose true to code was wired to the README's numbers and this page, while
the other narrative files drifted unmarked, and items 7 and 9 were both such
drifts found by hand. A prose venue can be pinned the same way as a guard: name
the line, break it, demand the test that names it fails. The rows above are the
first ones written that way rather than the last.

## Not swept, and said so

* **girsa-corpus fetch** — the downloader's path handling is pinned by the
  finding-12 fixes; the network half cannot be exercised without the libraries.
* **girsa-nearby** — the smallest crate in the tree and the least swept:
  **1**<!--=integration-girsa-nearby--> integration file and the unseen unit tests.
* **app/src-tauri** — **11,341**<!--=shell-lines--> lines of shell commands held by
  clippy, fmt, the wire tests, the **27**<!--=rules--> source-reading checks and
  `adapter_tests.rs`'s commands driven against the fixture shelf. Measured on
  every run by `node tools/commands.mjs`, in three registers that are each
  checked in both directions:

  - **0 of the 161** commands are named in no test at all;
  - **108** of the 161 bodies forward to a `girsa_*` crate and between them
    name **204** functions, every one of which a test names — which is
    `lib.rs`'s *"nothing is decided in this crate"* measured rather than
    believed;
  - **53** forward to nothing, because they are the clipboard, the print sheet,
    window events and dialogs, and are declared as such.

  So what the **108** driven commands have is the **adapter** half:
  `adapter_tests.rs` calls the real `#[tauri::command]` functions with the
  `tauri::State` a window holds, against the fixture shelf and its index, and
  asserts their refusals and their writes. It is compiled and run in the `shell` CI job, which installs
  `glib`/`webkit2gtk`; locally it needs `nix develop`. The last two that were
  unfenced — `lane_embed` against a slow stub embedder that is stopped mid-job,
  and `check_for_update` against a checked-in release response (#82) — are
  driven there too, and `tools/commands-manifest.json`'s register is empty.
* **The window, started, dials nothing but itself.** `tools/offline.mjs`'s rule
  O7 builds `girsa-shell`, starts it under `strace -f -e trace=connect` on a
  scratch `Xvfb` display with `GIRSA_CORPUS` and `GIRSA_PERSONAL` pointed at
  empty scratch directories, and fails on any connect that is not loopback. What
  the debug binary dials on loopback is its own `devUrl` — a dev build asks the
  local Vite server for its page — and that is why loopback is allowed and a host
  is not. Proved able to go red by putting
  `std::net::TcpStream::connect(("example.com", 80))` in the shell's setup
  closure: `✗ O7 the window dials another host on start`, naming the address.
  It needs a built shell (`nix develop --command cargo build -p girsa-shell`) and
  `Xvfb`; without either it prints a row saying which, never a silent green.
* **Nothing is skipped for being another platform's.** N5 resolves the
  dependency graph once per target — `x86_64-unknown-linux-gnu` (530 packages),
  `aarch64-apple-darwin` (458) and `x86_64-pc-windows-msvc` (465) — and prints a
  row each, because the notices page says no copyleft code is used *anywhere* and
  one target's graph is a third of that word. A target whose graph cannot be read
  is a **red row, not a skip**: the claim is about all three.
* **A se'if upstream split at its own address** — the anchor keeps the head and
  does not reach the tail, and no row says where the half went:
  [#81](https://github.com/SYKhayyat/girsa/issues/81). The other edit kinds are
  properties over the whole population; this one has a test that asserts the
  defect so the day it is fixed the test goes red.

### Running the window half of the gate on one machine

The shell steps (`shell clippy`, `shell fmt`) and the runtime rule O7 need
WebKitGTK, which is in this repository's `flake.nix` devShell and not in a bare
shell. On a NixOS machine the whole gate runs as:

```
nix develop --command node tools/verify.mjs
```

Nothing else changes: the same steps, the same order, the same self-tests. What
the devShell buys is that four steps which used to skip (or fail on a missing
`glib-2.0.pc`) now measure — measured on this machine: `cargo clippy
--all-targets -- -D warnings` in `app/src-tauri` finishes clean, and O7 has a
binary to start.

## Platform-gated — skipped, never silently green

The gate runs the eyes step with `EYES_REQUIRED=1`, so a machine with no
browser gets a red step whose own output says how to fix it — a skipped eyes
can never read as a pass. CI runs the node half of the gate on every push
(`.github/workflows/ci.yml`, the step that names each tool with its self-test
first) and the licence rule once per target in its own `licences` matrix, because
a fence in a file no CI calls is a document. The rest of these are reported by the checker on
every run, with what they need:

* **The eyes step** — needs a browser (Edge on Windows, or `EYES_BROWSER`).
* **OCR against real tesseract** — the engine's absence is pinned as a
  sentence; a real run needs tesseract with the `heb` traineddata.
* **WebKitGTK and macOS WebKit** — never seen; the CI matrix builds and lints
  them, it does not look at them.
* **The semantic lane on a real shelf** — needs the model weights and the
  two-library shelf.
* **Ksav interop** — CI checks out Ksav beside this tree and catches drift; a
  live pen is a machine this desk does not have.

