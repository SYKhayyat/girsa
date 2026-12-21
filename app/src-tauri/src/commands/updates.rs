//! Whether there is a newer Girsa, and the releases page.
//!
//! Moved out of `lib.rs` whole (#68): the banner that introduced it there is this
//! file's title, and the text under it is unchanged. Nothing here decides
//! anything — see the note at the top of `lib.rs` for why that rule is not
//! negotiable.

use std::sync::Arc;

use crate::{Shared, State};

#[tauri::command(async)]
pub(crate) fn check_for_update(
    shared: tauri::State<'_, Shared>,
) -> Result<girsa_app::newer::Newer, String> {
    // The function comes out of the state, not a URL out of the window: the
    // release endpoint is compiled in, and the only thing a test changes is
    // which function answers it — see `State::check_release`.
    let check = {
        let state = shared.lock().map_err(|_| State::poisoned())?;
        Arc::clone(&state.check_release)
    };
    check(env!("CARGO_PKG_VERSION"))
        .map_err(|e| girsa_app::trouble::refuse(girsa_app::trouble::Code::Offline, e.to_string()))
}

/// Open the releases page on the machine's own browser.
///
/// No argument, on purpose: [`girsa_app::newer::open_releases`] opens one
/// address, compiled in. A command that opened whatever URL it was handed is a
/// command that opens whatever a bug hands it.
#[tauri::command(async)]
pub(crate) fn open_releases() -> Result<(), String> {
    girsa_app::newer::open_releases()
        .map_err(|e| girsa_app::trouble::refuse(girsa_app::trouble::Code::Offline, e.to_string()))
}
