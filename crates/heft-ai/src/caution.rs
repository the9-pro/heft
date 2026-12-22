//! What to warn about before something is removed: folders and files the rule table knows as "keep".

use crate::tools::common::nearest_look;
use crate::{Verdict, kinds};
use heft_core::{NodeId, NodeKind, Tree};

/// The catalog key of the warning for removing `id`, `Some(None)` when it needs none, `None` when
/// nothing about it is known. The nearest recognised folder decides: a cache inside a browser
/// profile is only a cache.
pub fn caution(tree: &Tree, id: NodeId) -> Option<Option<&'static str>> {
    let n = tree.get(id);
    if n.kind != NodeKind::Dir && let Some((_, v, _)) = kinds::special_file(n.name) {
        return Some((v == Verdict::Keep).then_some("remove-warn-system-file"));
    }
    let l = nearest_look(tree, id)?;
    Some((l.verdict == Verdict::Keep).then(|| match l.label {
        s if s.contains(".git") => "remove-warn-git",
        s if s.contains("browser profile") => "remove-warn-browser",
        s if s.contains("Installer") || s.contains("Package Cache") => "remove-warn-installer",
        s if s.contains("WinSxS") => "remove-warn-system",
        _ => "remove-warn-keep",
    }))
}
