//! Panes and tabs — what is open, and how the window is arranged.
//!
//! Moved out of `lib.rs` whole (#68): the banner that introduced it there is this
//! file's title, and the text under it is unchanged. Nothing here decides
//! anything — see the note at the top of `lib.rs` for why that rule is not
//! negotiable.

use girsa_app::workspace::{Axis, PaneId};
use girsa_corpus::segment::SegmentId;
use serde::Serialize;

use crate::{Shared, State};

#[tauri::command(async)]
pub(crate) fn open_tab(
    shared: tauri::State<'_, Shared>,
    slug: String,
    again: Option<bool>,
) -> Result<PaneId, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    // A sefer reopens at its declared start page (C12) if it has one, and
    // otherwise where it was left (BUILDER.md W9, per-sefer position memory).
    let at = girsa_app::starts::opening_at(
        &state.starts,
        state.session.where_i_was(&slug).cloned(),
        &slug,
    );
    // **Go to it if it is open**, rather than opening a second tab on one sefer
    // — `Workspace::open`, and the reason is in its doc comment. `again` is the
    // reader having asked for the other thing in so many words: see
    // `Workspace::open_again`.
    //
    // And where a tab is made, it opens with the mefarshim kept for the shelf
    // the sefer stands on (#44). Whether it does, and with which, is
    // `girsa_app::gedolah::open`'s to say.
    let State {
        shelf,
        session,
        kept,
        ..
    } = &mut *state;
    let shelf = match shelf.as_ref() {
        Some(shelf) => Some(shelf.read().map_err(|_| State::poisoned())?),
        None => None,
    };
    let pane = girsa_app::gedolah::open(
        &mut session.workspace,
        shelf.as_deref(),
        kept,
        &slug,
        at,
        again.unwrap_or(false),
    );
    drop(shelf);
    state.save();
    Ok(pane)
}

/// The declared start page for a sefer, if the reader has set one (C12).
#[tauri::command(async)]
pub(crate) fn start_page(
    shared: tauri::State<'_, Shared>,
    slug: String,
) -> Result<Option<SegmentId>, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let held = state.shelf_handle()?;
    let shelf = held.read().map_err(|_| State::poisoned())?;
    girsa_app::starts::start_of(&state.starts, &shelf, &slug).map_err(|e| e.to_string())
}

/// Set or clear a sefer's declared start page (C12). `None` returns it to the
/// last position the session remembers.
#[tauri::command(async)]
pub(crate) fn set_start_page(
    shared: tauri::State<'_, Shared>,
    slug: String,
    at: Option<SegmentId>,
) -> Result<Option<SegmentId>, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let personal = state.personal.clone();
    let held = state.shelf_handle()?;
    let shelf = held.read().map_err(|_| State::poisoned())?;
    girsa_app::starts::set_start(&shelf, &mut state.starts, &personal, &slug, at)
        .map_err(|e| e.to_string())
}

/// Keep the mefarshim open beside the sefer being read, for one of the shelves
/// it stands on (#44).
///
/// Which columns are mefarshim, whose they are, what is kept from a tab that
/// was already opened this way, and every refusal — nothing to keep, a shelf
/// this sefer is not on, a layer that will not take the write — are
/// `girsa_app::gedolah::keep`'s. The window reads the result off `state`.
#[tauri::command(async)]
pub(crate) fn keep_mefarshim(
    shared: tauri::State<'_, Shared>,
    shelf: String,
) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let trouble = state.trouble();
    let State {
        shelf: held,
        session,
        kept,
        ..
    } = &mut *state;
    let held = held
        .as_ref()
        .ok_or(trouble)?
        .read()
        .map_err(|_| State::poisoned())?;
    girsa_app::gedolah::keep(&mut session.workspace, &held, kept, &shelf)?;
    drop(held);
    state.save();
    Ok(())
}

/// Stop keeping any mefarshim for a shelf. Answers whether it had any.
///
/// The columns that are open stay open: see `girsa_app::gedolah::forget`.
#[tauri::command(async)]
pub(crate) fn forget_mefarshim(
    shared: tauri::State<'_, Shared>,
    shelf: String,
) -> Result<bool, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let State {
        personal,
        session,
        kept,
        ..
    } = &mut *state;
    let had = girsa_app::gedolah::forget(&mut session.workspace, personal, kept, &shelf)?;
    state.save();
    Ok(had)
}

/// One sefer that is open, for the switcher.
///
/// **Both names, and the window chooses.** This row used to answer with one
/// `title`, picked here by `Language::title_of` — which made it the one row in
/// the tree that decided for itself which of a sefer's two names to print, and
/// `the_rules_this_repository_wrote_down` said so the day this command moved out
/// of `lib.rs` (it had been whitelisted there, per file, which is the cost of a
/// whitelist). `Card` and `mefarshim::Choice` carry both names for this reason:
/// `names.ts` is the one place in the window allowed to make the choice, and a
/// switcher row is in the window.
#[derive(Serialize)]
pub(crate) struct OpenSefer {
    slug: String,
    /// The sefer's own two names, or both empty when the shelf does not have it —
    /// then the window prints the slug, which is what it already knows.
    he_title: String,
    en_title: String,
    /// Whether it is the one being read right now.
    here: bool,
}

/// Every sefer that is open, most recently read first.
///
/// The open set is not the tab strip — see `girsa_app::workspace::Workspace`.
/// A tab holding a Gemara, its Rashi and its Tosafos is one entry in the strip
/// and three seforim that are open, and the strip cannot say so.
#[tauri::command(async)]
pub(crate) fn open_set(shared: tauri::State<'_, Shared>) -> Result<Vec<OpenSefer>, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let here = state
        .session
        .workspace
        .active_tab()
        .and_then(|tab| tab.pane(tab.focused))
        .map(|pane| pane.slug.clone());
    let shelf = state.shelf().ok();
    Ok(state
        .session
        .workspace
        .open_set()
        .into_iter()
        .map(|slug| {
            let named = shelf.as_ref().and_then(|s| s.work(&slug));
            OpenSefer {
                he_title: named.map(|w| w.he_title.to_string()).unwrap_or_default(),
                en_title: named.map(|w| w.en_title.to_string()).unwrap_or_default(),
                here: here.as_deref() == Some(slug.as_str()),
                slug,
            }
        })
        .collect())
}

#[tauri::command(async)]
pub(crate) fn split(
    shared: tauri::State<'_, Shared>,
    pane: PaneId,
    axis: String,
    slug: String,
    follow: bool,
) -> Result<Option<PaneId>, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let axis = if axis == "horizontal" {
        Axis::Horizontal
    } else {
        Axis::Vertical
    };
    let new = state.session.workspace.split(pane, axis, slug, follow);
    state.save();
    Ok(new)
}

/// Move a pane into another tab (A12).
///
/// > *"make me be able to move from tab into another tab."*
///
/// `into` is a tab by index; `null` is a tab of its own. Answers whether
/// anything moved, so the window can tell *there was nowhere to go* from *it
/// went* — see `girsa_app::workspace::Workspace::move_pane`, which holds the
/// two refusals.
#[tauri::command(async)]
pub(crate) fn move_pane(
    shared: tauri::State<'_, Shared>,
    pane: PaneId,
    into: Option<usize>,
) -> Result<bool, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let moved = state.session.workspace.move_pane(pane, into);
    state.save();
    Ok(moved)
}

#[tauri::command(async)]
pub(crate) fn close_pane(shared: tauri::State<'_, Shared>, pane: PaneId) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.workspace.close(pane);
    state.save();
    Ok(())
}

/// Close a whole tab, from the tab strip, without opening it first (W40).
#[tauri::command(async)]
pub(crate) fn close_tab(shared: tauri::State<'_, Shared>, index: usize) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.workspace.close_tab(index);
    state.save();
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn focus(shared: tauri::State<'_, Shared>, pane: PaneId) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.workspace.focus(pane);
    state.save();
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn set_follows(
    shared: tauri::State<'_, Shared>,
    pane: PaneId,
    leader: Option<PaneId>,
) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.workspace.set_follows(pane, leader);
    state.save();
    Ok(())
}

#[tauri::command(async)]
pub(crate) fn set_ratio(
    shared: tauri::State<'_, Shared>,
    split: usize,
    ratio: u16,
) -> Result<(), String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.workspace.set_ratio(split, ratio);
    state.save();
    Ok(())
}

/// Turn the split this pane stands in, side by side to stacked and back.
///
/// > *"Tabs should be splittable in any way and movable, like we want in
/// > ksav."*
///
/// Answers whether there was a split to turn, so the window can leave the
/// control off a pane standing alone rather than offering a gesture that does
/// nothing. See [`girsa_app::workspace::Workspace::turn_split`].
#[tauri::command(async)]
pub(crate) fn turn_split(shared: tauri::State<'_, Shared>, split: usize) -> Result<bool, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let turned = state.session.workspace.turn_split(split).is_some();
    state.save();
    Ok(turned)
}

/// Swap the two halves of the split this pane stands in.
#[tauri::command(async)]
pub(crate) fn swap_split(shared: tauri::State<'_, Shared>, split: usize) -> Result<bool, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let swapped = state.session.workspace.swap_split(split);
    state.save();
    Ok(swapped)
}

/// Move a tab along the strip — the drag half of *movable*.
#[tauri::command(async)]
pub(crate) fn move_tab(
    shared: tauri::State<'_, Shared>,
    from: usize,
    to: usize,
) -> Result<bool, String> {
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    let moved = state.session.workspace.move_tab(from, to);
    state.save();
    Ok(moved)
}

#[tauri::command(async)]
pub(crate) fn set_pointing(
    shared: tauri::State<'_, Shared>,
    pointing: String,
) -> Result<(), String> {
    let Some(pointing) = girsa_app::session::Pointing::named(&pointing) else {
        // Refused by name rather than defaulted. A window that sent a spelling
        // this project does not write has a wiring bug, and silently drawing
        // the sefer with everything on is how it would never be found —
        // `girsa_search::chips::choose` says the same thing at more length.
        return Err(girsa_app::trouble::refuse(
            girsa_app::trouble::Code::NoSuch,
            format!("no such pointing: {pointing}"),
        ));
    };
    let mut state = shared.lock().map_err(|_| State::poisoned())?;
    state.session.pointing = pointing;
    state.save();
    Ok(())
}
