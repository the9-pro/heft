//! Read-only queries over the tree: sorting, largest files, extension stats.
//! Whole-tree queries run over the node chunks on several threads.

use crate::tree::{F_REMOVED, K_FILE, Node, Tree};
use crate::{ExtStat, NodeId, SortKey};
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

/// Case-insensitive name order without allocating.
pub fn cmp_names(a: &str, b: &str) -> Ordering {
    // Names in one directory often share a long prefix (WinSxS, caches of
    // hashes): identical bytes compare equal in any case, skip them at once.
    let (x, y) = (a.as_bytes(), b.as_bytes());
    let mut same = 0;
    for (p, q) in x.as_chunks::<8>().0.iter().zip(y.as_chunks::<8>().0) {
        let diff = u64::from_le_bytes(*p) ^ u64::from_le_bytes(*q);
        if diff != 0 {
            same += (diff.trailing_zeros() / 8) as usize;
            break;
        }
        same += 8;
    }
    same += x[same..].iter().zip(&y[same..]).take_while(|(p, q)| p == q).count();
    if x[same..].is_ascii() && y[same..].is_ascii() {
        return x[same..].iter().map(u8::to_ascii_lowercase).cmp(y[same..].iter().map(u8::to_ascii_lowercase));
    }
    while !a.is_char_boundary(same) {
        same -= 1;
    }
    a[same..].chars().flat_map(char::to_lowercase).cmp(b[same..].chars().flat_map(char::to_lowercase))
}

/// The first 8 bytes of the lowercased name, big-endian: sorts like
/// [`cmp_names`] as far as it goes, so most comparisons never touch the names.
fn name_key(name: &str) -> u64 {
    let mut key = [0u8; 8];
    if name.is_ascii() {
        for (k, b) in key.iter_mut().zip(name.bytes()) {
            *k = b.to_ascii_lowercase();
        }
    } else {
        let mut n = 0;
        let mut buf = [0u8; 4];
        'fill: for c in name.chars().flat_map(char::to_lowercase) {
            for &b in c.encode_utf8(&mut buf).as_bytes() {
                if n == 8 {
                    break 'fill;
                }
                key[n] = b;
                n += 1;
            }
        }
    }
    u64::from_be_bytes(key)
}

impl Tree {
    /// Run `f` over every node chunk (id of its first node, nodes) on up to
    /// 8 threads and collect one result per thread.
    fn par_chunks<R: Send>(&self, f: impl Fn(&mut R, u32, &[Node]) + Sync, init: impl Fn() -> R + Sync) -> Vec<R> {
        let count = self.nodes.chunk_count();
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8).min(count.max(1));
        if threads <= 1 {
            let mut r = init();
            for (base, chunk) in self.nodes.chunks() {
                f(&mut r, base, chunk);
            }
            return vec![r];
        }
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            let handles: Vec<_> = (0..threads)
                .map(|_| {
                    s.spawn(|| {
                        let mut r = init();
                        loop {
                            let i = next.fetch_add(1, AtomicOrdering::Relaxed);
                            if i >= count {
                                break r;
                            }
                            let (base, chunk) = self.nodes.chunk(i);
                            f(&mut r, base, chunk);
                        }
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().expect("query thread")).collect()
        })
    }

    /// Children ordered by `key`. Ties break by name ascending.
    pub fn sorted_children(&self, id: NodeId, key: SortKey, descending: bool) -> Vec<NodeId> {
        let nodes = &self.nodes;
        // Sort (value, name prefix, name, id): the comparison reads the names
        // only when value and prefix are both equal, and never the nodes.
        let by_name = key == SortKey::Name;
        let mut keyed: Vec<(u64, u64, &str, u32)> = self
            .children_iter(id)
            .map(|c| {
                let n = &nodes[c.0 as usize];
                let v = match key {
                    SortKey::Size => n.size,
                    SortKey::Allocated => n.allocated,
                    SortKey::Files => n.files as u64,
                    SortKey::Dirs => n.dirs as u64,
                    SortKey::Modified => n.mtime as u64,
                    SortKey::Name => 0,
                };
                let name = self.name_of(n);
                let prefix = name_key(name);
                // Names descend only when the name is the sort key.
                (if descending { !v } else { v }, if by_name && descending { !prefix } else { prefix }, name, c.0)
            })
            .collect();
        keyed.sort_unstable_by(|a, b| {
            (a.0, a.1).cmp(&(b.0, b.1)).then_with(|| {
                let o = cmp_names(a.2, b.2).then(a.3.cmp(&b.3));
                if by_name && descending { o.reverse() } else { o }
            })
        });
        keyed.into_iter().map(|(.., i)| NodeId(i)).collect()
    }

    /// The `n` largest files of the whole tree by logical size, largest first.
    pub fn largest_files(&self, n: usize) -> Vec<NodeId> {
        if n == 0 {
            return Vec::new();
        }
        let heaps = self.par_chunks(
            |heap: &mut BinaryHeap<Reverse<(u64, u32)>>, base, chunk| {
                let mut floor = if heap.len() < n { 0 } else { heap.peek().map_or(0, |r| r.0.0) };
                for (i, node) in chunk.iter().enumerate() {
                    if node.kind != K_FILE || node.size <= floor && heap.len() >= n || node.flags & F_REMOVED != 0 {
                        continue;
                    }
                    if heap.len() >= n {
                        heap.pop();
                    }
                    heap.push(Reverse((node.size, base + i as u32)));
                    if heap.len() >= n {
                        floor = heap.peek().map_or(0, |r| r.0.0);
                    }
                }
            },
            || BinaryHeap::with_capacity(n + 1),
        );
        let mut v: Vec<(u64, u32)> = heaps.into_iter().flatten().map(|r| r.0).collect();
        // Largest first; equal sizes in id order so the result is stable.
        v.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        v.truncate(n);
        v.into_iter().map(|(_, i)| NodeId(i)).collect()
    }

    /// Totals per file extension, largest first.
    pub fn extension_stats(&self) -> Vec<ExtStat> {
        let maps = self.par_chunks(
            |(map, lower): &mut (HashMap<Box<str>, ExtStat>, String), _, chunk| {
                for node in chunk {
                    if node.kind != K_FILE || node.flags & F_REMOVED != 0 {
                        continue;
                    }
                    let name = self.name_of(node);
                    let ext = match name.as_bytes().iter().rposition(|&b| b == b'.') {
                        Some(dot) if dot > 0 => &name[dot + 1..],
                        _ => "",
                    };
                    let key: &str = if ext.bytes().any(|b| b.is_ascii_uppercase() || b >= 0x80) {
                        lower.clear();
                        lower.extend(ext.chars().flat_map(char::to_lowercase));
                        lower
                    } else {
                        ext
                    };
                    let e = match map.get_mut(key) {
                        Some(e) => e,
                        None => map.entry(key.into()).or_insert(ExtStat { ext: key.to_owned(), size: 0, allocated: 0, files: 0 }),
                    };
                    e.size += node.size;
                    e.allocated += node.allocated;
                    e.files += 1;
                }
            },
            || (HashMap::new(), String::new()),
        );
        let mut maps = maps.into_iter().map(|m| m.0);
        let mut total = maps.next().unwrap_or_default();
        for map in maps {
            for (k, v) in map {
                match total.get_mut(&k) {
                    Some(e) => {
                        e.size += v.size;
                        e.allocated += v.allocated;
                        e.files += v.files;
                    }
                    None => {
                        total.insert(k, v);
                    }
                }
            }
        }
        let mut out: Vec<ExtStat> = total.into_values().collect();
        out.sort_unstable_by(|a, b| b.size.cmp(&a.size).then_with(|| a.ext.cmp(&b.ext)));
        out
    }
}
