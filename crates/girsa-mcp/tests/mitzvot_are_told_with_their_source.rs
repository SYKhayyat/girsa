//! #49 — the MCP `mitzvot` tool gives every numbered mitzvah both numberings,
//! each row's source, and the version of the file it came from.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use serde_json::{json, Value};

use girsa_corpus::mitzvot;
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

#[test]
fn a_verse_answers_under_both_numberings_and_the_file_says_when_it_does_not_hold_one() {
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
    let file = shelf.root().join(mitzvot::FILE);

    // Before the registry exists, the answer says there is no file.
    let absent = tool(
        &mut server,
        "mitzvot",
        json!({"verse": "girsa:genesis/1:1#1"}),
    );
    assert_eq!(absent["state"], json!("no_file"), "{absent}");

    let body = json!({
        "version": "2026-12-18",
        "source": "the mitzvot sheet",
        "rows": [
            {
                "verse": "girsa:genesis/1:1#1",
                "numbering": "rambam",
                "kind": "positive",
                "number": 1,
                "ref": "girsa:mishneh-torah/positive-mitzvot/1#1",
                "source": "the Rambam sheet"
            },
            {
                "verse": "girsa:genesis/1:1#1",
                "numbering": "chinuch",
                "kind": "positive",
                "number": 1,
                "ref": "girsa:sefer-hachinukh/1:1#7"
            }
        ]
    });
    girsa_fixture::put(&file, &body.to_string());
    let told = tool(
        &mut server,
        "mitzvot",
        json!({"verse": "girsa:genesis/1:1#1"}),
    );
    assert_eq!(told["state"], json!("told"), "{told}");
    assert_eq!(told["numberings"], json!(["chinuch", "rambam"]));
    let rows = told["rows"].as_array().expect("both numberings are shown");
    assert_eq!(rows.len(), 2);
    let sources: Vec<&str> = rows
        .iter()
        .map(|row| row["source"].as_str().expect("a row's source"))
        .collect();
    assert!(sources.contains(&"the mitzvot sheet"), "{sources:?}");
    assert!(sources.contains(&"the Rambam sheet"), "{sources:?}");
    assert!(rows.iter().all(|row| row["version"] == json!("2026-12-18")));

    // A verse the file does not hold says so; it is not an empty answer.
    let silent = tool(
        &mut server,
        "mitzvot",
        json!({"verse": "girsa:genesis/1:3#3"}),
    );
    assert_eq!(silent["state"], json!("silent"), "{silent}");

    // The mitzvah direction carries the same provenance and the source verse.
    let one = tool(
        &mut server,
        "mitzvot",
        json!({"numbering": "rambam", "kind": "positive", "number": 1}),
    );
    assert_eq!(one["state"], json!("told"), "{one}");
    assert_eq!(one["rows"][0]["verse"], json!("girsa:genesis/1:1#1"));
    assert_eq!(one["rows"][0]["source"], json!("the Rambam sheet"));
    let none = tool(
        &mut server,
        "mitzvot",
        json!({"numbering": "rambam", "kind": "positive", "number": 2}),
    );
    assert_eq!(none["state"], json!("silent"), "{none}");

    // The list names the new tool.
    let listed = ask(&mut server, 2, "tools/list", json!({}));
    assert!(listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .any(|entry| entry["name"] == json!("mitzvot")));
}
