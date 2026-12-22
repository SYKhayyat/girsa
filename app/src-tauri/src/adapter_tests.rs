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
//! measured over all 153 on every run.
//!
//! # What it does not claim
//!
//! The webview itself: nothing here renders anything, and `app/tools/eyes.mjs` is
//! still the only thing in the repository that has seen a pixel. The window's
//! *behaviour* (a pane, a wheel, a keyboard) is `girsa-desk`'s and the window
//! tests' subject.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;
use std::sync::Arc;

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
    let tree = crate::commands::shelf::shelf_tree(shared.clone(), None)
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
    let said = crate::commands::shelf::shelf_tree(first.state::<Shared>(), None)
        .err()
        .unwrap_or_default();
    assert!(said.ends_with("this one"), "{said}");

    let other = app(no_shelf(Some("the other one")));
    let said = crate::commands::shelf::shelf_tree(other.state::<Shared>(), None)
        .err()
        .unwrap_or_default();
    assert!(
        said.ends_with("the other one"),
        "the command did not read the state it was handed: {said}"
    );
}

// ---------------------------------------------------------------------------
// A real shelf, and the commands driven against it (#82)
// ---------------------------------------------------------------------------

use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_PERSONAL: AtomicUsize = AtomicUsize::new(0);

/// A personal layer of this test's own. The fixture shelf is shared and
/// read-only; the reader's notes, marks, repairs and session are not.
fn fresh_personal(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "girsa-shell-{}-{name}-{}",
        std::process::id(),
        NEXT_PERSONAL.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a test personal layer");
    dir
}

/// The same state a window has after startup, over the synthetic shelf and its
/// real index. `with_search` is false for the commands that never ask the
/// engine, so their writes cannot touch the shared fixture index.
fn fixture_state(personal: &std::path::Path, with_search: bool) -> State {
    let fixture = girsa_fixture::indexed();
    let opened = crate::commands::search::open_corpus(
        Ok(fixture.root().to_path_buf()),
        personal,
        girsa_fix::Showing::default(),
    );
    assert!(
        opened.shelf.is_some(),
        "the fixture shelf did not open: {:?}",
        opened.trouble
    );
    let mut state = State::from_opened(
        opened,
        personal.to_path_buf(),
        girsa_app::Session::default(),
        personal.join("session.json"),
        girsa_app::gedolah::Profiles::default(),
        None,
    );
    if !with_search {
        state.bar = None;
        state.no_search = Some("no search index in this test".to_string());
    }
    state
}

fn fixture_app(name: &str, with_search: bool) -> (tauri::App<MockRuntime>, PathBuf) {
    let personal = fresh_personal(name);
    let state = fixture_state(&personal, with_search);
    (app(state), personal)
}

fn refusal(said: &str) -> Option<girsa_app::trouble::Code> {
    girsa_app::trouble::named(said)
}

/// What a command answered when it refused. `Result::expect_err` needs `T:
/// Debug`, and view rows deliberately do not derive it — the wire shape is
/// what the window gets, not a debug dump.
trait Refused {
    fn refused(self, why: &str) -> String;
}

impl<T> Refused for Result<T, String> {
    fn refused(self, why: &str) -> String {
        match self {
            Err(said) => said,
            Ok(_) => panic!("{why}"),
        }
    }
}

#[test]
fn settings_commands_write_what_they_were_given_and_refuse_a_spelling_they_do_not_know() {
    use tauri::Manager;

    let (app, _) = fixture_app("settings", false);
    let shared = app.state::<Shared>().clone();

    crate::commands::panes::set_pointing(shared.clone(), "plain".to_string())
        .expect("plain is a pointing");
    crate::commands::luach::set_shemos(shared.clone(), "as-written".to_string())
        .expect("as-written is a shemos setting");
    crate::commands::cite::set_cite_style(shared.clone(), "english".to_string())
        .expect("english is a citation style");
    crate::commands::luach::set_day_turns_at(shared.clone(), 20).expect("20 is an hour");
    crate::commands::settings::set_language(shared.clone(), girsa_app::session::Language::English)
        .expect("english is a language");
    crate::commands::settings::set_interface(shared.clone(), girsa_app::session::Language::English)
        .expect("english is an interface language");
    crate::commands::settings::set_mefarshim_size(shared.clone(), 140)
        .expect("a size is clamped, not refused");

    {
        let state = shared.lock().expect("unpoisoned");
        assert_eq!(state.session.pointing, girsa_app::session::Pointing::Plain);
        assert_eq!(state.session.shemos, girsa_app::shemos::Shemos::AsWritten);
        assert_eq!(state.session.cite, girsa_cite::CiteStyle::English);
        assert_eq!(state.session.day_turns_at, 20);
        assert_eq!(
            state.session.language,
            girsa_app::session::Language::English
        );
        assert_eq!(
            state.session.interface,
            girsa_app::session::Language::English
        );
        assert!(state.session.mefarshim_size > 0);
    }

    for said in [
        crate::commands::panes::set_pointing(shared.clone(), "nonsense".to_string())
            .refused("an unknown pointing is refused"),
        crate::commands::luach::set_shemos(shared.clone(), "nonsense".to_string())
            .refused("an unknown shemos setting is refused"),
        crate::commands::cite::set_cite_style(shared.clone(), "nonsense".to_string())
            .refused("an unknown citation style is refused"),
        crate::commands::luach::set_day_turns_at(shared.clone(), 25)
            .refused("an hour past 23 is refused"),
    ] {
        assert_eq!(
            refusal(&said),
            Some(girsa_app::trouble::Code::NoSuch),
            "a bad setting did not refuse by name: {said}"
        );
    }
}

#[test]
fn key_bindings_can_be_changed_asked_about_and_put_back() {
    use tauri::Manager;

    let (app, _) = fixture_app("keys", false);
    let shared = app.state::<Shared>().clone();

    let press = girsa_app::keys::Press::parse("Ctrl+Alt+F").expect("a press");
    assert!(
        crate::commands::settings::what_key(shared.clone(), press.clone())
            .expect("what_key answers")
            .is_none(),
        "Ctrl+Alt+F was bound before anybody bound it"
    );

    let rows = crate::commands::settings::bind_key(
        shared.clone(),
        "search".to_string(),
        "Ctrl+Alt+F".to_string(),
    )
    .expect("a valid binding is kept");
    assert!(
        rows.iter()
            .any(|row| row.id == "search" && row.bound.as_deref() == Some("Ctrl+Alt+F")),
        "the returned table does not show the new binding"
    );
    assert_eq!(
        crate::commands::settings::what_key(shared.clone(), press.clone())
            .expect("what_key answers")
            .as_deref(),
        Some("search"),
        "what_key does not resolve the binding just made"
    );

    // An empty `to` removes the reader's binding and restores the shipped one.
    crate::commands::settings::bind_key(shared.clone(), "search".to_string(), String::new())
        .expect("empty rebinds back to the default");
    assert!(
        crate::commands::settings::what_key(shared.clone(), press)
            .expect("what_key answers")
            .is_none(),
        "the removed binding still answers"
    );

    let said =
        crate::commands::settings::bind_key(shared, "search".to_string(), "Ctrl+Shift".to_string())
            .refused("a binding with no key in it is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn buffers_save_open_rename_and_copy_out_with_the_refusals_the_drawer_expects() {
    use tauri::Manager;

    let (app, personal) = fixture_app("buffers", false);
    let shared = app.state::<Shared>().clone();

    let saved = crate::commands::buffer::buffer_save(
        shared.clone(),
        "shiur".to_string(),
        "פתיחה".to_string(),
    )
    .expect("saving a buffer writes it");
    assert!(saved.ends_with(".ksav"), "{saved}");
    let opened = crate::commands::buffer::buffer_open(shared.clone(), "shiur".to_string())
        .expect("opening the buffer just saved");
    assert_eq!(opened.text, "פתיחה");
    assert_eq!(opened.name, "shiur");
    assert!(std::path::Path::new(&opened.path).exists());

    // Renaming onto a name already in use is refused unless the reader said so.
    crate::commands::buffer::buffer_save(shared.clone(), "other".to_string(), "אחר".to_string())
        .expect("a second buffer saves");
    let said = crate::commands::buffer::buffer_rename(
        shared.clone(),
        "shiur".to_string(),
        "other".to_string(),
        "גוף".to_string(),
        false,
    )
    .refused("renaming onto another buffer is refused without `over`");
    assert_eq!(
        refusal(&said),
        Some(girsa_app::trouble::Code::AlreadyThere),
        "{said}"
    );
    let kept = crate::commands::buffer::buffer_open(shared.clone(), "other".to_string())
        .expect("the occupied buffer is still there");
    assert_eq!(kept.text, "אחר", "the refused rename overwrote the target");

    let renamed = crate::commands::buffer::buffer_rename(
        shared.clone(),
        "shiur".to_string(),
        "other".to_string(),
        "גוף".to_string(),
        true,
    )
    .expect("with `over` the rename lands");
    assert!(renamed.ends_with("other.ksav"), "{renamed}");
    let old = crate::commands::buffer::buffer_open(shared.clone(), "shiur".to_string())
        .expect("the old buffer was left where it was");
    assert_eq!(old.text, "פתיחה");

    let into = personal.join("chosen");
    let written = crate::commands::buffer::buffer_write_to(
        shared.clone(),
        "other".to_string(),
        "גוף".to_string(),
        into.display().to_string(),
    )
    .expect("writing a copy into a chosen folder");
    assert_eq!(
        std::fs::read_to_string(&written).expect("the copy is readable"),
        "גוף"
    );
    assert!(std::path::Path::new(&written).exists());

    let markup = crate::commands::buffer::source_markup(
        shared.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
        None,
        0,
        Some(3),
    )
    .expect("the selection becomes Ksav markup");
    assert!(!markup.trim().is_empty(), "empty markup for a selection");
    assert!(
        markup.contains("#ציטוט[") && markup.contains("girsa:bavli/berakhot/2a:1"),
        "the selection is not a Ksav quote with its reference: {markup}"
    );
}

#[test]
fn desks_keep_be_refused_and_forget_the_arrangement_they_were_given() {
    use tauri::Manager;

    let (app, _) = fixture_app("desks", false);
    let shared = app.state::<Shared>().clone();

    let rows = crate::commands::desks::desk_keep(shared.clone(), "sugya".to_string(), false)
        .expect("a named desk is kept");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "sugya");
    assert!(rows[0].here);

    // Keeping over a desk of the same name is a destructive overwrite and is
    // refused unless the window says it asked.
    let said = crate::commands::desks::desk_keep(shared.clone(), "sugya".to_string(), false)
        .refused("keeping over a desk without `over` is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::AlreadyThere));
    let rows = crate::commands::desks::desk_keep(shared.clone(), "sugya".to_string(), true)
        .expect("with `over` it overwrites");
    assert_eq!(rows.len(), 1);

    let rows = crate::commands::desks::desk_forget(shared, "sugya".to_string())
        .expect("forgetting a desk answers the remaining list");
    assert!(rows.is_empty(), "the forgotten desk is still listed");
}

#[test]
fn saved_questions_and_folders_round_trip_and_forget_their_members() {
    use tauri::Manager;

    let (app, personal) = fixture_app("questions", false);
    let shared = app.state::<Shared>().clone();

    let kept = crate::commands::questions::query_keep(
        shared.clone(),
        "krias-shema".to_string(),
        "קריאת שמע".to_string(),
    )
    .expect("a saved query is kept");
    assert_eq!(kept.name, "krias-shema");
    assert_eq!(kept.typed, "קריאת שמע");
    assert_eq!(
        crate::commands::questions::query_recall(shared.clone(), "krias-shema".to_string())
            .expect("recalling the saved query hands the line back"),
        "קריאת שמע"
    );

    let members = crate::commands::questions::folder_edit(
        shared.clone(),
        "chaburah".to_string(),
        Some("חבורה".to_string()),
        "put".to_string(),
        "work:bavli/berakhot".to_string(),
    )
    .expect("putting a sefer in a new folder makes the folder");
    assert_eq!(members, 1);
    assert_eq!(
        crate::commands::questions::folder_edit(
            shared.clone(),
            "chaburah".to_string(),
            None,
            "take-out".to_string(),
            "work:bavli/berakhot".to_string(),
        )
        .expect("taking the member out"),
        0
    );
    assert!(
        crate::commands::questions::folder_forget(shared.clone(), "chaburah".to_string())
            .expect("forgetting an existing folder answers true")
    );
    assert!(
        !crate::commands::questions::folder_forget(shared.clone(), "chaburah".to_string())
            .expect("forgetting a missing folder answers false")
    );
    assert!(
        crate::commands::questions::query_forget(shared.clone(), "krias-shema".to_string())
            .expect("forgetting the saved query answers true")
    );

    let into = personal.join("layer-out");
    let exported =
        crate::commands::questions::export_layer(shared, Some(into.display().to_string()))
            .expect("the layer exports into the chosen folder");
    assert!(exported.contains(&into.display().to_string()), "{exported}");
    assert!(into.exists(), "the export folder was not made");
}

#[test]
fn notes_and_marks_are_written_read_edited_and_forgotten() {
    use tauri::Manager;

    let (app, _) = fixture_app("notes", false);
    let shared = app.state::<Shared>().clone();
    let at = "girsa:bavli/berakhot/2a:1#1".to_string();

    let note = crate::commands::yours::note_write(
        shared.clone(),
        at.clone(),
        Some("קריאת שמע".to_string()),
        "מה שכתבתי".to_string(),
    )
    .expect("a note is written on a line");
    assert!(!note.name.is_empty(), "the note has no id");
    let paras = crate::commands::yours::note_read(shared.clone(), note.name.clone())
        .expect("the note reads back");
    assert_eq!(paras.len(), 1);
    assert_eq!(paras[0].text, "מה שכתבתי");

    let edited = crate::commands::yours::note_edit(
        shared.clone(),
        note.name.clone(),
        "append".to_string(),
        None,
        Some("ועוד".to_string()),
    )
    .expect("appending a paragraph");
    assert_eq!(edited.len(), 2);
    assert!(
        crate::commands::yours::note_forget(shared.clone(), note.name.clone())
            .expect("forgetting the note answers true")
    );

    let mark = crate::commands::yours::mark_here(
        shared.clone(),
        at.clone(),
        Some(0),
        Some(4),
        Some("פתיחה".to_string()),
        Some("yellow".to_string()),
    )
    .expect("highlighting the first word");
    assert_eq!(mark.at, at);
    assert_eq!(mark.label.as_deref(), Some("פתיחה"));
    let marks = crate::commands::yours::marks_in(shared.clone(), "bavli/berakhot".to_string())
        .expect("marks in the sefer come back placed");
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].id, mark.id);
    assert!(
        crate::commands::yours::mark_forget(shared.clone(), mark.id.clone())
            .expect("taking the mark back answers true")
    );
    assert!(!crate::commands::yours::mark_forget(shared, mark.id)
        .expect("forgetting a missing mark answers false"));
}

#[test]
fn a_clip_writes_a_note_and_a_highlight_where_the_reader_stood() {
    use tauri::Manager;

    let (app, _) = fixture_app("clip", false);
    let shared = app.state::<Shared>().clone();
    let at = "girsa:bavli/berakhot/2a:1#1".to_string();

    let clipped = crate::commands::yours::clip_here(shared.clone(), at.clone(), Some(0), Some(9))
        .expect("clipping the first characters of the line");
    assert_eq!(clipped.on, vec![at.clone()]);
    assert!(
        !clipped.title.is_empty(),
        "the clip is named from its words"
    );
    assert_eq!(clipped.paragraphs, 1);
    let paras = crate::commands::yours::note_read(shared.clone(), clipped.name.clone())
        .expect("the clipped note reads back");
    assert_eq!(paras.len(), 1);
    assert_eq!(paras[0].text, clipped.opening);

    let notes = crate::commands::yours::notes(shared.clone()).expect("the notes list");
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].name, clipped.name);

    let marks = crate::commands::yours::marks_in(shared.clone(), "bavli/berakhot".to_string())
        .expect("marks in the sefer come back placed");
    assert_eq!(marks.len(), 1, "the clipped words stay lit");
    assert_eq!(marks[0].kind, "highlight");
    assert_eq!(marks[0].span, Some((0, 9)));
    assert!(!marks[0].was.is_empty());

    // With nothing highlighted the whole line is clipped, and no second mark
    // is made for it.
    let line = crate::commands::yours::clip_here(shared.clone(), at, None, None)
        .expect("clipping the line");
    assert_eq!(line.paragraphs, 1);
    assert_ne!(line.opening, clipped.opening);
    assert_eq!(
        crate::commands::yours::notes(shared.clone())
            .expect("the notes list")
            .len(),
        2
    );
    assert_eq!(
        crate::commands::yours::marks_in(shared, "bavli/berakhot".to_string())
            .expect("marks in the sefer")
            .len(),
        1
    );
}

#[test]
fn the_arrangement_commands_change_the_tree_and_reset_puts_it_back() {
    use tauri::Manager;

    let (app, _) = fixture_app("arrangement", false);
    let shared = app.state::<Shared>().clone();

    let made = crate::commands::shelf::shelf_make(
        shared.clone(),
        girsa_app::arrangement::TOP.to_string(),
        "חבורה".to_string(),
    )
    .expect("a made shelf gets a key");
    assert!(!made.is_empty());
    crate::commands::shelf::shelf_put_work(
        shared.clone(),
        "bavli/berakhot".to_string(),
        made.clone(),
    )
    .expect("a sefer is put on the made shelf");
    // Moving a shelf into its own child is the one arrangement edit with a
    // refusal, and it comes back as a sentence the window can show. It is
    // checked before the shelf is moved, while `תלמוד/בבלי` still hangs under
    // `תלמוד` in the shipped tree.
    let said = crate::commands::shelf::shelf_put_shelf(
        shared.clone(),
        "תלמוד".to_string(),
        "תלמוד/בבלי".to_string(),
    )
    .refused("a shelf cannot be put inside its own child");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::Cycle));
    crate::commands::shelf::shelf_put_shelf(shared.clone(), "תלמוד/בבלי".to_string(), made.clone())
        .expect("a shipped shelf is moved under the made one");
    crate::commands::shelf::shelf_rename(shared.clone(), made.clone(), "חבורה חדשה".to_string())
        .expect("a shelf is renamed");
    crate::commands::shelf::shelf_pin(shared.clone(), made.clone(), "bavli/berakhot".to_string())
        .expect("a sefer is pinned to the front");

    // The map's filter is Rust's too, and a typed word finds a shelf by its
    // title without the window needing a second Hebrew folder.
    let map = crate::commands::shelf::shelf_tree(shared.clone(), Some("חבורה".to_string()))
        .expect("the map filter answers");
    assert!(
        map.iter().any(|branch| branch.title.contains("חבורה")),
        "the typed map kept nothing"
    );
    let empty = crate::commands::shelf::shelf_tree(shared.clone(), Some("זזזז".to_string()))
        .expect("the map filter answers on no match");
    assert!(empty.is_empty(), "a filter matching nothing kept shelves");

    // The commentator register's filter is Rust's as well; a query that is not
    // a name keeps nobody, and the empty query keeps the whole register.
    let all =
        crate::commands::people::commentators(shared.clone(), None).expect("the register reads");
    let none = crate::commands::people::commentators(shared.clone(), Some("זזזז".to_string()))
        .expect("the filtered register reads");
    assert!(none.people.is_empty());
    assert_eq!(none.anonymous, all.anonymous);

    crate::commands::shelf::shelf_reset(shared).expect("resetting the arrangement is not refused");
}

#[test]
fn a_parenthesised_sheet_comes_back_with_its_readable_entries_and_unread_refs() {
    use tauri::Manager;

    let (app, _) = fixture_app("sheet", false);
    let shared = app.state::<Shared>().clone();

    let sheet = crate::commands::nav::sheet_open(
        shared,
        vec![
            "girsa:bavli/berakhot/2a:1".to_string(),
            "girsa:bavli/berakhot/99b:1".to_string(),
        ],
    )
    .expect("the sheet answers with both halves");
    assert_eq!(sheet.entries.len(), 1, "the readable ref did not make it");
    assert!(
        sheet.entries[0].words.contains("מאימתי") || !sheet.entries[0].words.is_empty(),
        "the entry has no words"
    );
    assert_eq!(sheet.unread.len(), 1, "the unreadable ref was swallowed");
    assert_eq!(sheet.unread[0].reference, "girsa:bavli/berakhot/99b:1");
}

#[test]
fn a_reference_opened_by_hand_lands_on_a_segment_and_is_ksav_presence_answers() {
    use tauri::Manager;

    let (app, _) = fixture_app("cite", false);
    let shared = app.state::<Shared>().clone();

    let landing =
        crate::commands::cite::cite_open(shared.clone(), "girsa:bavli/berakhot/2a:1".to_string())
            .expect("a valid reference opens");
    assert_eq!(landing.slug, "bavli/berakhot");
    assert!(landing.id.starts_with("girsa:bavli/berakhot/2a:1"));
    assert_eq!(landing.reference, "girsa:bavli/berakhot/2a:1");

    let said = crate::commands::cite::cite_open(shared, "not a reference".to_string())
        .refused("words that are not a reference are refused");
    assert!(!said.is_empty());

    // Local presence: no endpoint file in a test process, so not live. The
    // command must not panic or need a paired Ksav to answer.
    let presence = crate::commands::cite::ksav_presence();
    assert!(matches!(
        presence,
        girsa_post::Presence::NotRunning
            | girsa_post::Presence::Stale { .. }
            | girsa_post::Presence::Live { .. }
    ));
}

#[test]
fn a_link_drawn_by_hand_lands_and_a_bad_reanchor_end_is_refused() {
    use tauri::Manager;

    let (app, _) = fixture_app("links", false);
    let shared = app.state::<Shared>().clone();
    let from = "girsa:bavli/berakhot/2a:1#1";
    let to = "girsa:bavli/berakhot/2a:2#2";

    crate::commands::links::link_draw(
        shared.clone(),
        from.to_string(),
        to.to_string(),
        "comments-on".to_string(),
    )
    .expect("drawing a link by hand writes it into the reader's layer");

    let said = crate::commands::links::link_draw(
        shared.clone(),
        from.to_string(),
        to.to_string(),
        "not-a-kind".to_string(),
    )
    .refused("an unknown link type is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    let edge = format!("{from} → {to}");
    let said = crate::commands::links::link_reanchor(
        shared.clone(),
        edge.clone(),
        "nowhere".to_string(),
        "girsa:bavli/berakhot/2a:3#3".to_string(),
    )
    .refused("an unknown end is refused rather than guessed");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    // `end` is named for the same reason: the command must inspect it before
    // touching the layer.
    crate::commands::links::link_reanchor(
        shared,
        "not an edge".to_string(),
        "to".to_string(),
        "girsa:bavli/berakhot/2a:3#3".to_string(),
    )
    .refused("an edge that is not an edge is refused");
}

#[test]
fn a_chain_walk_and_its_forks_read_the_fixture_links_in_both_directions() {
    use tauri::Manager;

    let (app, _) = fixture_app("chain", false);
    let shared = app.state::<Shared>().clone();
    let at = "girsa:bavli/berakhot/2a:1#1".to_string();

    let walk = crate::commands::chain::chain_walk(
        shared.clone(),
        at.clone(),
        "forward".to_string(),
        Some(2),
    )
    .expect("a forward chain walk works");
    let _ = serde_json::to_value(&walk).expect("a chain serializes");
    let back =
        crate::commands::chain::chain_walk(shared.clone(), at.clone(), "back".to_string(), None)
            .expect("a backward chain walk works");
    let _ = serde_json::to_value(&back).expect("a chain serializes");

    let said = crate::commands::chain::chain_walk(
        shared.clone(),
        at.clone(),
        "sideways".to_string(),
        None,
    )
    .refused("an unknown direction is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    let forked =
        crate::commands::chain::chain_forks(shared, at).expect("the forks at a line come back");
    let _ = serde_json::to_value(&forked).expect("the forks serialize");
}

#[test]
fn mefarshim_commands_tick_the_list_answer_a_line_and_say_which_are_usual() {
    use tauri::Manager;

    let (app, _) = fixture_app("mefarshim", false);
    let shared = app.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();

    let before = crate::commands::mefarshim::mefarshim(shared.clone(), slug.clone())
        .expect("the mefarshim list comes back");
    assert!(
        before.link_counts.is_empty(),
        "margin link counts are off until the reader asks"
    );
    let _ = serde_json::to_value(&before).expect("mefarshim serialize");

    crate::commands::settings::set_look(
        shared.clone(),
        girsa_app::session::Look {
            show_link_counts: true,
            ..girsa_app::session::Look::default()
        },
    )
    .expect("the look setting takes");
    let counted = crate::commands::mefarshim::mefarshim(shared.clone(), slug.clone())
        .expect("the mefarshim list comes back with link counts");
    let _ = serde_json::to_value(&counted).expect("mefarshim serialize");
    crate::commands::settings::set_look(shared.clone(), girsa_app::session::Look::default())
        .expect("the look setting resets");

    let ticked = crate::commands::mefarshim::choose_mefaresh(
        shared.clone(),
        slug.clone(),
        "bavli/rashi-on-berakhot".to_string(),
        true,
    )
    .expect("ticking Rashi answers the whole list");
    let _ = serde_json::to_value(&ticked).expect("mefarshim serialize");

    let usual = crate::commands::mefarshim::choose_the_usual(shared.clone(), slug.clone())
        .expect("choosing the usual mefarshim answers the whole list");
    let _ = serde_json::to_value(&usual).expect("mefarshim serialize");

    let paired = crate::commands::mefarshim::pair_alongside(
        shared.clone(),
        "shulchan-arukh/orach-chayim".to_string(),
        "bavli/berakhot".to_string(),
        true,
    )
    .expect("a reader-made pair alongside is kept");
    let _ = serde_json::to_value(&paired).expect("mefarshim serialize");

    let comments = crate::commands::mefarshim::mefarshim_at(
        shared.clone(),
        slug.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
    )
    .expect("the ticked mefarshim on a line come back");
    let _ = serde_json::to_value(&comments).expect("comments serialize");

    let opened = crate::commands::mefarshim::open_sefer(shared.clone(), slug.clone())
        .expect("a sefer opens for a pane");
    let opened = serde_json::to_value(&opened).expect("text serializes");
    assert!(opened.get("lines").is_some(), "an opened sefer has lines");

    let contents = crate::commands::mefarshim::sefer_contents(shared.clone(), slug.clone(), None)
        .expect("the table of contents is built from addresses");
    assert!(!contents.is_empty(), "a non-empty sefer has contents");
    let some = contents
        .first()
        .map(|entry| {
            entry
                .address
                .split(' ')
                .next()
                .unwrap_or_default()
                .to_string()
        })
        .unwrap_or_default();
    let filtered =
        crate::commands::mefarshim::sefer_contents(shared.clone(), slug.clone(), Some(some))
            .expect("a typed filter narrows the contents");
    assert!(
        !filtered.is_empty() && filtered.len() <= contents.len(),
        "the typed filter kept nothing or more than there was"
    );
    let indices = crate::commands::mefarshim::sefer_indices_of(
        shared,
        slug,
        vec![
            "girsa:bavli/berakhot/2a:1#1".to_string(),
            "not-a-segment".to_string(),
        ],
    )
    .expect("indices come back in the order asked");
    assert!(
        indices[0].is_some(),
        "the first valid segment was not found"
    );
    assert_eq!(indices[1], None, "a malformed id became an index");
}

#[test]
fn reading_commands_answer_words_a_sheet_and_a_chip_on_the_find_bar() {
    use tauri::Manager;

    let (app, _) = fixture_app("reading", true);
    let shared = app.state::<Shared>().clone();

    let word = crate::commands::reading::sefer_word(
        shared.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
        0,
        6,
    )
    .expect("the highlighted characters are read out as words");
    assert!(!word.trim().is_empty(), "an empty word came back");

    let said = crate::commands::reading::sefer_said(
        shared.clone(),
        "bavli/berakhot".to_string(),
        "מאימתי".to_string(),
    )
    .expect("a concordance of one word answers");
    let json = serde_json::to_value(&said).expect("said serializes");
    assert!(
        json.get("total")
            .and_then(serde_json::Value::as_u64)
            .is_some(),
        "the answer has no total: {json}"
    );

    let sheet = crate::commands::reading::sefer_sheet(
        shared.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
    )
    .expect("a printable run of the sefer comes back");
    let sheet = serde_json::to_value(&sheet).expect("a sheet serializes");
    assert!(sheet.get("lines").is_some(), "the sheet has no lines");

    crate::commands::reading::find_here_chip(shared, "match".to_string(), "Contains".to_string())
        .expect("a chip on the find bar can be chosen");
}

#[test]
fn the_search_chips_scope_and_rungs_edit_the_chips_the_engine_reads() {
    use tauri::Manager;

    let (app, _) = fixture_app("search", true);
    let shared = app.state::<Shared>().clone();

    crate::commands::search::find_chip(shared.clone(), "mode".to_string(), "Smart".to_string())
        .expect("a valid chip choice is kept");
    let failed = crate::commands::search::find_chip(
        shared.clone(),
        "mode".to_string(),
        "NotAMode".to_string(),
    )
    .refused("an invented chip choice is refused");
    assert!(!failed.is_empty());

    crate::commands::search::find_narrow(
        shared.clone(),
        girsa_search::facets::Dimension::Sefer,
        girsa_search::facets::Row {
            key: "bavli/berakhot".to_string(),
            label: "ברכות".to_string(),
            count: 0,
            depth: 0,
        },
        false,
    )
    .expect("clicking a facet row narrows the scope");
    let narrowed =
        crate::commands::search::find_scope(shared.clone()).expect("the edited scope comes back");
    let json = serde_json::to_value(&narrowed).expect("scope serializes");
    assert_eq!(
        json.get("seforim").and_then(serde_json::Value::as_u64),
        Some(1),
        "narrowing to one sefer did not count one: {json}"
    );

    crate::commands::search::find_whole_shelf(shared.clone())
        .expect("resetting to the whole shelf");
    let everything =
        crate::commands::search::find_scope(shared.clone()).expect("the scope comes back");
    let json = serde_json::to_value(&everything).expect("scope serializes");
    assert_eq!(
        json.get("everything").and_then(serde_json::Value::as_bool),
        Some(true),
        "{json}"
    );

    crate::commands::search::find_scope_set(
        shared.clone(),
        girsa_search::facets::Dimension::Sefer,
        "bavli/berakhot".to_string(),
        "ברכות".to_string(),
        true,
    )
    .expect("ticking a row in the scope tree sets it");
    let ticked =
        crate::commands::search::find_scope(shared.clone()).expect("the scope after ticking");
    let json = serde_json::to_value(&ticked).expect("scope serializes");
    assert_eq!(
        json.get("seforim").and_then(serde_json::Value::as_u64),
        Some(1),
        "the ticked row did not narrow the scope: {json}"
    );
    crate::commands::search::find_scope_drop(shared.clone(), 0)
        .expect("dropping the first scope step");
    let dropped =
        crate::commands::search::find_scope(shared.clone()).expect("the scope after dropping");
    let json = serde_json::to_value(&dropped).expect("scope serializes");
    assert_eq!(
        json.get("everything").and_then(serde_json::Value::as_bool),
        Some(true),
        "dropping the only step did not restore the shelf: {json}"
    );

    crate::commands::questions::folder_edit(
        shared.clone(),
        "study".to_string(),
        Some("לימוד".to_string()),
        "put".to_string(),
        "work:bavli/berakhot".to_string(),
    )
    .expect("a folder holding one sefer");
    let in_folder =
        crate::commands::search::find_scope_folder(shared.clone(), "study".to_string(), true)
            .expect("the folder narrows the scope");
    let json = serde_json::to_value(&in_folder).expect("scope serializes");
    assert_eq!(
        json.get("seforim").and_then(serde_json::Value::as_u64),
        Some(1),
        "the folder did not narrow to its one sefer: {json}"
    );
    assert!(
        json.get("said")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|said| said.contains("לימוד")),
        "the folder title is not in the scope sentence: {json}"
    );
    crate::commands::search::find_scope_folder(shared, "study".to_string(), false)
        .expect("unticking the folder drops its step");
}

#[test]
fn a_search_rung_and_its_refusal_answer_from_the_real_index() {
    use tauri::Manager;

    let (app, _) = fixture_app("rung", true);
    let shared = app.state::<Shared>().clone();

    let page = crate::commands::search::find_rung(
        shared.clone(),
        "יתגבר כארי".to_string(),
        1,
        "prefixes".to_string(),
    )
    .expect("a rung widens a search and reports itself");
    let json = serde_json::to_value(&page).expect("a found page serializes");
    assert!(
        json.get("header").is_some(),
        "a search has no header: {json}"
    );

    let said = crate::commands::search::find_rung(
        shared,
        "יתגבר כארי".to_string(),
        1,
        "not-a-rung".to_string(),
    )
    .refused("an unknown rung is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn mefarshim_kept_for_a_shelf_open_with_the_tab_and_can_be_forgotten() {
    use tauri::Manager;

    let (app, _) = fixture_app("kept-mefarshim", false);
    let shared = app.state::<Shared>().clone();

    let pane = crate::commands::panes::open_tab(shared.clone(), "bavli/berakhot".to_string(), None)
        .expect("opening a tab");
    crate::commands::panes::split(
        shared.clone(),
        pane,
        "vertical".to_string(),
        "bavli/rashi-on-berakhot".to_string(),
        true,
    )
    .expect("opening Rashi beside the daf");
    crate::commands::panes::keep_mefarshim(shared.clone(), "תלמוד/בבלי".to_string())
        .expect("keeping the open mefarshim for the shelf");

    assert!(
        crate::commands::panes::forget_mefarshim(shared.clone(), "תלמוד/בבלי".to_string(),)
            .expect("forgetting the kept mefarshim answers whether there were any"),
        "there were mefarshim kept a moment ago"
    );
    assert!(
        !crate::commands::panes::forget_mefarshim(shared.clone(), "תלמוד/בבלי".to_string(),)
            .expect("forgetting again is not an error"),
        "there was nothing left to forget"
    );

    crate::commands::panes::close_pane(shared, pane)
        .expect("closing a pane is not refused even after a split");
}

#[test]
fn a_corpus_can_be_chosen_and_a_folder_that_is_not_one_is_refused() {
    use tauri::Manager;

    let personal = fresh_personal("choose-corpus");
    let state = State::from_opened(
        crate::commands::search::Opened {
            shelf: None,
            trouble: Some("no shelf yet".to_string()),
            timeline: None,
            bar: None,
            no_search: Some("no shelf to search".to_string()),
            lexicon: None,
            lane: None,
        },
        personal,
        girsa_app::Session::default(),
        PathBuf::from("/nonexistent/session.json"),
        girsa_app::gedolah::Profiles::default(),
        Some("no shelf yet".to_string()),
    );
    let app = app(state);
    let shared = app.state::<Shared>().clone();
    let fixture = girsa_fixture::indexed();

    let bogus = fresh_personal("not-a-corpus");
    let said = crate::choose_corpus(shared.clone(), bogus.display().to_string())
        .refused("a folder with no shelf marker is refused");
    assert_eq!(
        refusal(&said),
        Some(girsa_app::trouble::Code::NotACorpus),
        "a non-corpus folder did not name its refusal: {said}"
    );

    crate::choose_corpus(shared.clone(), fixture.root().display().to_string())
        .expect("the fixture corpus opens and is remembered");
    {
        let state = shared.lock().expect("unpoisoned");
        assert!(
            state.shelf.is_some(),
            "the chosen folder did not open a shelf"
        );
        assert_eq!(
            state.session.corpus.as_deref(),
            Some(fixture.root()),
            "the chosen folder was not remembered"
        );
    }
}

#[test]
fn the_ocr_queue_refuses_an_unknown_candidate_and_records_no_decision() {
    use tauri::Manager;

    let (app, _) = fixture_app("queue", false);
    let shared = app.state::<Shared>().clone();

    let said = crate::commands::queue::suspect_at(
        shared.clone(),
        "no-such-suspect".to_string(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
    )
    .refused("an unknown candidate is refused by name");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    let said = crate::commands::queue::suspect_decide(
        shared.clone(),
        "no-such-suspect".to_string(),
        "fixed".to_string(),
    )
    .refused("deciding an unknown candidate is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    let said = crate::commands::queue::suspect_decide(
        shared,
        "no-such-suspect".to_string(),
        "not-a-decision".to_string(),
    )
    .refused("an invented decision is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn the_semantic_lane_reports_its_off_state_answers_and_keeps_its_own_settings() {
    use tauri::Manager;

    let (app, _) = fixture_app("lane", false);
    let shared = app.state::<Shared>().clone();

    let row = crate::commands::lane::lane_state(shared.clone())
        .expect("a lane that is off still reports its state");
    let json = serde_json::to_value(&row).expect("the lane row serializes");
    assert_eq!(
        json.get("state").and_then(serde_json::Value::as_str),
        Some("off"),
        "a fresh lane is not off: {json}"
    );

    let answer = crate::commands::lane::lane_ask(
        shared.clone(),
        "where is krias shema".to_string(),
        Some(2),
    )
    .expect("asking an off lane is an answer, not an error");
    let json = serde_json::to_value(&answer).expect("the lane answer serializes");
    assert!(
        json.get("refused").is_some_and(|value| !value.is_null()),
        "an off lane did not refuse the question in its answer: {json}"
    );

    crate::commands::lane::lane_allow_fetch(shared.clone(), true)
        .expect("allow-fetch is a setting on the lane");
    crate::commands::lane::lane_set(shared.clone(), false, None)
        .expect("turning the lane off is allowed");
    let chosen = crate::commands::lane::lane_choose(
        shared.clone(),
        Some("bavli/berakhot".to_string()),
        true,
        false,
    )
    .expect("choosing one sefer for a lane that is off still keeps the choice");
    let json = serde_json::to_value(&chosen).expect("the lane row serializes");
    assert!(json.get("coverage").is_some(), "{json}");
    crate::commands::lane::lane_stop(shared)
        .expect("stopping a lane that is not working is not an error");
}

/// A model that takes its time, so a job can be caught in the middle of one
/// batch and told to stop.
struct SlowEmbedder {
    calls: Arc<AtomicUsize>,
    delay: std::time::Duration,
}

impl girsa_lane::Embedder for SlowEmbedder {
    fn fingerprint(&self) -> &str {
        "slow-stub-1"
    }

    fn dims(&self) -> usize {
        2
    }

    fn embed(&self, texts: &[&str]) -> Result<Vec<girsa_lane::Embedded>, girsa_lane::ModelError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(self.delay);
        Ok(texts
            .iter()
            .map(|_| girsa_lane::Embedded {
                vector: vec![1.0, 0.0],
                truncated: false,
            })
            .collect())
    }
}

#[test]
fn the_lane_embed_job_runs_on_its_own_thread_and_stops_when_told() {
    use tauri::Manager;

    let personal = fresh_personal("lane-embed");
    let mut state = fixture_state(&personal, false);
    let calls = Arc::new(AtomicUsize::new(0));
    let adjacency = {
        let shelf = state.shelf().expect("a fixture shelf");
        let lane = girsa_lane::Lane::with(
            &personal,
            Arc::new(SlowEmbedder {
                calls: Arc::clone(&calls),
                delay: std::time::Duration::from_millis(250),
            }),
        );
        let root = shelf.root().to_path_buf();
        let mut adjacency = girsa_nearby::Adjacency::with(&root, lane, &shelf);
        adjacency
            .choose(girsa_lane::Chosen::everything(), &shelf)
            .expect("the selection saves");
        adjacency
    };
    state.lane = Some(Arc::new(std::sync::RwLock::new(adjacency)));
    let heard: Arc<std::sync::Mutex<Vec<(String, girsa_app::view::LaneProgress)>>> =
        Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = Arc::clone(&heard);
    state.lane_events = Some(Arc::new(move |event, progress| {
        sink.lock()
            .expect("the recorder is not poisoned")
            .push((event.to_string(), progress));
    }));

    let app = app(state);
    let shared = app.state::<Shared>().clone();
    crate::commands::lane::lane_embed(shared.clone()).expect("the job starts");

    // Wait until the model is actually inside its first batch.
    let waited = std::time::Instant::now();
    while calls.load(Ordering::SeqCst) == 0 && waited.elapsed() < std::time::Duration::from_secs(2)
    {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        calls.load(Ordering::SeqCst) > 0,
        "the job never entered the model"
    );

    let twice = crate::commands::lane::lane_embed(shared.clone())
        .refused("a second job while one is running is refused");
    assert_eq!(
        refusal(&twice),
        Some(girsa_app::trouble::Code::AlreadyWorking)
    );

    crate::commands::lane::lane_stop(shared.clone()).expect("stop is a setting");
    let working = {
        let state = shared.lock().expect("the state is not poisoned");
        Arc::clone(&state.working)
    };
    let waited = std::time::Instant::now();
    while working.load(Ordering::SeqCst) && waited.elapsed() < std::time::Duration::from_secs(5) {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(
        !working.load(Ordering::SeqCst),
        "the job thread never let go of the claim"
    );
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "the job embedded another batch after stop"
    );
    let events = heard.lock().expect("the recorder is not poisoned");
    assert!(
        events
            .iter()
            .any(|(event, progress)| event == "lane-embed" && progress.doing == "done"),
        "the job never reported that it finished: {:?}",
        events.iter().map(|(event, _)| event).collect::<Vec<_>>()
    );
    assert!(
        events
            .iter()
            .any(|(event, progress)| event == "lane-embed" && progress.doing == "embed"),
        "the job never reported a batch"
    );
}

#[test]
fn the_update_check_asks_the_release_endpoint_and_reports_what_it_found() {
    use tauri::Manager;

    const ANSWER: &str =
        include_str!("../../../crates/girsa-app/tests/stand-in/github-release.response.json");
    let personal = fresh_personal("updates");
    let mut state = fixture_state(&personal, false);
    state.check_release = Arc::new(|running| girsa_app::newer::release_from(ANSWER, running));
    let app = app(state);
    let shared = app.state::<Shared>().clone();

    let found = crate::commands::updates::check_for_update(shared.clone())
        .expect("the check answers from the response");
    assert_eq!(found.running, env!("CARGO_PKG_VERSION"));
    assert_eq!(found.latest.as_deref(), Some("v9.9.9"));
    assert!(found.newer);
    assert_eq!(
        found.at.as_deref(),
        Some("https://github.com/SYKhayyat/girsa/releases/tag/v9.9.9")
    );

    {
        let mut state = shared.lock().expect("the state is not poisoned");
        state.check_release = Arc::new(|_| {
            Err(girsa_app::newer::CheckError::Unreachable(
                "no network here".to_string(),
            ))
        });
    }
    let said = crate::commands::updates::check_for_update(shared)
        .refused("an unreachable check is refused, never answered as up to date");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::Offline));
}

#[test]
fn a_scan_answers_its_reading_and_refuses_a_page_it_does_not_have() {
    use tauri::Manager;

    let (app, _) = fixture_app("scans", false);
    let shared = app.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();

    let reading = crate::commands::scans::scan_reading(shared.clone(), slug.clone())
        .expect("how far a scan has been read is asked of any work");
    let json = serde_json::to_value(&reading).expect("a reading serializes");
    assert!(json.get("slug").is_some(), "{json}");

    assert!(
        crate::commands::scans::scan_words(shared.clone(), slug.clone(), 1)
            .expect("an unread page answers with no words")
            .is_none(),
        "an unread page answered with words"
    );

    let said = crate::commands::scans::scan_read_page(
        shared.clone(),
        slug.clone(),
        1,
        0.0,
        100.0,
        Vec::new(),
    )
    .refused("a page with no width is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoPage));

    crate::commands::scans::scan_read_page(
        shared.clone(),
        slug.clone(),
        1,
        100.0,
        100.0,
        Vec::new(),
    )
    .expect("glyphs read off a page are recorded");
    let words = crate::commands::scans::scan_words(shared.clone(), slug.clone(), 1)
        .expect("the page just read comes back");
    assert!(words.is_some(), "the page was recorded and then lost");

    let said = crate::commands::scans::scan_ocr_page(
        shared.clone(),
        slug.clone(),
        1,
        10,
        10,
        "not base64 !!!".to_string(),
    )
    .refused("a picture that is not base64 is refused");
    assert!(said.contains("did not decode"), "{said}");

    let said = crate::commands::scans::scan_mark(shared.clone(), slug.clone(), 1, 2, 1, None, None)
        .refused("a reversed highlight is refused");
    assert_eq!(
        refusal(&said),
        Some(girsa_app::trouble::Code::NothingChosen)
    );

    let _ = crate::commands::scans::scan_mark(shared.clone(), slug.clone(), 1, 0, 0, None, None)
        .refused("marking a page nobody read is refused");
    let _ = crate::commands::scans::scan_marks(shared.clone(), slug.clone(), 1)
        .refused("highlights on a work that is not a scan are refused");

    // A work that is not a scan has no paged mapping to address.
    let _ = crate::commands::scans::scan_at(shared.clone(), slug.clone(), 1)
        .refused("a page of a non-scan has no printed address");
    let _ = crate::commands::scans::scan_page_of(shared.clone(), slug.clone(), "2a".to_string())
        .refused("a non-scan cannot answer where a daf is");
    let _ = crate::commands::scans::scan_copy(shared.clone(), slug.clone(), 1)
        .refused("a non-scan cannot be copied as a mareh makom");

    let said = crate::commands::scans::scan_map(
        shared.clone(),
        slug.clone(),
        "not-a-scheme".to_string(),
        Vec::new(),
        None,
    )
    .refused("an unknown paging scheme is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));

    let _ = crate::commands::scans::scan_gap(shared.clone())
        .expect("the gap report answers for a shelf with an index");

    let _ = crate::commands::scans::scan_forget(shared, slug)
        .refused("forgetting a mapping on a non-scan still reaches the scan check");
}

#[test]
fn book_details_answers_the_identity_credits_and_counts_from_the_record() {
    use tauri::Manager;

    let (built, _) = fixture_app("book-details", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();

    let book = crate::commands::shelf::book_details(shared.clone(), slug.clone())
        .expect("a sefer on the shelf has a page");
    let json = serde_json::to_value(&book).expect("the book page serializes");
    assert_eq!(json["work"]["slug"], slug);
    assert!(
        json["credits"]
            .as_array()
            .is_some_and(|credits| credits.iter().any(|credit| credit["of"] == "source")),
        "the credits are generated from the record: {json}"
    );
    assert!(
        json["segments"].as_u64().is_some_and(|n| n > 0),
        "the count is on the page: {json}"
    );
    assert!(
        json["reading"].is_null(),
        "a text sefer has no OCR progress: {json}"
    );
    assert_eq!(json["paged"], false);
    assert!(
        json.get("shelves").is_some_and(serde_json::Value::is_array),
        "where it stands is on the page: {json}"
    );

    let said = crate::commands::shelf::book_details(shared.clone(), "no/such/sefer".to_string())
        .refused("an unknown sefer has no page");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));

    let none = app(no_shelf(Some("no seforim yet")));
    let said = crate::commands::shelf::book_details(none.state::<Shared>().clone(), slug)
        .refused("no shelf has no book page");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoShelf));
}

#[test]
fn book_note_is_kept_in_the_personal_layer_and_comes_back_with_the_page() {
    use tauri::Manager;

    let (built, personal) = fixture_app("book-note", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();

    let before = crate::commands::shelf::book_details(shared.clone(), slug.clone())
        .expect("the page answers before a note");
    let before = serde_json::to_value(&before).expect("the page serializes");
    assert_eq!(before["note"], "");

    let after = crate::commands::shelf::book_note(
        shared.clone(),
        slug.clone(),
        "  look at the first Tosfos  ".to_string(),
    )
    .expect("the note is kept and the page comes back");
    let after = serde_json::to_value(&after).expect("the page serializes");
    assert_eq!(after["note"], "look at the first Tosfos");

    let kept = std::fs::read_to_string(personal.join("book-notes.json"))
        .expect("the note is written in the personal layer");
    assert!(kept.contains("bavli/berakhot"), "{kept}");
    assert!(kept.contains("look at the first Tosfos"), "{kept}");

    let said = crate::commands::shelf::book_note(
        shared.clone(),
        "no/such/sefer".to_string(),
        "nowhere".to_string(),
    )
    .refused("an unknown sefer cannot be given a note");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));

    // The file is the reader's layer; reopening the real personal directory
    // sees the same note, not a session copy.
    let rebuilt = app(fixture_state(&personal, false));
    let reread = crate::commands::shelf::book_details(rebuilt.state::<Shared>().clone(), slug)
        .expect("the page answers from the reopened shelf");
    let reread = serde_json::to_value(&reread).expect("the page serializes");
    assert_eq!(reread["note"], "look at the first Tosfos");
}

#[test]
fn a_declared_start_page_is_kept_over_the_last_position_and_can_be_cleared() {
    use tauri::Manager;

    let (built, personal) = fixture_app("start-page", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();
    let start: girsa_corpus::segment::SegmentId =
        "girsa:bavli/berakhot/2a:1#1".parse().expect("a segment id");
    let last: girsa_corpus::segment::SegmentId =
        "girsa:bavli/berakhot/2a:2#2".parse().expect("a segment id");

    assert_eq!(
        crate::commands::panes::start_page(shared.clone(), slug.clone())
            .expect("no declared start is not a refusal"),
        None
    );
    assert_eq!(
        crate::commands::panes::set_start_page(shared.clone(), slug.clone(), Some(start.clone()))
            .expect("the start page is kept"),
        Some(start.clone())
    );
    assert_eq!(
        crate::commands::panes::start_page(shared.clone(), slug.clone()).expect("the start page"),
        Some(start.clone())
    );
    let kept = std::fs::read_to_string(personal.join("starts.json")).expect("starts.json");
    assert!(kept.contains("bavli/berakhot"), "{kept}");

    // A fresh window reads what the first one saved and opens at it, even when
    // the session remembers a later line.
    let again = app(fixture_state(&personal, false));
    let shared = again.state::<Shared>().clone();
    assert_eq!(
        crate::commands::panes::start_page(shared.clone(), slug.clone())
            .expect("the declared start survived the restart"),
        Some(start.clone())
    );
    {
        let mut state = shared.lock().expect("unpoisoned");
        state.session.remember(last.clone());
    }
    let pane = crate::commands::panes::open_tab(shared.clone(), slug.clone(), None)
        .expect("opening a tab");
    {
        let state = shared.lock().expect("unpoisoned");
        assert_eq!(
            state
                .session
                .workspace
                .pane(pane)
                .and_then(|pane| pane.at.clone()),
            Some(start.clone()),
            "the declared start did not win over the last position"
        );
    }
    crate::commands::panes::close_pane(shared.clone(), pane).expect("closing the pane");
    assert_eq!(
        crate::commands::panes::set_start_page(shared.clone(), slug.clone(), None)
            .expect("clearing the declared start"),
        None
    );
    let pane = crate::commands::panes::open_tab(shared.clone(), slug.clone(), None)
        .expect("opening a tab again");
    {
        let state = shared.lock().expect("unpoisoned");
        assert_eq!(
            state
                .session
                .workspace
                .pane(pane)
                .and_then(|pane| pane.at.clone()),
            Some(last),
            "with nothing declared, the last position opens"
        );
    }

    let foreign: girsa_corpus::segment::SegmentId =
        "girsa:bavli/shabbat/2a:1#1".parse().expect("a segment id");
    let said = crate::commands::panes::set_start_page(shared.clone(), slug, Some(foreign))
        .refused("another sefer's place is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
    let said =
        crate::commands::panes::set_start_page(shared.clone(), "no/such/sefer".to_string(), None)
            .refused("an unknown sefer is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));
    let said = crate::commands::panes::start_page(shared, "no/such/sefer".to_string())
        .refused("an unknown sefer has no start page");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));
}

#[test]
fn a_pinned_mefaresh_is_kept_in_the_personal_layer_and_comes_first() {
    use tauri::Manager;

    let (built, personal) = fixture_app("pin-mefaresh", false);
    let shared = built.state::<Shared>().clone();
    let at = "girsa:bavli/berakhot/2a:1#1".to_string();
    let work = "bavli/tosafot-on-berakhot";

    assert_eq!(
        crate::commands::links::pin_mefaresh(shared.clone(), at.clone(), Some(work.to_string()))
            .expect("the pin is kept"),
        Some(work.to_string())
    );
    let kept = std::fs::read_to_string(personal.join("pinned.json")).expect("pinned.json");
    assert!(kept.contains("bavli/berakhot"), "{kept}");
    assert!(kept.contains(work), "{kept}");

    let listed = crate::commands::links::links(shared.clone(), at.clone(), None, None, None)
        .expect("the links come back");
    assert_eq!(listed.pinned.as_deref(), Some(work));
    assert_eq!(
        listed.links.first().map(|link| link.work.as_str()),
        Some(work),
        "the pinned commentary did not come first"
    );

    // A fresh window reads what the first one saved.
    let again = app(fixture_state(&personal, false));
    let shared = again.state::<Shared>().clone();
    let listed = crate::commands::links::links(shared.clone(), at.clone(), None, None, None)
        .expect("the links come back after a restart");
    assert_eq!(listed.pinned.as_deref(), Some(work));
    assert_eq!(
        listed.links.first().map(|link| link.work.as_str()),
        Some(work)
    );

    assert_eq!(
        crate::commands::links::pin_mefaresh(shared.clone(), at.clone(), None)
            .expect("the pin is cleared"),
        None
    );
    let listed = crate::commands::links::links(shared.clone(), at, None, None, None)
        .expect("the links come back after clearing");
    assert_eq!(listed.pinned, None);

    let said = crate::commands::links::pin_mefaresh(
        shared.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
        Some("no/such/commentary".to_string()),
    )
    .refused("an unknown commentary is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
    let said = crate::commands::links::pin_mefaresh(
        shared,
        "girsa:bavli/berakhot/2a:1#999".to_string(),
        Some(work.to_string()),
    )
    .refused("a line not in the sefer is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn a_book_font_is_kept_per_sefer_and_comes_back_on_its_page() {
    use tauri::Manager;

    let (built, personal) = fixture_app("book-font", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot";

    let before = crate::commands::shelf::book_details(shared.clone(), slug.to_string())
        .expect("the book page opens");
    assert_eq!(before.font, None);
    assert!(!before.fonts.is_empty());

    let after = crate::commands::shelf::set_book_font(
        shared.clone(),
        slug.to_string(),
        Some("David CLM".to_string()),
    )
    .expect("the font is kept");
    assert_eq!(after.font.as_deref(), Some("David CLM"));
    let kept = std::fs::read_to_string(personal.join("book-fonts.json")).expect("book-fonts.json");
    assert!(kept.contains(slug), "{kept}");
    assert!(kept.contains("David CLM"), "{kept}");

    // A fresh window reads the personal layer, and the opening state carries
    // the map so the panes can use it without a second question.
    let again = app(fixture_state(&personal, false));
    let shared = again.state::<Shared>().clone();
    let opening = crate::state(shared.clone()).expect("the opening state");
    assert_eq!(
        opening.book_fonts.get(slug).map(String::as_str),
        Some("David CLM")
    );
    let page = crate::commands::shelf::book_details(shared.clone(), slug.to_string())
        .expect("the page opens after a restart");
    assert_eq!(page.font.as_deref(), Some("David CLM"));

    let cleared = crate::commands::shelf::set_book_font(shared.clone(), slug.to_string(), None)
        .expect("the font is cleared");
    assert_eq!(cleared.font, None);

    let said = crate::commands::shelf::set_book_font(
        shared,
        "no/such/sefer".to_string(),
        Some("David CLM".to_string()),
    )
    .refused("an unknown sefer is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));
}

#[test]
fn a_report_is_saved_with_its_version_and_a_print_range_comes_back() {
    use tauri::Manager;

    let (built, personal) = fixture_app("report", false);
    let shared = built.state::<Shared>().clone();

    let saved = crate::commands::report::save_report(
        shared.clone(),
        "Sefer: ברכות\nPlace: 2a:1".to_string(),
    )
    .expect("a report is saved");
    let json = serde_json::to_value(&saved).expect("saved report serializes");
    let path = json
        .get("path")
        .and_then(serde_json::Value::as_str)
        .expect("the report names its path");
    assert!(path.starts_with(&personal.join("reports").display().to_string()));
    let body = std::fs::read_to_string(path).expect("the report is readable");
    assert!(
        body.starts_with(&format!("Girsa {}\n", env!("CARGO_PKG_VERSION"))),
        "{body}"
    );
    assert!(body.contains("Sefer: ברכות"), "{body}");

    let said = crate::commands::report::save_report(shared.clone(), "   ".to_string())
        .refused("an empty report is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::ReadOnly));

    let sheet = crate::commands::reading::sefer_sheet_range(
        shared.clone(),
        "girsa:bavli/berakhot/2a:1#1".to_string(),
        "girsa:bavli/berakhot/2a:2#2".to_string(),
    )
    .expect("a range of lines comes back as a sheet");
    let json = serde_json::to_value(&sheet).expect("the range sheet serializes");
    assert!(
        json.get("lines")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|lines| lines.len() >= 2),
        "the range sheet has no lines: {json}"
    );
    let said = crate::commands::reading::sefer_sheet_range(
        shared,
        "girsa:bavli/berakhot/2a:1#1".to_string(),
        "girsa:no/such/sefer/1#1".to_string(),
    )
    .refused("a range across two seforim is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn a_date_converts_both_ways_and_an_impossible_one_is_refused() {
    let answer = crate::commands::luach::convert_date("hebrew".to_string(), 5785, 7, 1)
        .expect("Rosh Hashanah converts");
    let json = serde_json::to_value(&answer).expect("date answer serializes");
    assert_eq!(
        json.pointer("/civil/year")
            .and_then(serde_json::Value::as_i64),
        Some(2024)
    );
    assert_eq!(
        json.pointer("/civil/month")
            .and_then(serde_json::Value::as_u64),
        Some(10)
    );
    assert_eq!(
        json.pointer("/civil/day")
            .and_then(serde_json::Value::as_u64),
        Some(3)
    );
    assert!(
        json.get("hebrew_said")
            .and_then(serde_json::Value::as_str)
            .is_some(),
        "the Hebrew date is said: {json}"
    );

    let said = crate::commands::luach::convert_date("civil".to_string(), 2023, 2, 29)
        .refused("29 February in a common year is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
    let said = crate::commands::luach::convert_date("lunar".to_string(), 2024, 1, 1)
        .refused("an invented date kind is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
}

#[test]
fn a_book_look_is_kept_per_sefer_and_falls_back_when_cleared() {
    use tauri::Manager;

    let (built, personal) = fixture_app("book-look", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot";

    let before = crate::commands::shelf::book_details(shared.clone(), slug.to_string())
        .expect("the book page opens");
    assert_eq!(before.look, None);

    let after = crate::commands::shelf::set_book_look(
        shared.clone(),
        slug.to_string(),
        Some("sepia".to_string()),
        Some(42),
    )
    .expect("the look is kept");
    let look = after.look.expect("the page carries its look");
    assert_eq!(look.paper.as_deref(), Some("sepia"));
    assert_eq!(look.column_ch, Some(42));
    let kept = std::fs::read_to_string(personal.join("book-looks.json")).expect("book-looks.json");
    assert!(kept.contains(slug), "{kept}");
    assert!(kept.contains("sepia"), "{kept}");

    let again = app(fixture_state(&personal, false));
    let shared = again.state::<Shared>().clone();
    let opening = crate::state(shared.clone()).expect("the opening state");
    assert_eq!(
        opening
            .book_looks
            .get(slug)
            .and_then(|l| l.paper.as_deref()),
        Some("sepia")
    );
    let page = crate::commands::shelf::book_details(shared.clone(), slug.to_string())
        .expect("the page opens after a restart");
    assert_eq!(page.look.and_then(|l| l.column_ch), Some(42));

    let cleared =
        crate::commands::shelf::set_book_look(shared.clone(), slug.to_string(), None, Some(0))
            .expect("the look is cleared");
    assert_eq!(cleared.look, None);

    let said = crate::commands::shelf::set_book_look(
        shared.clone(),
        slug.to_string(),
        Some("paper".to_string()),
        None,
    )
    .refused("an unknown paper is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSuch));
    let said = crate::commands::shelf::set_book_look(
        shared,
        "no/such/sefer".to_string(),
        Some("night".to_string()),
        None,
    )
    .refused("an unknown sefer is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoSefer));
}

#[test]
fn page_proof_levels_are_refused_for_a_non_scan_and_a_bad_page() {
    use tauri::Manager;

    let (built, _) = fixture_app("proof", false);
    let shared = built.state::<Shared>().clone();
    let slug = "bavli/berakhot".to_string();

    let said = crate::commands::proof::proof_page(shared.clone(), slug.clone(), 1)
        .refused("a text work has no scan page to proof");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoPage));
    let said = crate::commands::proof::set_proof_level(shared.clone(), slug.clone(), 1, 1)
        .refused("a text work cannot be given a proof level");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoPage));
    let said = crate::commands::proof::set_proof_level(shared, slug, 1, 3)
        .refused("a fourth proof state is refused");
    assert_eq!(refusal(&said), Some(girsa_app::trouble::Code::NoPage));
}
