#!/usr/bin/env node
// Build a whole shelf from a fresh clone, in one command.
//
//     node tools/build-a-shelf.mjs corpus --download-otzaria
//
// Everything Girsa needs to be a library rather than an empty window: Sefaria
// fetched, a `.txt` library downloaded and unpacked, both imported onto
// permanent ids, the link graph built, the caches that read it backwards, and
// which seforim are worth opening beside which, and the search index. Six
// steps, in the order they have to happen, with the two downloads that were
// previously a paragraph telling you to go and get them.
//
// # Why this exists
//
// The steps were written down in four places and performed by hand. Written
// down is not the same as reproducible: a shelf built by reading a table and
// typing is a shelf whose exact contents nobody can recreate, including the
// person who built it. This is the difference between *here is how* and *here*.
//
// **The order below is the order.** `docs/tools.md` is the list a reader types
// and `docs/the-libraries.md` says what each step's absence costs, but neither
// decides the sequence — this array does, and
// `crates/girsa-app/tests/the_shelf_build_order_is_written_once.rs` reads it out
// of this file and demands the prose agree, in order. A step that exists here
// and in no document is a step nobody runs; a step in a document and not here is
// a step this command silently leaves out, which is how `girsa-companions` went
// missing from a shelf that looked built (lamdan item 7, audit/README.md).
//
// And a step whose input nothing produces is not a step at all: `lexicon.tsv`
// used to be an example's job, which is not a step anybody can be relied on to
// have run, so `girsa-import` writes it now (#65).
//
// # It stops rather than half-doing
//
// Every step checks whether its output is already there and skips it if so, so
// an interrupted run is resumed by running it again. Any step that fails ends
// the run — a shelf missing its middle is worse than a shelf that is obviously
// not built, and `girsa-link-types` in particular fails *silently useful*: skip
// it and every daf simply has no mefarshim, which reads exactly like a sefer
// nobody wrote on.
//
// "Already there" is a claim this file has to be able to keep. For the
// downloads that means **bytes verified against content-length**, with a
// sidecar marker written only once the count agrees — a truncated archive is
// deleted, never cached. The marker records the sha256 of what was verified,
// and the archive is **measured against it again before every unpacking**: one
// that is no longer the file that was verified is refused — the file, the hash
// it expected and the hash it has — and so is one with no recorded hash at
// all, and so is a record whose archive has disappeared. None is unpacked,
// deleted or quietly fetched again (#21). For the long steps that call the binaries, whose
// outputs are megabytes of derived files nobody wants to stat one by one, it
// means a `.done` marker under `<corpus>/.shelf-build/`, written after the
// step exits zero and naming the library the step was done for. Delete a
// marker (or the folder) to make a step run again.
//
// # A newer library
//
// Nothing here goes looking for one. But when the archive beside the shelf is
// not the one the library was unpacked from, a run carries it through: it is
// unpacked beside the library and renamed into its place once it is whole, and
// every step whose marker names another library runs again (#21). The library
// used to be a folder with something in it and a step a file with a date in
// it, so a newer archive was *already unpacked* and *already done* five times,
// and so was a third of a library left by an unpacking that stopped.
//
// A run that stops on the way leaves a shelf between two libraries, and such a
// shelf reads like any other. So each step writes `<step>.started` before it
// runs, and every run after it, and `--dry-run`, says step by step which
// library each part of the shelf is from and which step did not finish.

import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  closeSync,
  createReadStream,
  createWriteStream,
  existsSync,
  mkdirSync,
  openSync,
  readdirSync,
  readFileSync,
  readSync,
  renameSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { Readable, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";
import { crc32 as zlibCrc32, createInflateRaw } from "node:zlib";

/**
 * The library is a **release asset**, not a tree in the repository.
 *
 * Both of its homes carry converters and workflows; the seforim are built by CI
 * and published as `otzaria_latest.zip`. So there is no git history to recover a
 * book from, and the two homes differ in the way that matters here:
 *
 * - `Sivan22/otzaria-library` has **one** release, `latest`, published
 *   2024-12-23, and has not been pushed to since 2025-02-01. Its zip holds 5,962
 *   `.txt` files, one per volume, `metadata.json` with 7,041 entries, and no
 *   `links/` tree inside it.
 * - `Otzaria/otzaria-library` publishes one every few days — 100+ releases by
 *   2026-12-17 — and its zip has grown from 1,529 to 2,947 `.txt` files between
 *   July and December 2026. Files are whole seforim rather than volumes (one
 *   reaches 60 MB), it carries `links/`, `alt_toc/` and
 *   `otzaria_release_provenance.json`, and `metadata.json` is at 9,572 entries.
 *
 * This used to be a constant pointing at the first of those, which meant a
 * fresh shelf was built from a mirror two years old while the living library
 * went on growing — the acharonim in `spec.md` §2.3 are in the second and were
 * in neither, so the constant is now a default and not a fact (#90).
 *
 * A shelf is built from **both** releases plus OtzarLib, collapsed by
 * `tools/normalize-library.mjs` once they are on disk (`--union`): importing
 * the 2026 release alone merges with Sefaria at 17 works against the mirror's
 * 5,637 because volumes are merged and the titles are Otzaria's own (#92).
 * The repository is a flag with the maintained one as its default, so a run
 * says which library it used and can be told otherwise.
 */
const OTZARIA_REPO = "Otzaria/otzaria-library";
const OTZARLIB_GIT = "https://github.com/gwngdwl/seforim.git";

/**
 * The newest `otzaria_latest.zip` in a repository, through the API.
 *
 * Through the API and not by URL: that repository's tags are content-addressed
 * (`library-links-50092592439-1-af8a84aad326`), so `releases/download/latest/…`
 * — which is what the old mirror accepted — is a 404 there.
 */
async function libraryAsset(repo) {
  const response = await fetch(`https://api.github.com/repos/${repo}/releases?per_page=20`, {
    headers: { accept: "application/vnd.github+json" },
  });
  if (!response.ok) {
    throw new Error(
      `${repo}: ${response.status} ${response.statusText}. The library is a release asset and\n` +
        `its newest tag is content-addressed, so it cannot be guessed. Pass --otzaria <path>\n` +
        `for a library on disk, or --otzaria-url <url> for one you have the address of.`,
    );
  }
  for (const release of await response.json()) {
    const assets = release.assets ?? [];
    const asset = assets.find((one) => one.name === "otzaria_latest.zip");
    if (!asset) continue;
    // The release also publishes the provenance of the archive: its sha256 and
    // size. Downloading it is one small request and turns "the server sent this
    // many bytes" into "these are the bytes the release says it published".
    const provenance = assets.find((one) => one.name === "otzaria_release_provenance.json");
    console.log(
      `   newest in ${repo}: ${release.tag_name} (${release.published_at.slice(0, 10)}), ` +
        `${(asset.size / 1048576).toFixed(0)} MB`,
    );
    return {
      url: asset.browser_download_url,
      provenanceUrl: provenance?.browser_download_url ?? null,
      repo,
      tag: release.tag_name,
    };
  }
  throw new Error(`${repo}: no release there carries otzaria_latest.zip`);
}

/**
 * The sha256 and size a release says its archive has.
 *
 * `otzaria_release_provenance.json` sits beside `otzaria_latest.zip` in the
 * maintained repository's release. Without it a download could only be held
 * to its `content-length`, which is a length, not a proof of the bytes.
 */
async function archiveProvenance(url) {
  const response = await fetch(url, { headers: { accept: "application/json" } });
  if (!response.ok) throw new Error(`${url} — ${response.status} ${response.statusText}`);
  const document = await response.json();
  const asset = document.asset;
  if (
    !asset ||
    typeof asset.sha256 !== "string" ||
    !/^[0-9a-f]{64}$/.test(asset.sha256) ||
    !Number.isSafeInteger(asset.size) ||
    asset.size <= 0
  ) {
    throw new Error(`${url} has no asset sha256 and size to hold the archive to`);
  }
  console.log(`   release provenance: sha256 ${asset.sha256}, ${asset.size} bytes`);
  return { sha256: asset.sha256, size: asset.size, tag: document.tag };
}

/** Where the archive comes from: given, or resolved through the API. */
async function libraryZip() {
  const given = value("--otzaria-url");
  if (given) return { url: given, expected: null };
  const chosen = await libraryAsset(value("--otzaria-repo") ?? OTZARIA_REPO);
  const expected = chosen.provenanceUrl ? await archiveProvenance(chosen.provenanceUrl) : null;
  if (!expected) {
    console.log("   no otzaria_release_provenance.json in this release; recording what arrives");
  }
  return { url: chosen.url, expected, tag: chosen.tag, repo: chosen.repo };
}

/**
 * The folder a `.txt` library keeps its seforim in, which is how one is known:
 * a tree with this folder in it is a library, and one without is not.
 */
const SEFORIM = "\u05d0\u05d5\u05e6\u05e8\u05d9\u05d0";

/** What OtzarLib's own README says, which anybody taking it should read. */
const OTZARLIB_TERMS = `
  OtzarLib states that parts of its contents are subject to copyright and are
  forbidden for public distribution, copying or commercial use; that the files
  are for private use only; and that uploading them waives nothing. The
  repository carries no licence.

  Girsa does not fetch it by default, does not ship it, and does not
  redistribute it. Passing --otzarlib is you choosing to put it on your own
  machine, and the terms above are between you and whoever wrote them.
`;

const argv = process.argv.slice(2);
/** The flags that take a value, so the value is not read as a word. */
const TAKES_A_VALUE = new Set([
  "--otzaria",
  "--otzaria-repo",
  "--otzaria-url",
  "--index",
  "--personal",
  "--libraries",
  "--tools",
]);
const has = (flag) => argv.includes(flag);
const value = (flag) => {
  const at = argv.indexOf(flag);
  return at >= 0 ? (argv[at + 1] ?? null) : null;
};
const words = argv.filter(
  (a, i) => !a.startsWith("--") && !(i > 0 && TAKES_A_VALUE.has(argv[i - 1])),
);
const dryRun = has("--dry-run");

// Imported by a test, this file is a library of its functions and not a run.
const isMain =
  typeof process.argv[1] === "string" &&
  resolve(process.argv[1]) === fileURLToPath(import.meta.url);
const invoked = isMain ? words : words.slice(0, 1).length ? words : ["."];

if (isMain && (words.length !== 1 || has("--help") || has("-h"))) {
  console.log(`usage: node tools/build-a-shelf.mjs <corpus> [options]

  <corpus>              where the shelf is written. 15 GB when it is done.

  --otzaria <path>      an Otzaria library already on disk
  --download-otzaria    fetch and unpack it instead (1.30 GB)
  --otzaria-repo <o/n>  which repository the library comes from
                        (default: Otzaria/otzaria-library — the maintained one;
                        Sivan22/otzaria-library is the frozen 2024-12 mirror)
  --otzaria-url <url>   the exact archive to fetch, instead of asking the API
  --otzarlib            also clone OtzarLib and lay it out — read its terms,
                        printed when you pass it
  --union               collapse all the libraries into one tree first, so the
                        same sefer is imported once (see #92)
  --libraries <path>    where downloaded libraries are unpacked
                        (default: a libraries/ folder beside <corpus>)
  --index <path>        where the search index goes (default: ./index)
  --personal <path>     your own layer (default: ./personal)
  --tools <path>        a folder that already holds the girsa-* binaries.
                        Nothing is compiled, and a binary that is not there
                        ends the run before it starts
  --skip-search         stop before the search index, which is the long step
  --dry-run             print every command and run none of them

  Steps already done are skipped, so an interrupted run resumes by being run
  again. Nothing is deleted except a library tree this script generated itself.`);
  process.exit(words.length === 1 ? 0 : 2);
}

const corpus = resolve(invoked[0]);
const index = resolve(value("--index") ?? "index");
// Downloaded libraries land here rather than in whatever directory this was
// run from. A fresh clone is run from the repository root, and 1 GB of
// somebody else's seforim appearing as untracked files inside it is not a
// thing to do to a person.
const librariesDir = resolve(value("--libraries") ?? join(corpus, "..", "libraries"));
const personal = resolve(value("--personal") ?? "personal");
const toolsDir = value("--tools") ? resolve(value("--tools")) : null;
// `fileURLToPath`, never `.pathname`. The latter stays percent-encoded, so a
// checkout under `C:\Users\Some One\` resolves to `Some%20One` and every path
// built from it points at nothing. The window suite forbids the other form by
// name, and caught this line.
const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");

let step = 0;
const say = (message) => console.log(`\n── ${++step} · ${message}`);

/** The long step that is running, so that a failure can say which it was. */
let inStep = null;

/** Run a command, echoing it, and stop the whole run if it fails. */
function run(command, args, options = {}) {
  console.log(`   ${command} ${args.join(" ")}`);
  if (dryRun) return;
  const result = spawnSync(command, args, { stdio: "inherit", ...options });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    console.error(`\n${command} exited ${result.status}. Nothing after this has run.`);
    if (inStep) {
      console.error(
        `${inStep} did not finish. The seforim the shelf held are still there to be read; what this\n` +
          `step had begun to write is part old and part new until it finishes. Run this again\n` +
          `and it goes on from ${inStep}.`,
      );
    }
    process.exit(result.status ?? 1);
  }
}

/**
 * A Girsa binary, built in release if it is not there yet.
 *
 * `cargo run` would rebuild-check on every call and print its own noise between
 * steps; building once up front and then calling the executables keeps the
 * output of a two-hour run readable.
 */
const CRATE_OF = {
  "girsa-fetch": "girsa-corpus",
  "girsa-import": "girsa-corpus",
  "girsa-link-import": "girsa-link",
  "girsa-link-types": "girsa-link",
  "girsa-index": "girsa-search",
  "girsa-companions": "girsa-app",
};
const fileOf = (name) => (process.platform === "win32" ? `${name}.exe` : name);
function tool(name) {
  // A folder of binaries somebody was handed: `main` has already refused the
  // run if one of them is missing, so there is nothing here to build.
  if (toolsDir) return join(toolsDir, fileOf(name));
  const exe = join(root, "target", "release", fileOf(name));
  if (!existsSync(exe) && !dryRun) {
    run("cargo", ["build", "--release", "-p", CRATE_OF[name], "--bin", name], { cwd: root });
  }
  return exe;
}

/**
 * How much of an entry is held at once while it is checked. The library is
 * 1.28 GB and may hold entries larger than 1 GB, so an entry is read and
 * inflated in chunks of this size and its CRC32 is carried forward, never
 * buffered whole.
 */
const ENTRY_CHUNK = 256 * 1024;

/** Read exactly `length` bytes at `position`, or say the file ended early. */
function readAt(fd, position, length) {
  const buffer = Buffer.alloc(length);
  let read = 0;
  while (read < length) {
    const got = readSync(fd, buffer, read, length - read, position + read);
    if (got === 0) throw new Error("the file ended early");
    read += got;
  }
  return buffer;
}

/**
 * The bytes at [start, start + length) as bounded chunks, read as they are
 * needed. Nothing here ever holds an entry whole.
 */
function* chunksAt(fd, start, length) {
  let at = 0;
  while (at < length) {
    const want = Math.min(ENTRY_CHUNK, length - at);
    yield readAt(fd, start + at, want);
    at += want;
  }
}

/**
 * Hold a zip archive to the CRC32 it records for each entry.
 *
 * The archive's sha256 says which bytes arrived whole; it does not say the
 * bytes inside are whole. That is what each entry's recorded CRC32 is for,
 * and it is checked here rather than left to the extractor because not every
 * extractor checks it: PowerShell's `Expand-Archive` unpacked a corrupt entry
 * and exited 0 on the macOS runner, where `powershell` sits beside `unzip`
 * and `tar`. A corrupt archive that a lax extractor accepts is then
 * renamed into the library's place and the shelf that was there is gone.
 *
 * Entries are streamed through in bounded chunks — stored bytes read a chunk
 * at a time, deflated bytes inflated by a stream — and the CRC32 is carried
 * from chunk to chunk, so an entry larger than 1 GB costs no more memory than
 * one of a few kilobytes. Entries stored or deflated are read and checked; an
 * entry that is a directory, encrypted, or uses a method this does not decode
 * is left to the extractor. A truncated archive has no central directory to
 * check and fails here too.
 */
async function verifyZip(archive) {
  const fd = openSync(archive, "r");
  try {
    const size = statSync(archive).size;
    const tail = Math.min(size, 65557);
    const end = readAt(fd, size - tail, tail);
    let eocd = -1;
    for (let at = tail - 22; at >= 0; at -= 1) {
      if (end.readUInt32LE(at) === 0x06054b50) {
        eocd = at;
        break;
      }
    }
    if (eocd < 0) throw new Error("there is no end-of-central-directory record");
    let total = end.readUInt16LE(eocd + 10);
    let directorySize = end.readUInt32LE(eocd + 12);
    let directoryStart = end.readUInt32LE(eocd + 16);
    if (total === 0xffff || directorySize === 0xffffffff || directoryStart === 0xffffffff) {
      const locator = eocd - 20;
      if (locator < 0 || end.readUInt32LE(locator) !== 0x07064b50) {
        throw new Error("the zip64 end-of-central-directory locator is missing");
      }
      const at = Number(end.readBigUInt64LE(locator + 8));
      const zip64 = readAt(fd, at, 56);
      if (zip64.readUInt32LE(0) !== 0x06064b50) {
        throw new Error("the zip64 end-of-central-directory record is missing");
      }
      total = Number(zip64.readBigUInt64LE(32));
      directorySize = Number(zip64.readBigUInt64LE(40));
      directoryStart = Number(zip64.readBigUInt64LE(48));
    }
    if (directoryStart + directorySize > size) {
      throw new Error("the central directory is not all there");
    }
    const directory = readAt(fd, directoryStart, directorySize);
    let at = 0;
    for (let n = 0; n < total; n += 1) {
      if (at + 46 > directory.length || directory.readUInt32LE(at) !== 0x02014b50) {
        throw new Error(`central directory entry ${n + 1} is not there`);
      }
      const flags = directory.readUInt16LE(at + 8);
      const method = directory.readUInt16LE(at + 10);
      const checksum = directory.readUInt32LE(at + 16);
      let compressed = directory.readUInt32LE(at + 20);
      let uncompressedSize = directory.readUInt32LE(at + 24);
      const nameLength = directory.readUInt16LE(at + 28);
      const extraLength = directory.readUInt16LE(at + 30);
      const commentLength = directory.readUInt16LE(at + 32);
      let local = directory.readUInt32LE(at + 42);
      const nameStart = at + 46;
      const extraStart = nameStart + nameLength;
      const extraEnd = extraStart + extraLength;
      const next = extraEnd + commentLength;
      if (next > directory.length) {
        throw new Error(`central directory entry ${n + 1} is not all there`);
      }
      const name = directory.toString("utf8", nameStart, extraStart);
      // The zip64 extended information field names only the values whose
      // central-directory slot is the sentinel, in this fixed order:
      // uncompressed size, compressed size, local-header offset, disk number.
      // A field that is not a sentinel is absent from the extra field, not a
      // zero placeholder, so what is read depends on which slots are 0xffffffff.
      if (compressed === 0xffffffff || uncompressedSize === 0xffffffff || local === 0xffffffff) {
        let extra = extraStart;
        let found = false;
        while (extra + 4 <= extraEnd) {
          const id = directory.readUInt16LE(extra);
          const length = directory.readUInt16LE(extra + 2);
          const fieldStart = extra + 4;
          const fieldEnd = fieldStart + length;
          if (fieldEnd > extraEnd) {
            throw new Error(`${name}: its extra field runs past the central directory`);
          }
          if (id === 0x0001) {
            let field = fieldStart;
            if (uncompressedSize === 0xffffffff) {
              if (field + 8 > fieldEnd) {
                throw new Error(`${name}: the zip64 extra field is too short`);
              }
              uncompressedSize = Number(directory.readBigUInt64LE(field));
              field += 8;
            }
            if (compressed === 0xffffffff) {
              if (field + 8 > fieldEnd) {
                throw new Error(`${name}: the zip64 extra field is too short`);
              }
              compressed = Number(directory.readBigUInt64LE(field));
              field += 8;
            }
            if (local === 0xffffffff) {
              if (field + 8 > fieldEnd) {
                throw new Error(`${name}: the zip64 extra field is too short`);
              }
              local = Number(directory.readBigUInt64LE(field));
              field += 8;
            }
            found = true;
            break;
          }
          extra = fieldEnd;
        }
        if (!found) throw new Error(`${name}: there is no zip64 extra field`);
      }
      at = next;
      if (name.endsWith("/") || (flags & 1) !== 0) continue;
      if (method !== 0 && method !== 8) continue;
      if (local + 30 > size) throw new Error(`${name}: there is no local header`);
      const header = readAt(fd, local, 30);
      if (header.readUInt32LE(0) !== 0x04034b50) {
        throw new Error(`${name}: there is no local header`);
      }
      const dataStart = local + 30 + header.readUInt16LE(26) + header.readUInt16LE(28);
      if (dataStart + compressed > size) throw new Error(`${name}: ends past the end of the file`);
      let unpackedBytes = 0;
      let digest = 0;
      if (method === 0) {
        for (const chunk of chunksAt(fd, dataStart, compressed)) {
          unpackedBytes += chunk.length;
          digest = zlibCrc32(chunk, digest);
        }
      } else {
        const check = new Writable({
          write(chunk, _encoding, done) {
            unpackedBytes += chunk.length;
            digest = zlibCrc32(chunk, digest);
            done();
          },
        });
        try {
          await pipeline(
            Readable.from(chunksAt(fd, dataStart, compressed), { objectMode: false }),
            createInflateRaw(),
            check,
          );
        } catch (error) {
          throw new Error(`${name}: ${error.message}`);
        }
      }
      if (unpackedBytes !== uncompressedSize) {
        throw new Error(`${name}: unpacked to ${unpackedBytes} bytes, not ${uncompressedSize}`);
      }
      if (digest !== checksum) throw new Error(`${name}: fails its checksum`);
    }
  } finally {
    closeSync(fd);
  }
}

/**
 * Unpack an archive with whatever this machine has, in the order that has a
 * chance of working for the archive it was given.
 *
 * The order used to be fixed — `tar`, `unzip`, `powershell` — for the stated
 * reason that bsdtar is `tar` on Windows 10+ and macOS and does read zips. That
 * is true there and false on Linux, where `tar` is GNU tar: every Linux run
 * printed five errors (`tar: This does not look like a tar archive`, two
 * `Archive contains '\357*{…' where numeric off_t value expected`, `Exiting with
 * failure status`) before the `unzip` that worked (#89). A failure that is
 * expected is not printed at all now — each candidate's stderr is kept and
 * shown only when every candidate has failed.
 *
 * `rar` is in the list because the OtzarLib checkout keeps most of its books in
 * RAR5 archives, which neither tar nor unzip reads and p7zip 17.05 refuses
 * outright (`Can not open the file as archive`); `unar` reads them (#91).
 */
async function unzip(archive, into) {
  const named = archive.toLowerCase();
  // Held to its own checksums before an extractor is trusted with it: a zip
  // that would not unpack to the end must fail here, while the library that
  // stands is still the library.
  if (named.endsWith(".zip")) {
    try {
      await verifyZip(archive);
    } catch (error) {
      throw new Error(`${archive} is not a whole zip: ${error.message}`);
    }
  }
  mkdirSync(into, { recursive: true });
  const tar = ["tar", ["-xf", archive, "-C", into]];
  const zip = ["unzip", ["-q", "-o", archive, "-d", into]];
  const rar = ["unar", ["-q", "-f", "-o", into, archive]];
  const winzip = [
    "powershell",
    ["-NoProfile", "-Command", `Expand-Archive -LiteralPath '${archive}' -DestinationPath '${into}' -Force`],
  ];
  const unrar = ["unrar", ["x", "-o+", archive, `${into}/`]];
  const sevenZip = ["7z", ["x", "-y", `-o${into}`, archive]];
  let candidates = [tar, zip, rar, winzip];
  if (named.endsWith(".rar")) candidates = [rar, unrar, sevenZip];
  else if (named.endsWith(".zip")) candidates = [zip, tar, winzip];
  else if (/\.(tar|tar\.gz|tgz|tar\.xz|tar\.bz2|tar\.zst)$/.test(named)) {
    candidates = [tar, sevenZip, zip, rar, winzip];
  }

  // The child's locale, so a UTF-8 name in the archive is read as a UTF-8
  // name. bsdtar on macOS under `C`/unset locale turned `אוצריא` into `??????`
  // and the tree looked like no library at all (#80).
  const utf8Locale = process.platform === "darwin" ? "en_US.UTF-8" : "C.UTF-8";
  const locale = {
    ...process.env,
    LANG: process.env.LANG || utf8Locale,
    LC_ALL: process.env.LC_ALL || process.env.LANG || utf8Locale,
  };

  const failures = [];
  for (const [command, args] of candidates) {
    // PowerShell's Expand-Archive is a Windows extractor: on macOS it is
    // installed beside the `unzip` and `tar` that belong there, and it packed
    // a corrupt zip without a word. It is only a fallback where the others
    // are the ones that may be missing.
    if (command === "powershell" && process.platform !== "win32") continue;
    console.log(`   ${command} ${args.join(" ")}`);
    if (dryRun) return;
    const result = spawnSync(command, args, {
      stdio: ["ignore", "inherit", "pipe"],
      env: locale,
    });
    if (!result.error && result.status === 0) return;
    if (result.error) {
      failures.push(`${command}: ${result.error.code ?? result.error.message}`);
      console.log(`   (no ${command} here, trying the next)`);
    } else {
      failures.push(`${command}: exit ${result.status}\n${result.stderr?.toString().trim() ?? ""}`);
      console.log(`   (${command} could not do it, trying the next)`);
    }
  }
  throw new Error(
    `could not unpack ${archive}. Every extractor failed:\n  ${failures.join("\n  ")}\n` +
      `Unpack it by hand and re-run with --otzaria <path>.`,
  );
}

/**
 * Make a Git LFS checkout hold books rather than a pointer to each of them.
 *
 * `--otzarlib` clones a repository that keeps its `.rar` and `.pdf` files in
 * Git LFS. A plain `git clone` writes a 133-byte text file where each archive
 * should be, and every tool downstream treats it as a happy little archive:
 * `lay-out-otzarlib.mjs` places it, the count goes up, and the shelf is quietly
 * a third of what was asked for. Measured: 594 MB of pointers against 3.8 GB of
 * repository, 131 `.txt` laid out of a library whose books are 92% archives.
 *
 * So the pointers are looked for, and `git lfs pull` is run when they are
 * found. When `git-lfs` is not installed the run **stops** — a shelf that is a
 * third of a library is worse than a run that says so.
 */
function settleLfs(clone) {
  const pointers = [];
  const stack = [clone];
  while (stack.length) {
    const dir = stack.pop();
    let entries;
    try {
      entries = readdirSync(dir, { withFileTypes: true });
    } catch {
      continue;
    }
    for (const entry of entries) {
      if (entry.name === ".git") continue;
      const path = join(dir, entry.name);
      if (entry.isDirectory()) {
        stack.push(path);
        continue;
      }
      if (!/\.(rar|pdf|zip|docx)$/i.test(entry.name)) continue;
      // A pointer is a few hundred bytes; a book is not. The size test is what
      // keeps this from reading 8 GB of PDFs to find seven text files.
      if (statSync(path).size > 400) continue;
      if (readFileSync(path, { encoding: "utf8" }).startsWith("version https://git-lfs")) {
        pointers.push(path);
      }
    }
  }
  if (pointers.length === 0) return;
  console.log(
    `   ${pointers.length} of this checkout's archives are Git LFS pointers, not books ` +
      `(${basename(pointers[0])} is ${statSync(pointers[0]).size} bytes)`,
  );
  const pulled = spawnSync("git", ["-C", clone, "lfs", "pull"], {
    stdio: ["ignore", "inherit", "pipe"],
  });
  if (pulled.error || pulled.status !== 0) {
    throw new Error(
      `this checkout has ${pointers.length} Git LFS pointer file` +
        `${pointers.length === 1 ? "" : "s"} (such as ${basename(pointers[0])}), not books, ` +
        `and git-lfs is not installed.\n` +
        `They are 133-byte pointers rather than seforim. Install git-lfs, then\n` +
        `  git -C ${clone} lfs pull\n` +
        `and run again. A shelf built without that holds only the loose .txt files.`,
    );
  }
  console.log("   git lfs pull done — the archives are real now");
}

/**
 * Download to a file, saying how far along it is — and **meaning it**.
 *
 * Three things a dropped connection used to defeat at once: the stream error
 * was swallowed by the loop ending early, `content-length` was read for the
 * progress bar and never checked against what arrived, and the truncated file
 * was left in place to be "resumed" from for ever. Now the count is compared
 * when the stream ends, the write is awaited before anything is claimed, and
 * any failure takes the partial file with it. A release that publishes
 * `otzaria_release_provenance.json` also says the archive's sha256, and the
 * same hash is checked before the bytes are kept (#90); where no provenance
 * asset exists the recorded sha256 is still what the next run is held to.
 *
 * What it answers with is what arrived — the count and the sha256 — which is
 * what the marker records and `held` measures the file against afterwards.
 */
async function download(url, to, expected = null) {
  console.log(`   GET ${url}`);
  if (dryRun) return;
  const response = await fetch(url, { redirect: "follow" });
  if (!response.ok) throw new Error(`${url} — ${response.status} ${response.statusText}`);
  const total = Number(response.headers.get("content-length") ?? 0);
  if (expected && total > 0 && expected.size !== total) {
    throw new Error(
      `${url} — the server says ${total} bytes but the release provenance says ` +
        `${expected.size}; the partial file was deleted`,
    );
  }
  const out = createWriteStream(to);
  const hash = createHash("sha256");
  let seen = 0;
  let printed = 0;
  try {
    for await (const chunk of response.body) {
      seen += chunk.length;
      hash.update(chunk);
      if (!out.write(chunk)) {
        // Backpressure: wait for the drain rather than buffering the whole
        // archive in memory while the disk catches up.
        await new Promise((resume) => out.once("drain", resume));
      }
      const percent = total ? Math.floor((seen / total) * 100) : 0;
      if (percent >= printed + 5) {
        printed = percent;
        process.stdout.write(`\r   ${percent}%  ${(seen / 1048576).toFixed(0)} MB`);
      }
    }
    await new Promise((settled, failed) => {
      out.end((error) => (error ? failed(error) : settled()));
    });
    if (total > 0 && seen !== total) {
      throw new Error(
        `${url} — the connection ended at ${(seen / 1048576).toFixed(0)} MB of ` +
          `${(total / 1048576).toFixed(0)} MB; the partial file was deleted`,
      );
    }
    if (expected && seen !== expected.size) {
      throw new Error(
        `${url} — the archive is ${seen} bytes and the release provenance says ` +
          `${expected.size}; the partial file was deleted`,
      );
    }
  } catch (error) {
    out.destroy();
    rmSync(to, { force: true });
    throw error;
  }
  const sha256 = hash.digest("hex");
  if (expected && sha256 !== expected.sha256) {
    rmSync(to, { force: true });
    throw new Error(
      `${url} — sha256 ${sha256} is not the release provenance's ${expected.sha256}; ` +
        `the file was deleted`,
    );
  }
  process.stdout.write("\n");
  return { bytes: seen, sha256 };
}

/** What a file on disk is: how many bytes, and their sha256. */
async function measured(path) {
  const hash = createHash("sha256");
  let bytes = 0;
  for await (const chunk of createReadStream(path)) {
    bytes += chunk.length;
    hash.update(chunk);
  }
  return { bytes, sha256: hash.digest("hex") };
}

/**
 * The hash a marker says the archive had when it was verified, or why there
 * is none to hold it to.
 *
 * No marker at all is the plainest way to have no hash. One written before
 * the hash was recorded holds a count of bytes and nothing else, and one
 * somebody edited may hold anything. None of them is a verification of
 * content, and `held` refuses on each.
 */
function recorded(marker) {
  const name = basename(marker);
  if (!existsSync(marker)) return { lacks: `there is no ${name} beside it`, absent: true };
  const text = readFileSync(marker, "utf8").trim();
  if (/^\d+$/.test(text)) {
    return { lacks: `${name} records only a length (${text} bytes), from before hashes were kept` };
  }
  try {
    const { bytes, sha256 } = JSON.parse(text);
    if (/^[0-9a-f]{64}$/.test(sha256)) return { bytes, sha256 };
    return { lacks: `${name} has no sha256 in it` };
  } catch {
    return { lacks: `${name} does not say what was verified` };
  }
}

/**
 * Hold an archive on disk to the hash recorded when it was verified, and
 * refuse it if it is no longer that file, if no hash was recorded, or if the
 * record is there and the archive is not.
 *
 * The marker used to be a yes or a no: it existed, so the archive beside it
 * was unpacked, whatever it had become since — a copy that lost a block, a
 * file replaced by hand, a restore from the wrong backup. A marker with no
 * hash in it is the same yes or no, however carefully it was written, and a
 * length that agrees is what a file with one byte changed still has.
 *
 * A verification is a file and a record of it, and each without the other
 * used to be settled by fetching: an archive with no record was deleted and
 * fetched again, a record with no archive was overwritten by whatever came
 * next. Both stop here instead, for different reasons, and say which.
 *
 * Every refusal names the file, the hash it expected and where that was
 * recorded, and what is there. Nothing is deleted and nothing is fetched: an
 * archive this run did not download is not this run's to remove, and a record
 * of an archive that is gone is not this run's to rewrite.
 */
async function held(archive, marker) {
  const record = recorded(marker);
  const expected = record.lacks
    ? `nothing — ${record.lacks}`
    : `sha256 ${record.sha256}${Number.isSafeInteger(record.bytes) ? `, ${record.bytes} bytes` : ""}, ` +
      `recorded in ${basename(marker)}`;
  if (!existsSync(archive)) {
    throw new Error(
      `${archive} has disappeared, so there is nothing to unpack, and nothing was fetched in its place.\n` +
        `   expected:  ${expected}\n` +
        `   on disk:   nothing — the file is not there\n` +
        `A new download would be recorded as though it were that archive. Put it back, or delete\n` +
        `${basename(marker)} to say that a new one is wanted.`,
    );
  }
  const found = await measured(archive);
  const refuse = (why, then) =>
    new Error(
      `${archive} ${why}, so it was not unpacked.\n` +
        `   expected:  ${expected}\n` +
        `   on disk:   sha256 ${found.sha256}, ${found.bytes} bytes\n` +
        then,
    );
  if (record.lacks) {
    throw refuse(
      "has no recorded hash to be held to",
      `Nothing says this is the archive that was downloaded. Delete it` +
        `${record.absent ? "" : ` and ${basename(marker)}`} to fetch it again.`,
    );
  }
  if (found.sha256 !== record.sha256) {
    throw refuse(
      "is not the archive that was verified",
      `It has changed since it was downloaded. Delete it and ${basename(marker)} to fetch it again.`,
    );
  }
  console.log(
    `   the archive is already downloaded and is the one that was verified\n` +
      `   (sha256 ${found.sha256}), skipping`,
  );
  return found.sha256;
}

/** Is this path a directory with anything in it? */
const built = (path) => {
  try {
    return statSync(path).isDirectory() && readdirSync(path).length > 0;
  } catch {
    return false;
  }
};

/**
 * The library in a tree this tool unpacked: the folder that holds the seforim,
 * or nothing when the tree is not there or holds no library. Some builds of
 * the archive nest one level, so it is looked for in both places.
 */
function libraryIn(tree) {
  if (built(join(tree, SEFORIM))) return tree;
  const inner = join(tree, "otzaria_latest");
  return built(join(inner, SEFORIM)) ? inner : null;
}

/**
 * Unpack an archive beside the place the library stands, and give the new
 * tree the library's name only once the whole of it is there.
 *
 * The tree used to be unpacked where it was going, and what told the next run
 * that a library was there was a folder with something in it. So an unpacking
 * that stopped part of the way -- a full disk, a closed terminal -- left a
 * third of a library that every later run took for the library, and imported.
 * Beside-and-rename is the rule the importer keeps for every file it writes;
 * this is the same rule for the one writer of a shelf that did not keep it.
 *
 * The record of which archive a tree came from is the last thing written and
 * the first thing removed. So a tree with a record is a whole tree from that
 * archive, and a tree without one is nothing this tool will vouch for. An
 * unpacking that fails takes what it unpacked with it and leaves the library
 * that was there, record and all.
 */
function declareUnpacked(tree, source) {
  const root = libraryIn(tree) ?? tree;
  const path = join(root, "library.json");
  if (existsSync(path)) return;
  const provenance = source?.repo
    ? `https://github.com/${source.repo}${source.tag ? `/releases/tag/${source.tag}` : ""}`
    : source?.url;
  const version = { edition: "Otzaria" };
  if (provenance) version.provenance = provenance;
  writeFileSync(path, `${JSON.stringify(version, null, 2)}\n`);
}

async function unpackBeside(zip, tree, sha256, source = null) {
  const arriving = `${tree}.arriving`;
  const record = `${tree}.done`;
  console.log(`   unpacking beside ${tree}, which takes that name when it is whole`);
  if (dryRun) return;
  rmSync(arriving, { recursive: true, force: true });
  try {
    await unzip(zip, arriving);
    if (!libraryIn(arriving)) {
      throw new Error(`${zip} unpacked, and there is no ${SEFORIM}/ in what came out of it.`);
    }
  } catch (error) {
    rmSync(arriving, { recursive: true, force: true });
    const stands = libraryIn(tree) && !recorded(record).lacks;
    throw new Error(
      `${error.message}\n` +
        (stands
          ? `The library in ${tree} was left as it was, and is still the library.`
          : `There is no library in ${tree}.`),
    );
  }
  rmSync(record, { force: true });
  rmSync(tree, { recursive: true, force: true });
  renameSync(arriving, tree);
  declareUnpacked(tree, source);
  const made = { sha256, from: basename(zip), at: new Date().toISOString() };
  writeFileSync(record, `${JSON.stringify(made)}\n`);
}

/**
 * The markers of the long steps, and what each one says.
 *
 * A step whose output is "the corpus now contains an import" has no single
 * file to stat, so it writes one: `<step>.done`, under the corpus, dot-named,
 * invisible to the shelf and obvious to anybody who goes looking.
 *
 * **A marker says which library the step was done for.** It used to hold a
 * date, which made it a yes: the day the library beside the shelf was a newer
 * one, every step said *already done* and the run ended on *Done* over the
 * shelf it had found (#21). A step done for another library is not done, and
 * a marker that holds only a date does not say it was done for this one.
 *
 * **And a step that begins is written down first**, in `<step>.started`,
 * which is removed when the step finishes. A run stopped inside a step leaves
 * that file, and it is the only thing that knows the step's output is part
 * the old library's and part the new one's.
 */
const markers = join(corpus, ".shelf-build");
const STEPS = ["import", "links", "types", "companions", "index"];
const doneAt = (step) => join(markers, `${step}.done`);
const begunAt = (step) => join(markers, `${step}.started`);

/** What is said of a library nothing recorded a hash for. */
const UNRECORDED = "a library with no recorded hash";

/** Where the archive on disk came from, for the declaration written beside it. */
let archiveSource = null;

/** The libraries this run has, as a marker names them. Set once they are settled. */
let library = UNRECORDED;

/** What a marker says, or null when there is none. A date alone names no library. */
function marked(path) {
  if (!existsSync(path)) return null;
  const text = readFileSync(path, "utf8").trim();
  try {
    const said = JSON.parse(text);
    if (typeof said.library === "string") return { at: said.at, library: said.library };
  } catch {
    // A date, from before a marker said which library.
  }
  return { at: text, library: null };
}

function mark(path) {
  mkdirSync(markers, { recursive: true });
  writeFileSync(path, `${JSON.stringify({ at: new Date().toISOString(), library })}\n`);
}

/**
 * Was this marker written for the library this run has? One that names no
 * library is taken at its word only where this run has nothing to compare it
 * with either, which is what it always was for a library given by its path.
 */
const isForThis = (marker) =>
  marker.library === library || (marker.library === null && library === UNRECORDED);

/** A step is done when it finished for this library and has not begun again since. */
function isDone(step) {
  const was = marked(doneAt(step));
  const begun = marked(begunAt(step));
  return Boolean(was) && isForThis(was) && (!begun || begun.library === was.library);
}

const forWhich = (marker) =>
  marker.library === null ? "for a library its marker does not name" : `for ${marker.library}`;

/**
 * Say where the shelf stands, when a step began and did not finish or was
 * done for another library than the one this run has.
 *
 * Printed by every run and by `--dry-run`, which changes nothing: a shelf
 * between two libraries reads like any other, and this is where it says so.
 */
function sayWhereItStands() {
  const rows = STEPS.map((step) => ({
    step,
    was: marked(doneAt(step)),
    begun: marked(begunAt(step)),
  }));
  if (!rows.some((row) => row.begun || (row.was && !isForThis(row.was)))) return;
  console.log("\n   This shelf is between two libraries. Its steps stand like this:");
  for (const { step, was, begun } of rows) {
    const said = begun
      ? `began ${forWhich(begun)} and did not finish` +
        (was ? `; before that, done ${forWhich(was)}` : "")
      : was
        ? `done ${forWhich(was)}`
        : "not done";
    console.log(`     ${step.padEnd(11)}${said}`);
  }
  console.log(`   Run to the end, every step is done for ${library}.`);
}

/** Run a step's command unless it is done for this library, and mark it. */
function runStep(step, command, args) {
  const was = marked(doneAt(step));
  const begun = marked(begunAt(step));
  if (isDone(step)) {
    console.log("   already done, skipping");
    if (begun && !dryRun) rmSync(begunAt(step), { force: true });
    return;
  }
  if (begun) {
    console.log(`   it began ${forWhich(begun)} and did not finish: running it again`);
  } else if (was && was.library === null) {
    console.log("   its marker holds a date and does not say which library: running it again");
  } else if (was) {
    console.log(`   it was done ${forWhich(was)}: running it again for this one`);
  }
  if (!dryRun) mark(begunAt(step));
  inStep = step;
  run(command, args);
  inStep = null;
  if (!dryRun) {
    mark(doneAt(step));
    rmSync(begunAt(step), { force: true });
  }
}

async function main() {
  console.log(`Building a shelf in ${corpus}`);
  if (dryRun) console.log("(--dry-run: printing the plan, running nothing)");

  if (toolsDir) {
    // Before the first step and not at the fourth: a run that finds a binary
    // missing an hour in has left a shelf between two libraries for no reason.
    const fetched = built(join(corpus, "sefaria", "schemas"));
    const missing = Object.keys(CRATE_OF)
      .filter((name) => !(name === "girsa-fetch" && fetched))
      .filter((name) => !(name === "girsa-index" && has("--skip-search")))
      .map(fileOf)
      .filter((file) => !existsSync(join(toolsDir, file)));
    if (missing.length > 0) {
      console.error(`${toolsDir} does not hold ${missing.join(", ")}. Nothing was started.`);
      process.exit(2);
    }
  }

  // 1 · Sefaria.
  say("Sefaria — 3.4 GB, resumable");
  if (built(join(corpus, "sefaria", "schemas"))) {
    console.log("   already fetched, skipping");
  } else {
    run(tool("girsa-fetch"), [join(corpus, "sefaria")]);
  }

  // 2 · A `.txt` library.
  say("a .txt library");
  const libraries = [];
  // Which library each one is, as far as anything recorded says.
  const origins = [];
  let otzaria = value("--otzaria");
  if (otzaria) {
    otzaria = resolve(otzaria);
    if (!built(join(otzaria, SEFORIM))) {
      console.error(`   ${otzaria} has no ${SEFORIM}/ in it — is that an Otzaria library?`);
      process.exit(1);
    }
    console.log(`   using ${otzaria}`);
    // A tree this tool unpacked has a record beside it of the archive it came
    // from. Any other tree is a library by its path and nothing else.
    const came = recorded(`${otzaria}.done`);
    origins.push(came.sha256 ? `sha256 ${came.sha256}` : UNRECORDED);
  } else if (has("--download-otzaria")) {
    const tree = join(librariesDir, "otzaria_latest");
    const zip = join(librariesDir, "otzaria_latest.zip");
    // An archive is used only with the record of its hash beside it, and
    // fetched only when neither is there. Either one without the other is
    // refused by `held`, which is also why the download arrives under
    // another name: a zip under its own name with no record is then never
    // this tool's interrupted download, which it would be right to delete,
    // but something somebody put there, which it is not.
    const settled = `${zip}.done`;
    mkdirSync(librariesDir, { recursive: true });
    // What stands here: a library, and the record of the archive it came from.
    // A tree with no library in it is not one, whatever else it holds.
    const standing = libraryIn(tree) ? recorded(`${tree}.done`) : null;
    const archive = recorded(settled);
    let from = null;
    if (standing?.sha256 && standing.sha256 === archive.sha256) {
      // The two records agree, so there is nothing to unpack and the archive
      // is not measured: it may have been deleted since, to have the room back.
      console.log(
        `   ${tree} is already unpacked, from the archive that was verified\n` +
          `   (sha256 ${standing.sha256}), skipping`,
      );
      from = standing.sha256;
    } else if (standing?.sha256 && archive.absent && !existsSync(zip)) {
      console.log(
        `   ${tree} is already unpacked (from sha256 ${standing.sha256}),\n` +
          `   and there is no archive here to hold it to, skipping`,
      );
      from = standing.sha256;
    } else {
      if (!existsSync(zip) && !existsSync(settled)) {
        if (standing) {
          // A tree from before a tree had a record, or one somebody unpacked by
          // hand. Fetching 1.28 GB to replace it was not asked for, and taking
          // it as it stands is what a third of a library was taken as.
          throw new Error(
            `${tree} has no record of the archive it was unpacked from\n` +
              `(${standing.lacks}), and there is no archive here to unpack again, so nothing says\n` +
              `it is a whole library. Pass --otzaria ${tree} to use it as it stands, or delete\n` +
              `it to fetch the library afresh.`,
          );
        }
        const arriving = `${zip}.part`;
        const otzariaZip = await libraryZip();
        archiveSource = otzariaZip;
        const arrived = await download(otzariaZip.url, arriving, otzariaZip.expected);
        // Written only after `download` verified what it got; and never
        // during --dry-run, where there is no archive to measure. The record
        // first, then the name -- the order in which a run stopped between the
        // two leaves a record with no archive, and never the reverse.
        if (!dryRun) {
          const record = {
            ...arrived,
            from: otzariaZip.url,
            ...(otzariaZip.tag ? { release: otzariaZip.tag } : {}),
            at: new Date().toISOString(),
          };
          writeFileSync(settled, `${JSON.stringify(record)}\n`);
          renameSync(arriving, zip);
          from = arrived.sha256;
        }
      } else {
        // Even under --dry-run: it reads and writes nothing, and a plan that
        // promises to unpack what a run would refuse is not a plan.
        from = await held(zip, settled);
        try {
          const record = JSON.parse(readFileSync(settled, "utf8"));
          if (typeof record.from === "string") {
            archiveSource = {
              url: record.from,
              repo: /github\.com\/([^/]+\/[^/]+)/.exec(record.from)?.[1] ?? null,
              tag: record.release ?? null,
            };
          }
        } catch {
          // No record: the tree gets an edition and no invented provenance.
        }
      }
      if (standing?.sha256) {
        console.log(
          `   the library in ${tree} was unpacked from another archive\n` +
            `   (sha256 ${standing.sha256}); this one takes its place`,
        );
      } else if (standing) {
        console.log(
          `   nothing says ${tree} is a whole library or which archive it is from\n` +
            `   (${standing.lacks}), so it is unpacked again`,
        );
      }
      await unpackBeside(zip, tree, from, archiveSource);
    }
    otzaria = libraryIn(tree) ?? tree;
    if (from) origins.push(`sha256 ${from}`);
    else origins.push(UNRECORDED);
  } else {
    console.error(
      "   no library. Pass --otzaria <path> if you have one, or --download-otzaria\n" +
        "   to fetch it. docs/the-libraries.md says where every part of a shelf\n" +
        "   comes from and what its terms are.",
    );
    process.exit(2);
  }
  libraries.push(otzaria);

  // 2b · OtzarLib, opt-in.
  if (has("--otzarlib")) {
    say("OtzarLib — opt-in");
    console.log(OTZARLIB_TERMS);
    const clone = join(librariesDir, "otzarlib");
    const shelf = join(librariesDir, "otzarlib-shelf");
    if (!dryRun) mkdirSync(librariesDir, { recursive: true });
    if (!built(clone)) run("git", ["clone", "--depth", "1", OTZARLIB_GIT, clone]);
    else console.log(`   ${clone} is already cloned, skipping`);
    // That repository keeps its books in **Git LFS**, and a plain clone gets a
    // pointer for each one: 133 bytes, `version https://git-lfs.github.com/…`,
    // where a 10 MB archive should be. Nothing used to look, so `--otzarlib`
    // reported success having laid out 131 `.txt` of a 3.8 GB repository and
    // dropped 42 PDFs and 7 RAR5 archives without a word (#91).
    if (!dryRun) settleLfs(clone);
    if (!dryRun) rmSync(shelf, { recursive: true, force: true });
    run(process.execPath, [join(root, "tools", "lay-out-otzarlib.mjs"), clone, shelf]);
    libraries.push(shelf);
    origins.push(UNRECORDED);
  }

  // Two libraries are one library, once each.
  //
  // This is not tidying. `girsa-import` merges with Sefaria **by title**, and
  // the two libraries title the same sefer differently — one file per volume
  // under a Sefaria-shaped name in the mirror, one merged file under Otzaria's
  // own name in the 2026 release — so imported side by side they merge at 17
  // works instead of 5,639 and every sefer arrives twice (#92).
  // `normalize-library.mjs` collapses what is provably the same sefer (the same
  // title, or nine tenths of the same text), writes the questions it will not
  // decide, and hands the importer one tree.
  if (has("--union") && libraries.length > 1) {
    say("one library out of them");
    const union = join(librariesDir, "union-shelf");
    run(process.execPath, [
      join(root, "tools", "normalize-library.mjs"),
      union,
      ...libraries,
      ...(dryRun ? ["--dry-run"] : []),
    ]);
    if (!dryRun) {
      libraries.length = 0;
      libraries.push(union);
    }
  }

  library = origins.join(" + ");
  sayWhereItStands();

  // Onto permanent ids.
  say("the shelf — permanent segment ids");
  runStep("import", tool("girsa-import"), [corpus, ...libraries]);

  // The links.
  say("the links between them");
  runStep("links", tool("girsa-link-import"), [corpus, ...libraries]);

  // The caches. Skipping this is why a daf has no mefarshim.
  say("the caches that read the links backwards");
  runStep("types", tool("girsa-link-types"), [corpus, personal]);

  // Which seforim are worth opening beside which.
  //
  // **This was not in the six steps, and leaving it out is invisible.** The
  // shelf still opens, every daf still has its links, and the מפרשים list
  // simply offers the *declared* commentaries only — which for a `.txt`
  // library is none of them, because nothing in a `.txt` declares a base text.
  // The Encyclopedia Talmudit's own footnote volume, 5,657 edges of it per
  // letter, would not be offered beside the entry it annotates.
  //
  // `docs/tools.md` calls this one "worth running, and nothing refuses without
  // it", which is exactly the shape of a step that stops being run.
  say("which seforim are worth opening beside which");
  runStep("companions", tool("girsa-companions"), [corpus]);

  // Search.
  if (has("--skip-search")) {
    say("search — skipped");
    console.log("   --skip-search: nothing is searchable until girsa-index runs");
  } else {
    say("search — about 4 GB, the long one");
    runStep("index", tool("girsa-index"), ["build", index, corpus, personal]);
  }

  console.log(`
Done. Point Girsa at it:

    GIRSA_CORPUS=${corpus}

Girsa looks there first, then beside the executable, then two levels up.`);
}

export { settleLfs, unzip, verifyZip };

if (isMain) {
  main().catch((error) => {
    console.error(`\n${error.message}`);
    process.exit(1);
  });
}
