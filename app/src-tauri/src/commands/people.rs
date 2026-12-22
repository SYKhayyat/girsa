//! The people behind the seforim — the commentator register (#46).
//!
//! Nothing here groups or dates anybody: `girsa_corpus::commentator` builds the
//! register from the catalogue, and `girsa_app::view::CommentatorsView` turns it
//! into the rows the timeline panel draws. This adapter only lends the command
//! the shelf and hands back the answer.

use girsa_app::view::CommentatorsView;

use crate::{Shared, State};

/// Every commentator the catalogue names, in chronological order with the
/// undated last, and the counts of what the register cannot place.
#[tauri::command(async)]
pub(crate) fn commentators(
    shared: tauri::State<'_, Shared>,
    typed: Option<String>,
) -> Result<CommentatorsView, String> {
    let state = shared.lock().map_err(|_| State::poisoned())?;
    let shelf = state.shelf()?;
    let view = CommentatorsView::of(&shelf);
    Ok(match typed {
        // Folded in Rust by the same normalizer every other search uses.
        Some(typed) if !typed.trim().is_empty() => view.matching(&typed),
        _ => view,
    })
}
