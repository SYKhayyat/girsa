//! The shell's commands, driven the way the window drives them.
//!
//! # Why this is inside the crate
//!
//! `lib.rs` says *"Everything here is adapter: it holds the open seforim,
//! forwards a question to `girsa_app`, and hands back JSON"* — and that is
//! exactly the half no crate test can reach. `girsa-app`'s tests prove the
//! *answer*; nothing proved the **wiring**: that the command reads the argument
//! it was given, that it asks the crate for the right thing, and that a failure
//! comes back as the JSON the window expects rather than as a panic or a
//! sentence in a log.
//!
//! It lives in `src/` rather than `tests/` because a command is `pub(crate)` and
//! because the state it needs — [`State`] — is the crate's own. `tools/commands.mjs`
//! measures that a command forwards to a `girsa_*` function; this file proves
//! that the forwarding arrives somewhere.
//!
//! # The instrument, and why it is not IPC
//!
//! The first version of this file drove the commands through
//! `tauri::test::get_ipc_response`, which is the door a click goes through. It
//! does not work here, and the reason is measured rather than guessed: the mock
//! runtime builds a `Context` with **no runtime authority**, so every command is
//! refused before its body runs —
//!
//! ```text
//! shelf_tree not allowed. Plugin not found
//! ```
//!
//! — and granting one means building a `RuntimeAuthority` and an ACL by hand
//! through `Context::runtime_authority_mut`, which tauri marks `#[doc(hidden)]`
//! and *"This API is unstable"*. A fence written on an unstable private API is a
//! fence that breaks on a tauri patch release and is deleted rather than fixed.
//!
//! So the commands are called **with the real `tauri::State` a real app holds**
//! (`app.state::<Shared>()`), which is the wiring this file is about: the state
//! the command reaches, the crate function it forwards to, and the shape it hands
//! back. What it is not about — that the command is registered, and that the
//! window passes the argument names the shell declares — is `tools/commands.mjs`,
//! measured over all 145 on every run.
//!
//! # What it does not claim
//!
//! The webview itself: nothing here renders anything, and `app/tools/eyes.mjs` is
//! still the only thing in the repository that has seen a pixel. The window's
//! *behaviour* (a pane, a wheel, a keyboard) is `girsa-desk`'s and the window
//! tests' subject.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use tauri::test::{mock_builder, mock_context, noop_assets, MockRuntime};

use crate::commands::search::Opened;
use crate::state::State;
use crate::Shared;

/// A state with no shelf at all, which is a reader who has not imported yet.
///
/// That reader is the one the window is most likely to get wrong: every command
/// has to answer with a sentence rather than an empty list that looks like a
/// sefer with nothing in it, or worse, a panic.
fn no_shelf(trouble: Option<&str>) -> State {
    State::from_opened(
        Opened {
            shelf: None,
            trouble: trouble.map(str::to_string),
            timeline: None,
            bar: None,
            no_search: None,
            lexicon: None,
            lane: None,
        },
        PathBuf::from("/nonexistent/personal"),
        girsa_app::Session::default(),
        PathBuf::from("/nonexistent/session.json"),
        girsa_app::gedolah::Profiles::default(),
        trouble.map(str::to_string),
    )
}

/// An app with the state managed, so a command can be handed the same
/// `tauri::State` the real window's commands are handed.
fn app(state: State) -> tauri::App<MockRuntime> {
    mock_builder()
        .manage(std::sync::Mutex::new(state) as Shared)
        .build(mock_context(noop_assets()))
        .expect("a mock app")
}

#[test]
fn four_read_only_commands_answer_the_window_without_a_shelf() {
    use tauri::Manager;

    // The instrument first: a state that held a shelf would make the assertions
    // below prove nothing about *no shelf*, so the state is built with none.
    let app = app(no_shelf(Some("no seforim yet")));
    let shared = app.state::<Shared>();

    // `shelf_tree` refuses and says why. Not an empty tree: a reader with no
    // seforim needs the sentence, and an empty array looks like a shelf with
    // nothing in it.
    let tree = crate::commands::shelf::shelf_tree(shared.clone())
        .expect_err("a shelf that is not there is not an empty tree");
    // The refusal is **a code and a sentence**, and the window matches on the
    // code — `girsa_app::trouble::named` is the parser it uses. A refusal that
    // lost its name would still read correctly to a person and would stop
    // matching for the window, which is the failure this pins.
    assert_eq!(
        girsa_app::trouble::named(&tree),
        Some(girsa_app::trouble::Code::NoShelf),
        "the refusal does not carry its code: {tree}"
    );
    assert!(
        tree.ends_with("no seforim yet"),
        "the reader's own sentence is not in the refusal: {tree}"
    );

    // `shelf_works` refuses the same way rather than answering with a list.
    // `Card` has no `Debug`, so the answer is matched rather than `expect_err`ed.
    let works = match crate::commands::shelf::shelf_works(shared.clone(), "Talmud".to_string()) {
        Err(said) => said,
        Ok(cards) => panic!(
            "shelf_works answered with {} cards and no shelf",
            cards.len()
        ),
    };
    assert_eq!(
        girsa_app::trouble::named(&works),
        Some(girsa_app::trouble::Code::NoShelf),
        "shelf_works refuses without its code: {works}"
    );

    // `recent` must **not** refuse: a window with no shelf still shows a recent
    // list, and a refusal there would put an error in front of somebody who has
    // simply not imported yet. This is not the shell's own tolerance — `recent`
    // is written to answer empty (`shelf.rs`: `let Ok(shelf) = … else { return
    // Ok(Vec::new()) }`).
    let recent = crate::commands::shelf::recent(shared.clone()).expect("recent does not refuse");
    assert!(recent.is_empty(), "a fresh session has nothing recent");
    assert_eq!(
        serde_json::to_value(&recent).expect("it serialises"),
        serde_json::json!([]),
        "the window receives an array, not an object and not null"
    );

    // `titles` is the opposite, and that asymmetry is pinned here rather than
    // tidied: it takes the shelf and refuses when there is none. Whether the box
    // should show a refusal for a suggestion list is a question about the window,
    // not about this command — so the contract is asserted as it is, with a name,
    // and any change to it has to be a deliberate change to this line.
    let titles = match crate::commands::shelf::titles(shared, vec!["bavli/berakhot".to_string()]) {
        Err(said) => said,
        Ok(found) => panic!("titles answered with {} cards and no shelf", found.len()),
    };
    assert_eq!(
        girsa_app::trouble::named(&titles),
        Some(girsa_app::trouble::Code::NoShelf),
        "titles refuses without its code: {titles}"
    );
}

#[test]
fn the_state_a_command_reaches_is_the_state_the_window_manages() {
    use tauri::Manager;

    // The negative control for the whole file: if `app.state::<Shared>()` handed
    // back some fresh default instead of the managed state, the test above would
    // pass for the wrong reason. Two states with different trouble sentences have
    // to answer with the two different sentences.
    let first = app(no_shelf(Some("this one")));
    let said = crate::commands::shelf::shelf_tree(first.state::<Shared>())
        .err()
        .unwrap_or_default();
    assert!(said.ends_with("this one"), "{said}");

    let other = app(no_shelf(Some("the other one")));
    let said = crate::commands::shelf::shelf_tree(other.state::<Shared>())
        .err()
        .unwrap_or_default();
    assert!(
        said.ends_with("the other one"),
        "the command did not read the state it was handed: {said}"
    );
}
