//! Sums over the flagged paths. Cards may share paths or hold one inside another, so adding up the
//! cards would count the same bytes twice.

use crate::{AiState, Suggestion, Verdict};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// `paths` without repeats and without the ones inside another one.
fn outermost<'a>(paths: impl Iterator<Item = &'a PathBuf>) -> Vec<&'a PathBuf> {
    let mut seen: HashSet<&Path> = HashSet::new();
    let mut out: Vec<&PathBuf> = paths.filter(|p| seen.insert(p)).collect();
    out.retain(|p| !p.ancestors().skip(1).any(|a| seen.contains(a)));
    out
}

/// Bytes of `paths`, a path inside another one counted with it.
pub fn union(paths: &[PathBuf], sizes: &HashMap<PathBuf, u64>) -> u64 {
    outermost(paths.iter()).into_iter().filter_map(|p| sizes.get(p)).sum()
}

impl AiState {
    /// Bytes per verdict, dismissed cards left out: every byte once, under the innermost flagged
    /// path. A path in several cards counts under the most careful of their verdicts.
    pub(crate) fn retotal(&mut self) {
        let mut sums = [0i64; 4];
        let mut of: HashMap<&Path, usize> = HashMap::new();
        for s in self.suggestions.iter().filter(|s| !s.dismissed) {
            let v = s.verdict as usize;
            // Not measured in this tree yet (just restored) or not readable now: the card's own sum.
            if s.paths.iter().any(|p| !self.sizes.contains_key(p)) {
                sums[v] += s.bytes as i64;
                continue;
            }
            for p in &s.paths {
                let e = of.entry(p).or_insert(v);
                *e = v.max(*e);
            }
        }
        for (p, &v) in &of {
            let size = self.sizes[*p] as i64;
            sums[v] += size;
            if let Some(&outer) = p.ancestors().skip(1).find_map(|a| of.get(a)) {
                sums[outer] -= size;
            }
        }
        self.totals = sums.map(|b| b.max(0) as u64);
    }

    /// How many paths the cards `pick` takes come to, and their bytes, shared paths once.
    pub fn picked(&self, pick: impl Fn(&Suggestion) -> bool) -> (usize, u64) {
        let cards: Vec<&Suggestion> = self.suggestions.iter().filter(|s| pick(s)).collect();
        let paths = outermost(cards.iter().flat_map(|s| &s.paths));
        let known: Option<u64> = paths.iter().map(|p| self.sizes.get(*p)).sum();
        (paths.len(), known.unwrap_or_else(|| cards.iter().map(|s| s.bytes).sum()))
    }

    /// Bytes that can be freed per verdict, dismissed suggestions excluded.
    pub fn reclaimable(&self, verdict: Verdict) -> u64 {
        self.totals[verdict as usize]
    }
}
