#!/usr/bin/env bash
# Re-count the numbers `README.md` marks, and write them back.
#
#   tools/readme-numbers.sh
#
# The other half of `the_numbers_in_the_readme_are_measurements`, which fails
# when a marked number has gone stale. That test is the gate; this is the fix,
# so nobody hand-edits a count and gets it wrong in the other direction.
#
# Same shape as `check-card.sh` and `check-ksav-fixture.sh`: the tree is the
# source, the file is the copy, and a copy nothing regenerates is a copy that
# rots.
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)" || exit 1
cd "$here" || exit 1

# 4686 → 4,686, so a reader takes it in at a glance. The test strips the commas
# before comparing, so either spelling passes and this is the one that reads.
#
# Not `printf "%'d"`: that needs a locale git-bash on Windows does not have, and
# returns the number unpunctuated without saying so.
thousands() {
  echo "$1" | sed -e :a -e 's/\(.*[0-9]\)\([0-9]\{3\}\)/\1,\2/;ta'
}

# The pages that carry markers. `docs/tools.md` joined `README.md` when the
# word *fifteen* on it went stale for the second time, and `spec.md` joined both
# under #34: the counts in the highest-authority document were the only ones in
# the tree nothing recounted. The test reads the same list, in the same order, as
# `PAGES`.
#
# A marker this script does not know is left alone rather than rewritten — the
# two §2.3 counts are read back by `girsa-import` on a shelf, which is the only
# program that can measure them.
#
# `docs/coverage.md` is the fourth. Its table of surfaces counted in words, and
# every count on it had gone stale — the page that says which claims in this
# tree are checked, making a dozen that were not.
PAGES="README.md docs/tools.md spec.md docs/coverage.md"

set_marked() {
  local name="$1" value
  # The spaces come off first. BSD `wc -l` right-aligns what it prints, so on
  # macOS a count arrives as `      15` and went into the page as
  # `**      15**` — which the test read as 15, because its reader stops at a
  # space, and so said nothing about a page nobody would commit. Here, once,
  # rather than at each `wc`: the next count somebody adds will use it bare too.
  value="$(thousands "$(printf '%s' "$2" | tr -d '[:space:]')")"
  # `[0-9]` first, so the pattern cannot match the empty string between the
  # markdown emphasis and the marker and insert a second copy of the number
  # beside the one already there. It did exactly that on its first run.
  #
  # No `sed -i`: that is a GNU extension BSD sed does not share — on macOS it
  # either refuses or demands an argument for the backup suffix, and the run
  # reported success having edited nothing. No `perl -i` either, for the same
  # reason one comment down: on Windows it refuses an in-place edit without a
  # backup suffix and fails quietly enough to look like success. So: write
  # beside and move over — which is also this repository's own doctrine for
  # every whole-file write — and let a failed rewrite say so.
  # Every page, because a marker's name is not owned by one of them: `bins` is
  # claimed in both, and a name that moves between pages must not need this
  # script edited to follow it.
  for page in $PAGES; do
    if ! sed "s/[0-9][0-9,]*\(\**\)<!--=$name-->/$value\1<!--=$name-->/g" "$page" > "$page.tmp"; then
      echo "could not rewrite $page for $name" >&2
      rm -f "$page.tmp"
      exit 1
    fi
    mv -f "$page.tmp" "$page"
  done
}

# **The prefix, not the whole attribute**, and this line said the whole
# attribute for as long as the test's did not.
#
# The day every command in the shell became `#[tauri::command(async)]` — so one
# blocked call could not hold the window still — the exact pattern stopped
# matching 135 of the 138. The test was fixed and its comment says so; this
# script is the *other half of that pair* and was left counting 3. So the one
# command both documents name as the way to repair a stale number would have
# written `3` into the README's `commands`, and the gate's next run would have
# failed on a number a reader had just been told to trust.
#
# Nothing caught it because a generator is only run when a number moves, and
# the numbers that moved since — the two line counts — are spelled the same way
# on both sides. Two lists again, one of them nobody edits.
# The **directory**, not one file. #68 began moving commands out of `lib.rs`, and
# `grep` over that file alone would have counted 138 while the tree had 139 — the
# same shape as the paragraph above, one split later (#72).
set_marked commands       "$(find app/src-tauri/src -name '*.rs' -print0 \
                             | xargs -0 grep -hcE '^[[:space:]]*#\[tauri::command' \
                             | awk '{n += $1} END {print n + 0}')"
# The **directory**, for the reason `commands` above took it: after #68 the shell is
# twenty-odd files under `app/src-tauri/src`, and a count of `lib.rs` alone answered a
# question about one file while the README asked about the shell.
set_marked shell-lines    "$(find app/src-tauri/src -name '*.rs' -print0 \
                             | xargs -0 cat | wc -l)"
# `*/Cargo.toml`, which is what the test counts: a directory under `crates/`
# with no manifest in it is not a crate, and the two halves should not be able
# to disagree about that either.
set_marked crates         "$(ls -d crates/*/Cargo.toml | wc -l)"
set_marked bins           "$(ls crates/*/src/bin/*.rs | wc -l)"
set_marked examples       "$(ls crates/*/examples/*.rs | wc -l)"
set_marked window-modules "$(ls app/src/*.ts | wc -l)"
set_marked styles-lines   "$(wc -l < app/src/styles.css)"
# `rules` was the one marker this script did not cover, so the README's *25
# checks* had to be hand-edited the first time somebody added a check — which is
# the same failure the note above is about, one marker over: a copy nothing
# regenerates is a copy that rots, and the reader who is told to run this script
# to fix a stale number would have been handed a README that was still stale.
# Counted the way the test counts it: `#[test]` in one file.
set_marked rules         "$(grep -c '^#\[test\]' crates/girsa-app/tests/the_rules_this_repository_wrote_down.rs)"
# The modes `spec.md §9.3` counts. The variants of `girsa_search::Mode`, counted
# the way the test counts them — from the enum's own head to the brace that
# closes it — so a sixth mode added to the rust moves the number in the document.
# What `docs/coverage.md` counts: the window's test files beside the modules
# they hold, and each crate's integration files. A crate is in this loop for
# having a `tests/` directory, which is the test's rule too, so a crate that
# gains its first integration file is counted without this script being told.
set_marked window-tests "$(ls app/test/*.test.mjs | wc -l)"
for tests in crates/*/tests; do
  [ -d "$tests" ] || continue
  crate="$(basename "$(dirname "$tests")")"
  set_marked "integration-$crate" "$(find "$tests" -maxdepth 1 -name '*.rs' | wc -l)"
done
set_marked search-modes "$(sed -n '/^pub enum Mode {$/,/^}$/p' crates/girsa-search/src/lib.rs \
                           | sed '1d' \
                           | grep -cE '^[[:space:]]+[A-Z][A-Za-z0-9_]*([[:space:]]*\{.*\})?,*$')"

echo "Numbers re-counted in: $PAGES"
echo "The check is: cargo test -p girsa-app --test the_numbers_in_the_readme_are_measurements"
