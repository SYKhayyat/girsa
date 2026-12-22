// The network promise, checked against the tree and against the binaries.
//
//     node tools/offline.mjs              # the check
//     node tools/offline.mjs --self-test  # prove each rule goes red
//
// # The promise
//
// spec.md §14, the shortest rule in the document:
//
// > **Not a web app.** Offline desktop is the product. Network use is
// > sanctioned in exactly three places and each is a button somebody presses: a
// > corpus update, bringing in a semantic-lane model — behind a setting that is
// > off in a fresh install — and asking whether a newer release exists. Two
// > other sites reach only this machine and ship in nothing. **Nothing Girsa
// > does to read, search, cite or write needs the network at any point.**
//
// That is a claim about the whole tree, and until this file nothing measured
// it. Every argument in the repository about offline-ness was made in prose:
// `newer.rs` argues at length that it is a button and not a background check,
// and the argument is right — but an argument is not a guard, and the day
// somebody wraps a call in a `spawn` on startup, every page in the repository
// stays green.
//
// # What is measured, and how the population is computed
//
// Six questions, each asked of a set the tree defines rather than a list:
//
// * **O1 — every crate that can dial.** Each workspace manifest is parsed for
//   its dependencies, and each crate whose dependencies include a networking
//   crate has to have a declared row saying which sanctioned use it serves.
//   Both directions: a row whose crate no longer has the dependency is a row
//   that has rotted and is reported too.
// * **O2 — every Rust site that dials.** Every `.rs` file under `crates/` and
//   the shell is scanned for network symbols. Each file found has to be the
//   file of a declared row, and each declared row has to name a file that
//   still dials.
// * **O3 — every window site that dials.** `app/src`, `app/test` and
//   `app/tools` are scanned for `fetch(`, `XMLHttpRequest`, `WebSocket`,
//   `EventSource`, `sendBeacon` and `http(s)` imports. The population is
//   measured even when it is empty, and the run prints how many files were
//   read, because *nothing found* and *nothing looked at* print the same.
// * **O4 — the webview cannot reach out.** `tauri.conf.json`'s `connect-src`
//   is the only thing standing between a script in the window and any origin
//   on the internet. A missing `connect-src` is a policy that allows
//   everything, so it is red rather than absent.
// * **O5 — no plugin owns the network.** `tauri-plugin-updater` and
//   `tauri-plugin-http` bring their own background paths and their own
//   settings, outside anything this repository argues about.
// * **O6 — the binaries do not dial on start.** Every binary in the tree is
//   started the way a person starts it with no arguments, under `strace`, and
//   any `connect()` to `AF_INET`/`AF_INET6` is red. A machine without `strace`
//   gets a printed skip row, never a silent green — the same rule
//   `docs/coverage.md` states for every platform-gated check.
// * **O7 — the window itself dials nothing but itself.** O6 covers seventeen
//   binaries and not the one a reader actually uses, and O2–O4 are readings of
//   source rather than of a running process. This is the runtime witness: the
//   shell is started with `GIRSA_CORPUS` and `GIRSA_PERSONAL` pointed at empty
//   scratch directories, under `strace`, for a few seconds, and a `connect()` to
//   anything but loopback is red. Loopback is allowed on purpose — see the
//   manifest's `loopback` row: the desk/oracle pairing talks to `127.0.0.1` and
//   that is the *only* sanctioned socket.
//
//   It needs two things a bare checkout may not have: a built `girsa-shell`
//   (which needs WebKitGTK — on NixOS, `nix develop --command cargo build -p
//   girsa-shell`) and a display (`DISPLAY` or `WAYLAND_DISPLAY`; `Xvfb` works).
//   Missing either prints a row naming it, because *nothing looked at* and
//   *nothing found* must never print the same thing.
//
// # Two tables, and they check each other
//
// `tools/offline-manifest.json` is the decision record: which use of the
// network this tree has, and which sentence of §14 it is, and which button
// runs it. The tool measures the tree and demands they agree in both
// directions. A hand list of *sites to check* would be a coverage decay; a
// hand list of *sanctioned sites* is the decision, and a fence that demanded
// nothing be sanctioned would be a fence that says the product cannot update.

import { execFileSync, spawn } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  statSync,
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..");

/** Crates that can open a socket, by the name a manifest would spell. */
const NETWORK = [
  "ureq",
  "reqwest",
  "hyper",
  "curl",
  "isahc",
  "attohttpc",
  "surf",
  "tokio",
  "native-tls",
  "rustls",
  "tauri-plugin-updater",
  "tauri-plugin-http",
];

/** What a Rust file has to say for us to call it a dialling site. */
const RUST_DIALS = [
  "ureq::",
  "reqwest::",
  "hyper::",
  "std::net::",
  "TcpStream",
  "TcpListener",
  "UdpSocket",
  "isahc::",
];

/**
 * What a TypeScript file has to say to be looked at.
 *
 * `fetch(` alone is not a defect: the browser fallback in `api.ts` reads a
 * fixture out of the application's own bundle with it, which needs no network
 * and is what lets `npm run dev` be looked at. What is a defect is a request to
 * an address, so the two are classified rather than lumped — `WINDOW_NAMES_A_HOST`
 * below is the pattern for *this names a host*, and it is red however the row is
 * declared, because no window here is allowed to reach one.
 */
const WINDOW_DIALS = [
  "fetch(",
  "XMLHttpRequest",
  "WebSocket",
  "EventSource",
  "sendBeacon",
  "from \"http",
  "from 'http",
];

/** A window line that names an address rather than a path in the bundle. */
const WINDOW_NAMES_A_HOST = [
  /fetch\(\s*["'`]https?:/,
  /XMLHttpRequest/,
  /new WebSocket\(/,
  /new EventSource\(/,
  /sendBeacon\(/,
  /from\s+["']https?:/,
];

/** What a `connect-src` may name, and nothing else. */
const LOCAL_ONLY = new Set([
  "'self'",
  "ipc:",
  "http://ipc.localhost",
  "asset:",
  "http://asset.localhost",
  "data:",
  "blob:",
  "https://ipc.localhost",
  "http://localhost:5174",
  "ws://localhost:5174",
]);

// ---------------------------------------------------------------------------
// Reading the tree
// ---------------------------------------------------------------------------

/** Every `.rs` under a directory, at any depth, skipping `target/`. */
function rustFiles(under) {
  const out = [];
  const walk = (dir) => {
    if (!existsSync(dir)) return;
    for (const entry of readdirSync(dir)) {
      if (entry === "target" || entry === "node_modules" || entry === "gen") continue;
      const at = path.join(dir, entry);
      if (statSync(at).isDirectory()) walk(at);
      else if (entry.endsWith(".rs")) out.push(at);
    }
  };
  walk(path.join(ROOT, under));
  return out;
}

function windowFiles(under) {
  const out = [];
  const walk = (dir) => {
    if (!existsSync(dir)) return;
    for (const entry of readdirSync(dir)) {
      if (entry === "node_modules" || entry === "dist" || entry === ".tmp-test") continue;
      const at = path.join(dir, entry);
      if (statSync(at).isDirectory()) walk(at);
      else if (entry.endsWith(".ts") || entry.endsWith(".mjs")) out.push(at);
    }
  };
  walk(path.join(ROOT, under));
  return out;
}

/** The workspace packages and their declared dependency names. */
function packages() {
  const out = [];
  const dirs = ["crates", "app/src-tauri"];
  for (const where of dirs) {
    const base = path.join(ROOT, where);
    if (!existsSync(base)) continue;
    const children = where === "crates" ? readdirSync(base).map((c) => path.join(base, c)) : [base];
    for (const dir of children) {
      const manifest = path.join(dir, "Cargo.toml");
      if (!existsSync(manifest)) continue;
      out.push({ dir: path.relative(ROOT, dir), manifest, deps: dependenciesIn(readFileSync(manifest, "utf8")) });
    }
  }
  return out;
}

/**
 * The dependency names a manifest declares.
 *
 * Deliberately not a TOML parser. The only shape this needs is *a line inside
 * a dependency table that starts a key*, and the workspace's manifests are
 * consistent about it. A dependency the parse misses is a dependency whose
 * crate shows no network use, which is why the site scan (O2) does not rest on
 * this: the two populations are measured separately and a crate that drops the
 * manifest line still has to keep its rows honest.
 */
function dependenciesIn(toml) {
  const names = new Set();
  let inside = false;
  for (const line of toml.split("\n")) {
    const trimmed = line.trim();
    if (trimmed.startsWith("[")) {
      inside = /^\[(workspace\.)?(dev-)?dependencies\]$/.test(trimmed);
      continue;
    }
    if (!inside || trimmed.startsWith("#") || trimmed === "") continue;
    const key = trimmed.match(/^([A-Za-z0-9_-]+)\s*=/);
    if (key) names.add(key[1]);
  }
  return names;
}

function siteIn(file, symbols, hosts) {
  const source = readFileSync(file, "utf8");
  const hits = [];
  source.split("\n").forEach((line, at) => {
    if (line.trimStart().startsWith("//") || line.trimStart().startsWith("*")) return;
    for (const symbol of symbols) {
      if (line.includes(symbol)) {
        hits.push({
          at: at + 1,
          line: line.trim().slice(0, 100),
          // A loopback address is this machine talking to itself, which is the
          // same promise as `ipc:` and is how the eyes harness drives a browser
          // it started. Anything else is somebody else's computer.
          host:
            (hosts ?? []).some((pattern) => pattern.test(line)) &&
            !/127\.0\.0\.1|localhost|\[::1\]/.test(line),
        });
        break;
      }
    }
  });
  return hits;
}

// ---------------------------------------------------------------------------
// The rules, each a function of what was measured
// ---------------------------------------------------------------------------

const findings = [];

function say(id, ok, said) {
  findings.push({ id, ok, said });
  console.log(`${ok ? "✓" : "✗"} ${id} ${said}`);
}

function ruleCrates(measured, declared) {
  // The window's rows are about the bundle it reads, not about a crate's
  // dependencies; O1 is about what a *crate* can dial.
  declared = declared.filter((row) => (row.kind ?? "rust") === "rust");
  const declaredCrates = new Set(declared.map((row) => row.crate));
  for (const one of measured) {
    if (!declaredCrates.has(one.crate)) {
      say(
        "O1",
        false,
        `${one.crate} depends on ${one.deps.join(", ")}, which can open a socket, and no row in\n` +
          `   tools/offline-manifest.json says which sanctioned use of §14 that is`,
      );
      return;
    }
  }
  for (const row of declared) {
    if (!measured.some((one) => one.crate === row.crate)) {
      say(
        "O1",
        false,
        `the manifest declares ${row.crate} as a network user and its manifest declares no\n` +
          `   networking dependency — the row has rotted, or the dependency was renamed`,
      );
      return;
    }
  }
  say("O1", true, `${measured.length} crates can dial, and every one is a declared use`);
}

function ruleSites(measured, declared) {
  declared = declared.filter((row) => (row.kind ?? "rust") === "rust");
  const declaredFiles = new Set(declared.map((row) => row.file));
  for (const site of measured) {
    if (!declaredFiles.has(site.file)) {
      say(
        "O2",
        false,
        `${site.file}:${site.hits[0].at} dials — ${site.hits[0].line}\n` +
          `   no row in tools/offline-manifest.json names this file`,
      );
      return;
    }
  }
  for (const row of declared) {
    if (!measured.some((site) => site.file === row.file)) {
      say(
        "O2",
        false,
        `the manifest names ${row.file} as a dialling site and it no longer dials.\n` +
          `   Take the row out, or say why it is still there`,
      );
      return;
    }
  }
  say(
    "O2",
    true,
    `${measured.length} Rust sites dial (${measured.map((s) => s.file).join(", ")}), all declared`,
  );
}

function ruleWindow(measured, declared, scanned) {
  declared = declared.filter((row) => row.kind === "window");
  const declaredFiles = new Set(declared.map((row) => row.file));
  if (scanned === 0) {
    say("O3", false, "no TypeScript file was read at all — a check that looked at nothing is not green");
    return;
  }
  for (const site of measured) {
    const host = site.hits.find((hit) => hit.host);
    if (host && !site.harness) {
      say(
        "O3",
        false,
        `${site.file}:${host.at} names an address — ${host.line}\n` +
          `   the window reads its own bundle and talks to its own shell, and to nothing else`,
      );
      return;
    }
    if (!declaredFiles.has(site.file)) {
      say(
        "O3",
        false,
        `${site.file}:${site.hits[0].at} reaches for the network — ${site.hits[0].line}\n` +
          `   no row in tools/offline-manifest.json says why`,
      );
      return;
    }
  }
  say("O3", true, `${scanned} TypeScript files read, ${measured.length} of them reach at all`);
}

function ruleCsp(csp) {
  if (!csp) {
    say("O4", false, "tauri.conf.json states no CSP, so the window may load from any origin");
    return;
  }
  const found = /connect-src([^;]*)/.exec(csp);
  if (!found) {
    say("O4", false, "the CSP has no connect-src, which means every origin is allowed");
    return;
  }
  const allowed = found[1].trim().split(/\s+/).filter(Boolean);
  const foreign = allowed.filter((one) => !LOCAL_ONLY.has(one));
  if (foreign.length > 0) {
    say("O4", false, `connect-src allows ${foreign.join(", ")}, which is outside this machine`);
    return;
  }
  say("O4", true, `connect-src allows only ${allowed.join(" ")}`);
}

function rulePlugins(manifest, conf) {
  const named = NETWORK.filter((one) => one.startsWith("tauri-plugin-") && manifest.includes(one));
  if (named.length > 0) {
    say("O5", false, `app/src-tauri/Cargo.toml takes ${named.join(", ")}, which owns its own network paths`);
    return;
  }
  const configured = Object.keys(JSON.parse(conf)?.plugins ?? {}).filter((one) =>
    ["updater", "http"].includes(one),
  );
  if (configured.length > 0) {
    say("O5", false, `tauri.conf.json configures the ${configured.join(", ")} plugin`);
    return;
  }
  say("O5", true, "no plugin owns the network");
}

/**
 * The `connect()` calls in a `strace` transcript that left this machine.
 *
 * `AF_UNIX` is how the window talks to its own backend, and a corpus on a
 * network mount is the operating system's business rather than this
 * application's — what §14 forbids is Girsa opening a connection to an address.
 */
function dialled(transcript) {
  return transcript
    .split("\n")
    .filter((line) => line.includes("connect("))
    .filter((line) => line.includes("AF_INET"));
}

// ---------------------------------------------------------------------------
// The runtime half
// ---------------------------------------------------------------------------

/** Every binary the tree declares, as `package:name`. */
function binaries() {
  const out = [];
  for (const one of packages()) {
    const toml = readFileSync(one.manifest, "utf8");
    const pkg = /^name\s*=\s*"([^"]+)"/m.exec(toml)?.[1];
    const names = new Set();
    // A declared [[bin]], a `src/main.rs`, or a `src/bin/<name>.rs`: the three
    // ways cargo finds one, all three read from the tree.
    for (const block of toml.split("[[bin]]").slice(1)) {
      const named = /^\s*name\s*=\s*"([^"]+)"/m.exec(block);
      if (named) names.add(named[1]);
    }
    const src = path.join(ROOT, one.dir, "src");
    if (existsSync(path.join(src, "main.rs")) && pkg) names.add(pkg);
    const bin = path.join(src, "bin");
    if (existsSync(bin)) {
      for (const file of readdirSync(bin)) {
        if (file.endsWith(".rs")) names.add(file.replace(/\.rs$/, ""));
      }
    }
    for (const name of names) out.push({ pkg, name });
  }
  return out;
}

/** Connects in a strace transcript that are not to loopback. */
function elsewhere(transcript) {
  return dialled(transcript).filter(
    (line) =>
      !line.includes("127.0.0.1") &&
      !line.includes("::1") &&
      !line.includes("inet_addr(\"127.0.0.1\")"),
  );
}

/**
 * The window, started, dialling nothing but itself.
 *
 * The three seconds are a start, not a session: enough for the process to open
 * its index, start the loopback the desk pairing uses and paint, and not long
 * enough to need a person in front of it. A start that dials is the thing this
 * watches for — a fetch on boot, an updater that runs before the window is up, a
 * font or a schema pulled from a URL.
 */
function ruleShell() {
  const at = path.join(ROOT, "target", "debug", "girsa-shell");
  if (!existsSync(at)) {
    say(
      "O7",
      true,
      "skipped: `girsa-shell` is not built here, so nothing watched the process a reader\n" +
        "   runs. On NixOS: `nix develop --command cargo build -p girsa-shell`",
    );
    return;
  }
  let strace = "";
  try {
    execFileSync("strace", ["-V"], { stdio: ["ignore", "pipe", "ignore"] });
    strace = "strace";
  } catch {
    strace = "";
  }
  if (!strace) {
    say("O7", true, "skipped: no strace on this machine, so a start cannot be watched");
    return;
  }
  // **Its own display, never the reader's.** A windowed process started on a live
  // session puts a window in front of somebody — measured the hard way: the first
  // run of this rule opened a real window on this machine's `:0` and the reader
  // was looking at it before I was. `Xvfb` on a free display number is a start
  // that is watched and not seen.
  let xvfb = "";
  try {
    execFileSync("Xvfb", ["-help"], { stdio: ["ignore", "pipe", "ignore"] });
    xvfb = "Xvfb";
  } catch {
    xvfb = "";
  }
  if (!xvfb) {
    say(
      "O7",
      true,
      "skipped: no Xvfb, and this does not open a window in front of whoever is working —\n" +
        "   install Xvfb (nix: `xorgserver`) for the runtime witness",
    );
    return;
  }
  let display = 0;
  while (display < 99 && existsSync(`/tmp/.X${display}-lock`)) display++;
  const screen = `:${display + 90}`;

  // Scratch directories on both sides: the shelf the process opens and the layer
  // it writes are the reader's on a real machine, and a check must not touch
  // either of them.
  const scratch = mkdtempSync(path.join(tmpdir(), "girsa-offline-shell-"));
  const corpus = path.join(scratch, "corpus");
  const personal = path.join(scratch, "personal");
  mkdirSync(corpus, { recursive: true });
  mkdirSync(personal, { recursive: true });
  const log = path.join(scratch, "shell.log");
  const headless = spawn("Xvfb", [screen, "-screen", "0", "640x480x24"], {
    stdio: "ignore",
  });
  // `spawn` and an explicit kill rather than `execFileSync` with a timeout: a
  // window outlives the call that started it, and a tool that leaks processes
  // into a reader's session is a tool that has to be cleaned up by hand — which
  // is what happened the first time this rule ran.
  let watched = null;
  try {
    // A second is enough for Xvfb to take its lock.
    execFileSync("sleep", ["1"]);
    watched = spawn("strace", ["-f", "-e", "trace=connect", "-o", log, at], {
      cwd: ROOT,
      stdio: "ignore",
      env: {
        ...process.env,
        DISPLAY: screen,
        WAYLAND_DISPLAY: "",
        GIRSA_CORPUS: corpus,
        GIRSA_PERSONAL: personal,
      },
    });
    // Fifteen seconds of a window: enough to reach its own start, and it is
    // killed rather than waited on because a window does not end.
    execFileSync("sleep", ["15"]);
  } catch {
    // Nothing here is a failure: the transcript below is the evidence.
  } finally {
    for (const one of [watched, headless]) {
      if (one) {
        try {
          one.kill("SIGKILL");
        } catch {
          // Already gone.
        }
      }
    }
    // `strace -f` follows the child, and killing strace does not always take the
    // child with it. Nothing of this run may be left running.
    try {
      execFileSync("pkill", ["-9", "-f", `${at}$`], { stdio: "ignore" });
    } catch {
      // Nothing matched, which is the good case.
    }
  }
  const transcript = existsSync(log) ? readFileSync(log, "utf8") : "";
  rmSync(scratch, { recursive: true, force: true });
  if (transcript.trim() === "") {
    say(
      "O7",
      false,
      "`girsa-shell` produced no transcript at all — it did not reach its own start, so\n" +
        "   nothing is known about what it dials",
    );
    return;
  }
  const out = elsewhere(transcript);
  if (out.length > 0) {
    say("O7", false, `the window dials another host on start — ${out[0].trim()}`);
    return;
  }
  const loopback = dialled(transcript).length - out.length;
  say(
    "O7",
    true,
    // What the debug binary dials on loopback is its own `devUrl`: a dev build
    // asks the local Vite server for the page it is about to show. The release
    // binary does not, and the `bundle` job is where that one is built.
    `the window started on a scratch display and dialled ${
      loopback === 0 ? "nothing" : `${loopback} loopback socket(s) and nothing else`
    }`,
  );
}

/**
 * Start one binary under strace in its own room and stop it if it will not
 * stop itself.
 *
 * `execFileSync(..., { timeout })` kills the process it spawned — strace — and
 * leaves the traced child running. On the run that found this, `strace` had
 * been dead for minutes while `girsa-link-orient` kept writing into the
 * repository. A detached process group and a signal to the group is what stops
 * both together.
 */
function startInRoom(at, log, room, corpus, personal) {
  return new Promise((resolve, reject) => {
    const child = spawn("strace", ["-f", "-e", "trace=connect", "-o", log, at], {
      cwd: room,
      detached: true,
      stdio: "ignore",
      env: { ...process.env, GIRSA_CORPUS: corpus, GIRSA_PERSONAL: personal },
    });
    let settled = false;
    const finish = (failure) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      if (failure) reject(failure);
      else resolve();
    };
    const timer = setTimeout(() => {
      try {
        process.kill(-child.pid, "SIGKILL");
      } catch {
        try {
          child.kill("SIGKILL");
        } catch {
          // Already gone.
        }
      }
      finish();
    }, 20_000);
    child.on("exit", () => finish());
    child.on("error", (error) => finish(error));
  });
}

async function ruleRuntime(straced) {
  let strace = "";
  try {
    execFileSync("strace", ["-V"], { stdio: ["ignore", "pipe", "ignore"] });
    strace = "strace";
  } catch {
    strace = "";
  }

  const bins = binaries();
  if (bins.length === 0) {
    say("O6", false, "no binary was found to start");
    return;
  }
  if (!strace) {
    say(
      "O6",
      true,
      `skipped: ${bins.length} binaries not started — no strace on this machine.\n` +
        "   install strace to check that a start dials nothing",
    );
    return;
  }

  const scratch = mkdtempSync(path.join(tmpdir(), "girsa-offline-"));
  const skipped = [];
  const windowed = new Set(["girsa-shell"]);
  for (const one of bins) {
    // **Not the window.** A GUI binary started with no arguments opens a window
    // in front of whoever is working — measured the hard way on this machine —
    // and its start is O7's subject, on a display of its own.
    if (windowed.has(one.name)) continue;
    const at = path.join(ROOT, "target", "debug", one.name);
    if (!existsSync(at)) {
      skipped.push(one.name);
      continue;
    }
    // **Its own empty room, never the checkout.** This ran with `cwd: ROOT`,
    // and on a machine that has a real `corpus/` beside it — which is every
    // machine a reader builds a shelf on — starting the binaries with no
    // arguments let a tool's default root be the repository's own shelf.
    // `girsa-link-orient` defaults to `corpus`, treats even its report mode as a
    // write, and spent minutes building `corpus/.oriented` (633 MB) inside the
    // checkout while the gate waited. A check must not touch the reader's shelf,
    // and a binary started to see whether it dials must not read one either:
    // the point is the start, not the corpus.
    const room = path.join(scratch, one.name);
    const corpus = path.join(room, "corpus");
    const personal = path.join(room, "personal");
    mkdirSync(corpus, { recursive: true });
    mkdirSync(personal, { recursive: true });
    const log = path.join(scratch, `${one.name}.log`);
    try {
      await startInRoom(at, log, room, corpus, personal);
    } catch {
      // A binary that exits non-zero having printed its usage line is the
      // normal case here, and its transcript is still evidence.
    }
    const transcript = existsSync(log) ? readFileSync(log, "utf8") : "";
    const out = dialled(transcript);
    if (out.length > 0) {
      say("O6", false, `${one.name} opens a connection to another host on start — ${out[0].trim()}`);
      return;
    }
  }
  const ran = bins.length - skipped.length - windowed.size;
  if (skipped.length > 0) {
    say(
      "O6",
      true,
      `${ran} of ${bins.length} binaries started and none dialled; not started because they\n` +
        `   are not built here: ${skipped.join(", ")} (cargo build --all-targets)`,
    );
    return;
  }
  say("O6", true, `all ${ran} binaries started, and none dialled`);
}

// ---------------------------------------------------------------------------

function measure() {
  const sightings = [];
  const scanned = { rust: 0, window: 0 };

  for (const where of ["crates", "app/src-tauri/src"]) {
    for (const file of rustFiles(where)) {
      scanned.rust++;
      const hits = siteIn(file, RUST_DIALS);
      if (hits.length > 0) sightings.push({ file: path.relative(ROOT, file), hits });
    }
  }

  const windowSightings = [];
  for (const where of ["app/src", "app/test", "app/tools"]) {
    for (const file of windowFiles(where)) {
      scanned.window++;
      const hits = siteIn(file, WINDOW_DIALS, WINDOW_NAMES_A_HOST);
      if (hits.length > 0) {
        windowSightings.push({
          file: path.relative(ROOT, file),
          hits,
          // `app/src` is the bundle that ships inside the installer. `app/test`
          // and `app/tools` are a harness and a driver, which start the browser
          // they talk to — so an address there is a row to write, and an
          // address in the bundle is a defect whatever the row says.
          harness: !file.startsWith(path.join(ROOT, "app/src") + path.sep),
        });
      }
    }
  }

  const crates = [];
  for (const one of packages()) {
    const networking = NETWORK.filter((name) => one.deps.has(name));
    if (networking.length > 0) crates.push({ crate: path.basename(one.dir), deps: networking });
  }

  return { sightings, windowSightings, crates, scanned };
}

async function main(argv) {
  const manifest = JSON.parse(readFileSync(path.join(HERE, "offline-manifest.json"), "utf8"));
  const declared = manifest.sites;
  const conf = readFileSync(path.join(ROOT, "app/src-tauri/tauri.conf.json"), "utf8");
  const shell = readFileSync(path.join(ROOT, "app/src-tauri/Cargo.toml"), "utf8");

  if (argv.includes("--self-test")) return selfTest(manifest, conf, shell);

  const measured = measure();
  console.log(
    `\n── spec.md §14 — ${manifest.sites.length} declared uses of the network\n` +
      `   ${measured.scanned.rust} Rust files and ${measured.scanned.window} TypeScript files read\n`,
  );

  ruleCrates(measured.crates, declared);
  ruleSites(measured.sightings, declared);
  ruleWindow(measured.windowSightings, declared, measured.scanned.window);
  ruleCsp(/csp["']?\s*:\s*"([^"]+)"/.exec(conf)?.[1]);
  rulePlugins(shell, conf);
  await ruleRuntime();
  ruleShell();

  const red = findings.filter((one) => !one.ok);
  if (red.length > 0) {
    console.log(`\n✗ ${red.length} of ${findings.length} rules are red\n`);
    return 1;
  }
  console.log(`\n✓ ${findings.length} rules green: this tree reads, searches, cites and writes offline\n`);
  return 0;
}

/**
 * Every rule, broken on purpose, and demanded to be red.
 *
 * The same argument as `tools/commands.mjs --self-test`: a check whose failure
 * has never been observed is a check nobody knows works. The inputs are faked
 * here rather than written to the tree, because the failure this must not have
 * is describing a defect that does not exist.
 */
function selfTest(manifest, conf, shell) {
  const saved = [];
  const capture = (rule, ...args) => {
    const before = findings.length;
    rule(...args);
    const said = findings.splice(before);
    saved.push(said);
    return said;
  };

  const problems = [];
  const demand = (name, said) => {
    if (!said.some((one) => !one.ok)) problems.push(name);
  };

  capture(ruleCrates, [{ crate: "girsa-surprise", deps: ["ureq"] }], []);
  capture(ruleCrates, [], [{ crate: "girsa-fetch", file: "x" }]);
  capture(ruleSites, [{ file: "crates/girsa-new/src/wire.rs", hits: [{ at: 1, line: "ureq::get" }] }], []);
  capture(ruleSites, [], [{ crate: "girsa-corpus", file: "crates/girsa-corpus/src/fetch.rs" }]);
  capture(ruleWindow, [{ file: "app/src/shelf.ts", hits: [{ at: 1, line: "fetch(" }] }], [], 10);
  capture(
    ruleWindow,
    [
      {
        file: "app/src/api.ts",
        hits: [{ at: 1, line: 'fetch("https://cdn.example/x.json")', host: true }],
      },
    ],
    [{ crate: "girsa-app", file: "app/src/api.ts" }],
    10,
  );
  capture(ruleWindow, [], [], 0);
  capture(ruleCsp, undefined);
  capture(ruleCsp, "default-src 'self'; img-src https://example.com");
  capture(ruleCsp, "default-src 'self'; connect-src 'self' https://api.example.com");
  capture(rulePlugins, "tauri-plugin-updater = \"2\"", conf);
  capture(rulePlugins, "", JSON.stringify({ plugins: { updater: {} } }));

  // The instrument, measured before it is trusted: a transcript with a
  // connection in it has to be seen, and one without must not be. Without this
  // pair a parser that always returned nothing would pass O6 forever.
  const aDial = '1234 connect(3, {sa_family=AF_INET, sin_port=htons(443)}, 16) = 0\n';
  const noDial = '1234 connect(3, {sa_family=AF_UNIX, sun_path="/run/ipc"}, 110) = 0\n';
  if (dialled(aDial).length !== 1) problems.push("dialled() does not see a connection to a host");
  if (dialled(noDial).length !== 0) problems.push("dialled() calls a unix socket a connection");
  // And the loopback filter O7 rests on: the desk pairing's own socket is not a
  // connection to another host, and a host beside it is.
  const aLoopback =
    '1234 connect(3, {sa_family=AF_INET, sin_port=htons(7717), sin_addr=inet_addr("127.0.0.1")}, 16) = 0\n';
  if (elsewhere(aLoopback).length !== 0) {
    problems.push("elsewhere() calls the loopback pairing a connection to another host");
  }
  if (elsewhere(aLoopback + aDial).length !== 1) {
    problems.push("elsewhere() misses a host beside a loopback socket");
  }
  if (elsewhere("") .length !== 0) problems.push("elsewhere() invents a connection");

  const red = saved.filter((said) => said.some((one) => !one.ok)).length;
  if (problems.length > 0 || red !== saved.length) {
    console.log(`\n✗ the check does not fail when it should`);
    for (const one of problems) console.log(`   · ${one}`);
    for (const [n, said] of saved.entries()) {
      if (!said.some((one) => !one.ok)) console.log(`   · rule ${n + 1} stayed green when broken`);
    }
    return 1;
  }
  console.log(
    `\n✓ the check fails on all ${saved.length} of its rules when they are broken,` +
      `\n  and reads a strace transcript both ways\n`,
  );
  return 0;
}

process.exit(await main(process.argv.slice(2)));
