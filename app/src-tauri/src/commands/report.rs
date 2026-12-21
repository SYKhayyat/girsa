//! A reader's report about a page, saved where they can send it (G11, I4).

use serde::Serialize;

use crate::{Shared, State};

/// What saving a report returns: where it went and the version written at its
/// head, so the window can say both without asking twice.
#[derive(Serialize)]
pub(crate) struct SavedReport {
    path: String,
    version: String,
}

#[tauri::command(async)]
pub(crate) fn save_report(
    shared: tauri::State<'_, Shared>,
    content: String,
) -> Result<SavedReport, String> {
    let personal = {
        let state = shared.lock().map_err(|_| State::poisoned())?;
        state.personal.clone()
    };
    let version = env!("CARGO_PKG_VERSION").to_string();
    let path = girsa_app::report::save(&personal, &version, &content).map_err(|e| {
        girsa_app::trouble::refuse(girsa_app::trouble::Code::ReadOnly, e.to_string())
    })?;
    Ok(SavedReport {
        path: path.display().to_string(),
        version,
    })
}
