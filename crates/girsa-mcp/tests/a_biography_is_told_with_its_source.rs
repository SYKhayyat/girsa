//! #52 - a program asking *who is this mefaresh* is told what is written of
//! him, where that came from, and which edition of the file it was read out of.
//!
//! And when nothing is told, which of three nothings it is: the shelf has no
//! biographies file, the file was refused, or the file is silent about this
//! name. A program cannot ask a follow-up, so an empty text would have to stand
//! for all three.
//!
//! One test and a file of its own, because it writes into the fixture's corpus
//! root: the fixture is built per process, so nothing else sees the file.

// A panic in a test is a failure report.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use serde_json::{json, Value};

use girsa_corpus::biography;
use girsa_mcp::Server;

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
    answered["result"]["structuredContent"].clone()
}

/// The same name with the other of the two marks the register holds to be one:
/// the ASCII quote and the gershayim (U+05F4).
fn spelled_the_other_way(name: &str) -> String {
    if name.contains('"') {
        name.replace('"', "\u{05F4}")
    } else {
        name.replace('\u{05F4}', "\"")
    }
}

#[test]
fn who_is_this_mefaresh_says_what_is_written_of_him_and_who_wrote_it() {
    let shelf = girsa_fixture::indexed();
    let mut server = Server::open(shelf.root(), shelf.personal(), shelf.index())
        .unwrap_or_else(|e| panic!("the fixture server will not open: {e}"));
    let hello = ask(
        &mut server,
        1,
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}}),
    );
    assert_eq!(hello["result"]["protocolVersion"], json!("2025-06-18"));

    // Two people off the fixture's own register: one the file will speak of
    // and one it will not.
    let everybody = tool(&mut server, "commentators", json!({"limit": 50}));
    let names: Vec<String> = everybody["commentators"]
        .as_array()
        .expect("the register")
        .iter()
        .map(|row| row["name"].as_str().expect("a name").to_string())
        .collect();
    assert!(names.len() >= 2, "the fixture names {names:?}");
    let (written_of, passed_over) = (&names[0], &names[1]);
    let file = shelf.root().join(biography::FILE);

    // No file: said, and the rest of the answer is what it was.
    let before = tool(&mut server, "commentator", json!({"name": written_of}));
    assert_eq!(before["biography"], json!({"state": "no_file"}), "{before}");
    assert_eq!(before["name"], json!(written_of));

    // A file, spelling him the other way round from the catalogue.
    let in_the_file = spelled_the_other_way(written_of);
    girsa_fixture::put(
        &file,
        &json!({
            "version": "2026-11-30",
            "source": "the first collection",
            "people": [{"name": in_the_file, "text": "Born in Troyes."}],
        })
        .to_string(),
    );
    let told = tool(&mut server, "commentator", json!({"name": written_of}));
    assert_eq!(
        told["biography"],
        json!({
            "state": "told",
            "name": in_the_file,
            "text": "Born in Troyes.",
            "source": "the first collection",
            "version": "2026-11-30",
        }),
        "{told}"
    );

    // The file is silent about the second man, and says how many it speaks of.
    let silent = tool(&mut server, "commentator", json!({"name": passed_over}));
    assert_eq!(
        silent["biography"],
        json!({"state": "silent", "version": "2026-11-30", "people": 1}),
        "{silent}"
    );

    // The same words with their edition taken off are not answered from.
    girsa_fixture::put(
        &file,
        &json!({
            "source": "the first collection",
            "people": [{"name": in_the_file, "text": "Born in Troyes."}],
        })
        .to_string(),
    );
    let unread = tool(&mut server, "commentator", json!({"name": written_of}));
    assert_eq!(
        unread["biography"]["state"],
        json!("unread"),
        "words with no edition were answered from: {unread}"
    );
    assert!(
        unread["biography"]["why"]
            .as_str()
            .unwrap_or_default()
            .contains("version"),
        "{unread}"
    );
    assert!(unread["biography"].get("text").is_none(), "{unread}");
    // The refused file is put away before the next question: *no file* and
    // *a file that would not be read* are two different answers, and the
    // sentence below is about the first.
    std::fs::remove_file(&file).expect("the refused file this test wrote");

    // The author of a base text is not in the register — nobody lists him as a
    // commentator — and `commentator` refuses his name before reaching this
    // file. The `biography` tool asks the same file by the same normalized
    // name, and says whether the register has a place for him.
    let catalogue = std::fs::read_to_string(shelf.root().join("works/index.jsonl"))
        .expect("the fixture's catalogue");
    let author = catalogue
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|work| work["slug"] == json!("shulchan-arukh/orach-chayim"))
        .and_then(|work| work["author"].as_str().map(str::to_string))
        .expect("the author of the Shulchan Arukh");
    assert!(
        tool(&mut server, "commentator", json!({"name": author}))["refused"]
            .as_str()
            .is_some(),
        "the premise: the register refuses a base-text author"
    );
    assert_eq!(
        tool(&mut server, "biography", json!({"name": author}))["biography"]["state"],
        json!("no_file"),
        "and before there is a file he has no biography"
    );
    girsa_fixture::put(
        &file,
        &json!({
            "version": "2026-11-30",
            "source": "the first collection",
            "people": [{"name": author, "text": "The one who wrote the Shulchan Arukh."}],
        })
        .to_string(),
    );
    let base_author = tool(&mut server, "biography", json!({"name": author}));
    assert_eq!(base_author["registered"], json!(false), "{base_author}");
    assert_eq!(
        base_author["biography"],
        json!({
            "state": "told",
            "name": author,
            "text": "The one who wrote the Shulchan Arukh.",
            "source": "the first collection",
            "version": "2026-11-30",
        }),
        "{base_author}"
    );

    std::fs::remove_file(&file).expect("the file this test wrote");
}
