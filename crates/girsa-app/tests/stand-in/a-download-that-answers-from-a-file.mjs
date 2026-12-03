// A network that is one answer in a file.
//
// `tools/build-a-shelf.mjs` brings a library to the disk with one `fetch`, and
// `tests/an_update_that_stopped_says_so_and_the_shelf_still_reads.rs` could say
// nothing about that half of an update: every archive it used was put on the
// disk by the test. The real one is 1.28 GB and on somebody else's server.
//
// So this stands in for the server. A test runs the tool as
//
//     node --import ./crates/girsa-app/tests/stand-in/a-download-that-answers-from-a-file.mjs \
//          tools/build-a-shelf.mjs ...
//
// with `GIRSA_CANNED_RESPONSE` naming a file shaped like
// `otzaria-release.response.json` beside this one, and `fetch` answers the one
// request that file names with the status, the headers and the bytes it holds.
// Any other request fails the way a machine with no network fails it, and
// says which request it was.
//
// What it is not: a server. Nothing here resolves a name, opens a connection,
// speaks TLS or follows a redirect, so none of those is held by a test that
// uses it. What is held is everything the tool does with an answer once it has
// one. The headers are handed over as the file gives them, a `content-length`
// that the body does not reach included: that is what a connection that ended
// early looks like from where the tool stands, and it is the tool's to notice.

import { readFileSync } from "node:fs";

const from = process.env.GIRSA_CANNED_RESPONSE;
if (!from) {
  throw new Error("GIRSA_CANNED_RESPONSE names no file, so there is nothing to answer with.");
}
const { request, response } = JSON.parse(readFileSync(from, "utf8"));
if (response.body.encoding !== "hex") {
  throw new Error(`${from} holds a body in ${response.body.encoding}, and only hex is read here.`);
}
const body = Buffer.from(response.body.lines.join(""), "hex");

globalThis.fetch = async (url, options = {}) => {
  const method = (options.method ?? "GET").toUpperCase();
  if (String(url) !== request.url || method !== request.method) {
    throw new TypeError(
      `fetch failed: ${method} ${url} was asked for, and ${from} holds the answer to ` +
        `${request.method} ${request.url} and to nothing else`,
    );
  }
  return new Response(body, {
    status: response.status,
    statusText: response.statusText,
    headers: response.headers,
  });
};
