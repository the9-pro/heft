//! Names as people type them. macOS keeps many names decomposed (a letter and its accent as two
//! characters) while keyboards type composed letters; the tree keeps the bytes of the disk.

use crate::{NodeId, Tree};
use icu_normalizer::ComposingNormalizerBorrowed;
use std::borrow::Cow;

/// `s` with composed letters (Unicode NFC).
pub fn composed(s: &str) -> Cow<'_, str> {
    if s.is_ascii() { Cow::Borrowed(s) } else { ComposingNormalizerBorrowed::new_nfc().normalize(s) }
}

/// Lowercase with composed letters: for searching in names. Fold both sides.
pub fn fold_name(s: &str) -> String {
    let lower = s.to_lowercase();
    match composed(&lower) {
        Cow::Owned(s) => s,
        Cow::Borrowed(_) => lower,
    }
}

/// Are these one name to the file system? Letter case does not count on Windows and macOS, nor on
/// macOS how an accent is stored.
pub fn same_name(a: &str, b: &str) -> bool {
    if cfg!(target_os = "macos") {
        a.eq_ignore_ascii_case(b) || !(a.is_ascii() && b.is_ascii()) && fold_name(a) == fold_name(b)
    } else if cfg!(windows) {
        a.eq_ignore_ascii_case(b) || !(a.is_ascii() && b.is_ascii()) && a.to_lowercase() == b.to_lowercase()
    } else {
        a == b
    }
}

/// The child of `dir` called `name`: the exact name first (a folder can hold names that differ in
/// letter case only), else the only one that is the same name to the file system.
pub fn child_named(t: &Tree, dir: NodeId, name: &str) -> Option<NodeId> {
    let mut loose = t.children_iter(dir).filter(|&c| same_name(t.get(c).name, name));
    let first = loose.next()?;
    let Some(second) = loose.next() else { return Some(first) };
    [first, second].into_iter().chain(loose).find(|&c| t.get(c).name == name)
}
