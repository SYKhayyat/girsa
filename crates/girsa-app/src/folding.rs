//! One folding rule for a typed filter against titles and names.
//!
//! The index's [`girsa_hebrew::normalize`] removes nikud and te'amim and folds
//! final letters, but keeps geresh and gershayim (as their canonical ASCII
//! marks): a search for `רש"י` and a search for `רש״י` agree, while `רשי` is a
//! different word in a sefer. A title filter is typed by a person looking at a
//! list, not written into a sefer, so the punctuation they did not bother to
//! type should not hide the row they meant — `רשי` finds `רש״י` here.
//!
//! It is one function rather than a `.replace` in each panel so the shelf map,
//! the commentator list and the table of contents cannot disagree.

/// Fold a title or name for a typed filter, dropping geresh and gershayim.
#[must_use]
pub fn for_filter(text: &str) -> String {
    girsa_hebrew::normalize(text).replace(['"', '\''], "")
}
