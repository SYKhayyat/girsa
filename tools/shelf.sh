#!/usr/bin/env bash
# shelf.sh — keep the shelf, and prove you still have it.
#
#   ./tools/shelf.sh verify              compare every work against docs/shelf/manifest.json
#   ./tools/shelf.sh lock-check          compare your build against the published lock
#   ./tools/shelf.sh save /run/media/x   write one archive you can carry
#   ./tools/shelf.sh restore <archive>   put it back, then verify
#
# ## What is worth keeping, and what is not
#
# Three things make this shelf, and only one of them is expensive:
#
#   1. **The recipe** — `tools/build-a-shelf.mjs`, `tools/normalize-library.mjs`,
#      and the 23 rulings in `docs/shelf/aliases.json`. It is all in git, it is
#      the part that took reading fifty pairs by hand, and a clone reproduces it
#      with nothing but `build-a-shelf --union`.
#   2. **The library** — `libraries/otzaria-union`, 5.9 GB of seforim, the only
#      artefact that is neither in git nor re-downloadable in one command: it is
#      Otzaria's two releases plus OtzarLib, de-duplicated by the rulings above.
#   3. **The corpus and index** — 13 GB + 6 GB, and **derivable**: `girsa-import`,
#      `girsa-link-import`, `girsa-link-types`, `girsa-companions` and
#      `girsa-index build` rebuild them from the library in about forty minutes.
#      Losing them costs an evening of the machine, not a day of a person.
#
# So `save` archives the library and the personal layer — twelve gigabytes at
# most, five at least — and nothing else. The corpus is deliberately left out.
#
# ## Why the manifest is the point
#
# `docs/shelf/manifest.json` is the sha256 of all 8,743 works. A copy you cannot
# check is a copy you have to trust, and this is a shelf where one silently
# missing sefer is the whole failure mode the project is organised against. So
# `verify` is not optional here and `restore` runs it before it says done.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
library="$here/libraries/otzaria-union"
manifest="$here/docs/shelf/manifest.json"
personal="$here/personal"

command=${1:-verify}

verify() {
  [ -d "$library" ] || { echo "no library at $library" >&2; return 1; }
  [ -f "$manifest" ] || { echo "no manifest at $manifest" >&2; return 1; }
  python3 - "$library" "$manifest" <<'PY'
import hashlib, json, os, sys
library, manifest = sys.argv[1], sys.argv[2]
works = json.load(open(manifest))
missing, wrong, ok = [], [], 0
for work in works:
    # `at` is relative to the library's `אוצריא/` tree, not to its root.
    path = os.path.join(library, "אוצריא", work["at"])
    if not os.path.exists(path):
        missing.append(work["at"]); continue
    if os.path.getsize(path) != work["size"]:
        wrong.append((work["at"], "size")); continue
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    if digest.hexdigest() != work["sha256"]:
        wrong.append((work["at"], "sha256")); continue
    ok += 1
print(f"   {ok}/{len(works)} works match the manifest")
for at in missing[:5]:
    print(f"   missing  {at}")
for at, why in wrong[:5]:
    print(f"   changed  {at}  ({why})")
sys.exit(0 if ok == len(works) else 1)
PY
}

save() {
  dest=${1:?usage: tools/shelf.sh save <directory>}
  [ -d "$library" ] || { echo "no library at $library" >&2; return 1; }
  mkdir -p "$dest"
  stamp=$(date +%Y-%m-%d)
  archive="$dest/girsa-shelf-$stamp.tar.zst"
  echo "   writing $archive"
  # The library, the personal layer, and the manifest beside them, so the
  # archive can be checked without this repository.
  tar --zstd -cf "$archive" \
    -C "$here" \
    libraries/otzaria-union \
    docs/shelf/manifest.json \
    docs/shelf/aliases.json \
    docs/shelf/near-misses.json \
    $( [ -d "$personal" ] && echo personal )
  ls -lh "$archive" | awk '{print "   " $5 "  " $9}'
  echo "   verify it before you trust it:"
  echo "     sha256sum $archive"
}

restore() {
  archive=${1:?usage: tools/shelf.sh restore <archive>}
  [ -f "$archive" ] || { echo "no archive at $archive" >&2; return 1; }
  echo "   unpacking $archive into $here"
  tar --zstd -xf "$archive" -C "$here"
  echo "   now rebuilding what is derivable:"
  echo "     nix develop --command bash -c 'target/release/girsa-import corpus libraries/otzaria-union'"
  echo "     … then girsa-link-import, girsa-link-types, girsa-companions, girsa-index build"
  verify
}

# The lock, checked the cheap way: a machine that has never seen this shelf
# builds its own from the releases named in `docs/shelf/shelf.lock.json` and
# compares the hash of the manifest it produced. One hash instead of 8,743.
lock-check() {
  lock="$here/docs/shelf/shelf.lock.json"
  [ -f "$lock" ] || { echo "no lock at $lock" >&2; return 1; }
  built="$library/manifest.json"
  [ -f "$built" ] || { echo "no manifest in $library — run normalize-library.mjs first" >&2; return 1; }
  want=$(python3 -c "import json;print(json.load(open('$lock'))['output']['manifest_sha256'])")
  have=$(sha256sum "$built" | cut -d' ' -f1)
  if [ "$want" = "$have" ]; then
    echo "   the same shelf: manifest $have matches the lock"
  else
    echo "   a different shelf" >&2
    echo "     lock says  $want" >&2
    echo "     you built  $have" >&2
    echo "   Either an input moved (check the release hashes in the lock) or the" >&2
    echo "   normaliser changed. Diff the two manifests to see which works differ." >&2
    return 1
  fi
}

case "$command" in
  verify) verify ;;
  lock-check) lock-check ;;
  save) save "${2:-}" ;;
  restore) restore "${2:-}" ;;
  *) echo "usage: tools/shelf.sh verify | lock-check | save <dir> | restore <archive>" >&2; exit 2 ;;
esac
