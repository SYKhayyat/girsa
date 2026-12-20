//! #22 item 4 — the MCP `shiurim` tool converts under both published readings
//! when nobody says which, names the source it came from, and refuses a
//! question across kinds.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use serde_json::{json, Value};

use girsa_mcp::Server;

fn ask(server: &mut Server, id: u32, method: &str, params: Value) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
    let answer = server
        .serve(&line.to_string())
        .expect("a call with an id is answered");
    serde_json::from_str(&answer).expect("the answer is json")
}

fn call(server: &mut Server, name: &str, arguments: Value) -> Value {
    let answered = ask(
        server,
        9,
        "tools/call",
        json!({"name": name, "arguments": arguments}),
    );
    assert!(answered.get("error").is_none(), "{answered}");
    answered["result"].clone()
}

#[test]
fn a_measure_converts_under_both_readings_and_refuses_what_does_not_convert() {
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

    let both = call(
        &mut server,
        "shiurim",
        json!({"value": 1, "unit": "amah", "to": "cm"}),
    );
    assert_eq!(both["isError"], json!(false), "{both}");
    let answer = &both["structuredContent"];
    let opinions = answer["opinions"].as_array().expect("both readings");
    assert_eq!(opinions.len(), 2);
    assert_eq!(opinions[0]["opinion"], json!("naeh"));
    assert_eq!(opinions[0]["called"], json!("R. Chaim Naeh"));
    assert_eq!(opinions[0]["converted"][0]["amount"], json!(48.0));
    assert!(opinions[0]["source"]
        .as_str()
        .unwrap_or_default()
        .contains("Shiurei Torah"));
    assert_eq!(opinions[1]["opinion"], json!("chazon-ish"));
    assert_eq!(opinions[1]["converted"][0]["amount"], json!(57.6));
    assert!(answer["caveat"]
        .as_str()
        .unwrap_or_default()
        .contains("not a pesak"));

    let one = call(
        &mut server,
        "shiurim",
        json!({"value": 1, "unit": "reviit", "to": "ml", "opinion": "chazon-ish"}),
    );
    assert_eq!(one["isError"], json!(false), "{one}");
    let rows = one["structuredContent"]["opinions"]
        .as_array()
        .expect("one");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["converted"][0]["amount"], json!(150.0));

    let cross = call(
        &mut server,
        "shiurim",
        json!({"value": 1, "unit": "amah", "to": "ml"}),
    );
    assert_eq!(cross["isError"], json!(true), "{cross}");
    assert!(cross["structuredContent"]["refused"]
        .as_str()
        .unwrap_or_default()
        .contains("do not convert"));

    let unknown = call(
        &mut server,
        "shiurim",
        json!({"value": 1, "unit": "parsec"}),
    );
    assert_eq!(unknown["isError"], json!(true), "{unknown}");
    assert!(unknown["structuredContent"]["refused"]
        .as_str()
        .unwrap_or_default()
        .contains("parsec"));

    let missing = call(&mut server, "shiurim", json!({}));
    assert_eq!(missing["isError"], json!(true), "{missing}");

    let listed = ask(&mut server, 2, "tools/list", json!({}));
    assert!(listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .any(|entry| entry["name"] == json!("shiurim")));
}
