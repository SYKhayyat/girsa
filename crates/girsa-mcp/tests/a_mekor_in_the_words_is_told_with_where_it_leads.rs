//! A program asking what links to a line is told which mekoros the line names
//! in its own words, and where each leads today (#45).
//!
//! `girsa_app::quoted` decides what is held; its own test file breaks every
//! rule of it. What is held here is the tool: that the answer reaches a
//! program at all, that its offsets count into the string `read` hands out,
//! and that the three states a caller must not confuse arrive as three
//! different answers.
//!
//! | the corpus | the row under the mekor |
//! |---|---|
//! | as it was when the link was written | the quoted place, at the address the words spell |
//! | a se'if was put above the quoted one | the quoted place at its new address, `moved` |
//! | the quoted se'if was deleted | `gone`, no address |
//!
//! And a corpus with no lexicon says it could not read the words, which is not
//! the same answer as a line that names no mekor.
//!
//! The shelf is built here and not taken from the fixture: no line of the
//! fixture names a mekor in its words, and the three rows above need a sefer
//! that is imported over itself.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use girsa_corpus::import::{ImportedWork, Previous, RawSegment, SegmentKind};
use girsa_corpus::segment::SegmentId;
use girsa_corpus::work::{Source, Work};
use girsa_link::{Anchor, Edge, EdgeType, Method};
use girsa_mcp::Server;
use serde_json::{json, Value};

const SEFER: &str = "shulchan-arukh/orach-chayim";
const MEFARESH: &str = "mishnah-berurah";

const LINE: &str = "<b>and so</b> it is ruled (Orach Chayim 1:3) for every man";
const MEKOR: &str = "Orach Chayim 1:3";

const FIRST: &str = "one should rise in the morning with the strength of a lion";
const SECOND: &str = "whoever fears heaven grieves over the destruction of the house";
const THIRD: &str = "it is better to say a few supplications with intention than many without";
const FOURTH: &str = "the place of prayer should be fixed and the hour of it as well";

/// Three roots for one test: the corpus, the reader's layer and the index.
struct Built {
    base: PathBuf,
}

impl Built {
    fn new(name: &str) -> Self {
        let base = std::env::temp_dir().join(format!("girsa-mcp-quoted-{name}"));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("personal")).expect("a personal layer");
        // An index with nothing in it. `Server::open` wants one to open, and
        // nothing asked here is a search.
        girsa_search::index::SearchIndex::rebuild(&base.join("index")).expect("an index");
        Self { base }
    }

    fn root(&self) -> PathBuf {
        self.base.join("corpus")
    }

    fn server(&self) -> Server {
        let mut server = Server::open(
            &self.root(),
            &self.base.join("personal"),
            &self.base.join("index"),
        )
        .unwrap_or_else(|e| panic!("the server will not open: {e}"));
        let hello = ask(
            &mut server,
            1,
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}}),
        );
        assert_eq!(hello["result"]["protocolVersion"], json!("2025-06-18"));
        server
    }
}

impl Drop for Built {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

fn a_work(slug: &str) -> Work {
    Work {
        slug: slug.to_string(),
        he_title: slug.to_string(),
        en_title: slug.to_string(),
        categories: vec!["Halakhah".into()],
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::new(),
        schema: None,
        author: None,
        era: None,
        comp_date: None,
        version: None,
        he_sections: Vec::new(),
        commentary_on: Vec::new(),
    }
}

fn seif(n: usize, text: &str) -> RawSegment {
    RawSegment {
        path: vec!["1".into(), n.to_string()],
        kind: SegmentKind::Text,
        text: text.to_string(),
    }
}

fn import(root: &Path, seifim: Vec<RawSegment>) -> ImportedWork {
    let previous = Previous::on_the_shelf(root, SEFER);
    let imported = ImportedWork::assemble_after(a_work(SEFER), seifim, &previous);
    girsa_corpus::import::write(root, &imported).expect("the sefer writes");
    imported
}

fn id_saying(imported: &ImportedWork, text: &str) -> SegmentId {
    imported
        .segments
        .iter()
        .find(|s| s.text == text)
        .map(|s| s.id.clone())
        .unwrap_or_else(|| panic!("no segment says {text}"))
}

/// A shelf of two seforim: a siman of four se'ifim, and a mefaresh whose one
/// paragraph names the third of them in its words and is linked to it.
///
/// `with_lexicon` is whether the corpus has the file running text is read
/// with.
fn a_shelf(built: &Built, with_lexicon: bool) -> (SegmentId, SegmentId) {
    let root = built.root();
    std::fs::create_dir_all(root.join("works")).expect("a works dir");
    let catalogue: String = [SEFER, MEFARESH]
        .iter()
        .map(|slug| {
            let line = serde_json::to_string(&a_work(slug)).expect("serializes");
            format!("{line}\n")
        })
        .collect();
    std::fs::write(root.join("works/index.jsonl"), catalogue).expect("a catalogue");
    if with_lexicon {
        std::fs::write(
            root.join("lexicon.tsv"),
            format!("Orach Chayim\t{SEFER}\tOrach Chayim\tOrach Chayim\n"),
        )
        .expect("a lexicon");
    }

    let siman = import(
        &root,
        vec![
            seif(1, FIRST),
            seif(2, SECOND),
            seif(3, THIRD),
            seif(4, FOURTH),
        ],
    );
    let third = id_saying(&siman, THIRD);

    let paragraph = vec![RawSegment {
        path: vec!["1".into(), "1".into()],
        kind: SegmentKind::Text,
        text: LINE.to_string(),
    }];
    let mefaresh = ImportedWork::assemble_after(a_work(MEFARESH), paragraph, &Previous::none());
    girsa_corpus::import::write(&root, &mefaresh).expect("the mefaresh writes");
    let quoting = mefaresh.segments[0].id.clone();

    let mut shard = girsa_link::store::Writer::default();
    shard.push(&Edge {
        from: Anchor::point(quoting.clone()),
        to: Anchor::point(third.clone()),
        edge_type: EdgeType::Quotes,
        method: Method::SefariaSeed,
        direction: girsa_link::Direction::NotRecorded,
        source_label: "quotation".into(),
    });
    shard.flush(&root).expect("the shard writes");
    (quoting, third)
}

fn ask(server: &mut Server, id: u32, method: &str, params: Value) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
    let answer = server
        .serve(&line.to_string())
        .expect("a call with an id is answered");
    serde_json::from_str(&answer).expect("the answer is json")
}

fn tool(server: &mut Server, name: &str, arguments: Value) -> Value {
    let answered = ask(
        server,
        9,
        "tools/call",
        json!({"name": name, "arguments": arguments}),
    );
    assert!(answered.get("error").is_none(), "{answered}");
    assert_ne!(
        answered["result"]["isError"],
        json!(true),
        "the tool refused: {answered}"
    );
    answered["result"]["structuredContent"].clone()
}

/// The one mekor of the line and the one place under it, off a `links` answer.
fn the_one(answer: &Value) -> (Value, Value) {
    let quoted = answer["quoted"].as_array().expect("a list of mekoros");
    assert_eq!(
        quoted.len(),
        1,
        "one mekor is written in the line: {answer}"
    );
    let places = quoted[0]["places"].as_array().expect("its places");
    assert_eq!(places.len(), 1, "and one place is held for it: {answer}");
    (quoted[0].clone(), places[0].clone())
}

#[test]
fn the_mekor_is_told_on_the_words_read_hands_out() {
    let built = Built::new("held");
    let (quoting, third) = a_shelf(&built, true);
    let mut server = built.server();

    let answer = tool(&mut server, "links", json!({"id": quoting.to_string()}));
    assert_eq!(answer["quoted_read"], json!(true));
    let (cited, place) = the_one(&answer);
    assert_eq!(cited["words"], json!(MEKOR));
    assert_eq!(cited["says"], json!(format!("girsa:{SEFER}/1:3")));

    // The offsets count into `counting`, the line with its markup out, and
    // not into `text`, which still has the bold in it.
    let read = tool(&mut server, "read", json!({"id": quoting.to_string()}));
    let counting = read["segments"][0]["counting"]
        .as_str()
        .expect("the line as it is counted into");
    assert_ne!(read["segments"][0]["text"], json!(counting));
    let (from, to) = (
        cited["from"].as_u64().expect("from") as usize,
        cited["to"].as_u64().expect("to") as usize,
    );
    let on: String = counting.chars().skip(from).take(to - from).collect();
    assert_eq!(on, MEKOR);

    assert_eq!(place["id"], json!(third.to_string()));
    assert_eq!(place["sefer"], json!(SEFER));
    assert_eq!(place["type"], json!("quotes"));
    assert_eq!(place["gone"], json!(false));
    assert_eq!(place["moved"], json!(false));
    assert_ne!(place["address"], json!(""));
}

#[test]
fn a_quoted_place_that_was_pushed_down_is_told_where_it_is_and_that_it_moved() {
    let built = Built::new("pushed");
    let (quoting, _) = a_shelf(&built, true);
    let before = {
        let mut server = built.server();
        the_one(&tool(
            &mut server,
            "links",
            json!({"id": quoting.to_string()}),
        ))
        .1
    };

    let after = import(
        &built.root(),
        vec![
            seif(1, FIRST),
            seif(2, SECOND),
            seif(
                3,
                "a se'if that upstream found missing and put back in its place",
            ),
            seif(4, THIRD),
            seif(5, FOURTH),
        ],
    );
    let now = id_saying(&after, THIRD);
    assert_eq!(now.path(), ["1", "4"]);

    let mut server = built.server();
    let (cited, place) = the_one(&tool(
        &mut server,
        "links",
        json!({"id": quoting.to_string()}),
    ));
    assert_eq!(cited["words"], json!(MEKOR), "the words say what they said");
    assert_eq!(
        place["id"],
        json!(now.to_string()),
        "the row is where they are"
    );
    assert_eq!(place["moved"], json!(true));
    assert_eq!(place["gone"], json!(false));
    assert_ne!(
        place["address"], before["address"],
        "and prints the address the quoted se'if has today"
    );
}

#[test]
fn a_quoted_place_that_was_deleted_is_told_as_gone_with_no_address() {
    let built = Built::new("gone");
    let (quoting, third) = a_shelf(&built, true);
    import(
        &built.root(),
        vec![seif(1, FIRST), seif(2, SECOND), seif(3, FOURTH)],
    );

    let mut server = built.server();
    let (cited, place) = the_one(&tool(
        &mut server,
        "links",
        json!({"id": quoting.to_string()}),
    ));
    assert_eq!(cited["words"], json!(MEKOR));
    assert_eq!(place["gone"], json!(true));
    assert_eq!(
        place["address"],
        json!(""),
        "the address it had is the next se'if's now"
    );
    assert_eq!(
        place["id"],
        json!(third.to_string()),
        "named by the name it had, which nothing opens"
    );
    assert_eq!(place["moved"], json!(false));
}

#[test]
fn a_corpus_with_no_lexicon_says_the_words_were_not_read() {
    let built = Built::new("unread");
    let (quoting, _) = a_shelf(&built, false);
    let mut server = built.server();

    let answer = tool(&mut server, "links", json!({"id": quoting.to_string()}));
    assert_eq!(answer["total"], json!(1), "the link is listed all the same");
    assert_eq!(answer["quoted"], json!([]));
    assert_eq!(
        answer["quoted_read"],
        json!(false),
        "an empty list here is not a line that names no mekor"
    );
}
