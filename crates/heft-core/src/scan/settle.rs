//! What is put right once the walk is over: the owner of hard-linked files,
//! and (NTFS) the sizes of files that are being written.

use super::Ctx;
use super::links::Dup;
use crate::tree::{F_REMOVED, F_SHARED, K_HOLE, Tree};
use parking_lot::RwLock;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// Groups of names handled per lock hold, so a reader never waits long.
const GROUPS: usize = 64;
/// A stopped scan still settles its links when that is quick, as on most
/// disks; one with millions of them must not keep the user waiting.
const AFTER_STOP: Duration = Duration::from_millis(250);

/// The names of one file and who gets its size.
struct Plan<'a> {
    names: &'a [Dup],
    /// Nodes still in the tree, the owner first.
    nodes: Vec<u32>,
    size: (u64, u64),
    /// The names were listed with different sizes: some of them are out of date.
    #[cfg_attr(not(windows), allow(dead_code))]
    differ: bool,
    /// Nodes to mark: the names, and the folders that hold some of them but not all.
    mark: Vec<u32>,
}

fn live(t: &Tree, node: u32) -> bool {
    (node as usize) < t.nodes.len() && {
        let n = &t.nodes[node as usize];
        n.kind != K_HOLE && n.flags & F_REMOVED == 0
    }
}

fn plan<'a>(t: &Tree, names: &'a [Dup]) -> Option<Plan<'a>> {
    let mut sizes = Vec::with_capacity(names.len() + 1);
    let first = names[0].first;
    if live(t, first) {
        let n = &t.nodes[first as usize];
        sizes.push((first, (n.size, n.allocated)));
    }
    sizes.extend(names.iter().filter(|d| d.node != first && live(t, d.node)).map(|d| (d.node, (d.size, d.allocated))));
    let size = sizes.iter().map(|s| s.1).max()?;
    let differ = sizes.iter().any(|s| s.1 != size);
    // From the root down to each name.
    let mut chains: Vec<Vec<u32>> = sizes
        .iter()
        .map(|s| {
            let mut c = t.chain(s.0);
            c.reverse();
            c
        })
        .collect();
    // The smallest path owns the size: the same one in every scan.
    chains.sort_by(|a, b| {
        let at = a.iter().zip(b).take_while(|(x, y)| x == y).count();
        match (a.get(at), b.get(at)) {
            (Some(&x), Some(&y)) => t.name_of(&t.nodes[x as usize]).cmp(t.name_of(&t.nodes[y as usize])).then(x.cmp(&y)),
            (x, y) => x.is_some().cmp(&y.is_some()),
        }
    });
    let mut mark = Vec::new();
    if chains.len() > 1 {
        let common = (0..chains[0].len()).take_while(|&i| chains.iter().all(|c| c.get(i) == chains[0].get(i))).count();
        mark = chains.iter().flat_map(|c| &c[common..]).copied().filter(|&n| t.nodes[n as usize].flags & F_SHARED == 0).collect();
    }
    Some(Plan { names, nodes: chains.iter().filter_map(|c| c.last().copied()).collect(), size, differ, mark })
}

/// Give the size of every file with several names to one fixed name and mark
/// what shares data with other places. What a stop leaves undone waits for the
/// next call: until then the size stays at the name that was seen first.
pub(super) fn links(ctx: &Ctx, tree: &RwLock<Tree>) {
    let start = Instant::now();
    let stop = || ctx.cancelled() && start.elapsed() > AFTER_STOP;
    let mut dups = ctx.links.take_dups();
    dups.sort_unstable_by_key(|d| (d.id, d.node));
    let groups: Vec<&[Dup]> = dups.chunk_by(|a, b| a.id == b.id).collect();
    let mut done = 0;
    for batch in groups.chunks(GROUPS) {
        let mut plans: Vec<Plan> = {
            let t = tree.read();
            batch.iter().filter_map(|g| plan(&t, g)).collect()
        };
        #[cfg(windows)]
        for p in plans.iter_mut().filter(|p| p.differ && ctx.local_ntfs()) {
            if stop() {
                break;
            }
            // NTFS updates a directory entry only for the name the file was opened by.
            if let Some(real) = p.nodes.iter().find_map(|&n| real_size(ctx, tree, n)) {
                p.size = real;
            }
        }
        if stop() {
            break;
        }
        let mut t = tree.write();
        for p in &mut plans {
            p.nodes.retain(|&n| live(&t, n));
            let Some(&owner) = p.nodes.first() else { continue };
            for &n in &p.nodes {
                let (size, allocated) = if n == owner { p.size } else { (0, 0) };
                resize(ctx, &mut t, n, size, allocated);
            }
            for &n in &p.mark {
                t.nodes[n as usize].flags |= F_SHARED;
            }
            ctx.links.set_owner(p.names[0].id, ctx.dense_ids(), owner);
        }
        t.generation += 1;
        done += batch.iter().map(|g| g.len()).sum::<usize>();
    }
    dups.drain(..done);
    ctx.links.add_dups(dups);
}

/// Change the size of a file in the tree and in the progress counters.
fn resize(ctx: &Ctx, t: &mut Tree, node: u32, size: u64, allocated: u64) {
    let n = &t.nodes[node as usize];
    // Atomic additions wrap, so a difference below zero works as well.
    let (more, more_allocated) = (size.wrapping_sub(n.size), allocated.wrapping_sub(n.allocated));
    if (more, more_allocated) == (0, 0) {
        return;
    }
    t.resize(node, size, allocated);
    ctx.shared.bytes.fetch_add(more, Ordering::Relaxed);
    ctx.shared.allocated.fetch_add(more_allocated, Ordering::Relaxed);
}

#[cfg(windows)]
pub(super) use open_files::refresh as open_files;
#[cfg(windows)]
use open_files::real_size;

/// NTFS writes the size of a file into its directory entry when the file is
/// closed: a download, a recording or a log that a program keeps open is
/// listed with the size it had before. Those are asked for their real size.
#[cfg(windows)]
mod open_files {
    use super::*;
    use crate::scan::backend;
    use crate::tree::K_FILE;
    use parking_lot::Mutex;
    use std::cmp::Reverse;
    use std::collections::{BinaryHeap, HashSet};
    use std::sync::atomic::AtomicUsize;
    use std::time::SystemTime;

    /// Largest files checked, whatever they are.
    const LARGEST: usize = 1000;
    /// Files checked because they are new and empty or of a kind usually kept open.
    const LIKELY: usize = 2000;
    const RECENT_SECS: u32 = 24 * 3600;
    const THREADS: usize = 4;
    /// The check ends after this long, done or not.
    const BUDGET: Duration = Duration::from_secs(1);
    const KEPT_OPEN: [&str; 17] = [
        "vhd", "vhdx", "avhdx", "vmdk", "vdi", "log", "etl", "edb", "db", "mdf", "ldf", "crdownload", "part", "partial", "mkv", "mp4", "tmp",
    ];

    pub(in crate::scan) fn real_size(ctx: &Ctx, tree: &RwLock<Tree>, node: u32) -> Option<(u64, u64)> {
        let path = {
            let t = tree.read();
            let names = t.chain(node);
            // The last one is the root itself.
            backend::child_path(&ctx.root, names[..names.len() - 1].iter().rev().map(|&n| t.name_of(&t.nodes[n as usize])))?
        };
        backend::real_size(&path)
    }

    fn candidates(tree: &RwLock<Tree>) -> Vec<u32> {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() as u32);
        let mut largest = BinaryHeap::with_capacity(LARGEST + 1);
        let mut likely = Vec::new();
        let chunks = tree.read().nodes.chunk_count();
        for c in 0..chunks {
            let t = tree.read();
            let (base, nodes) = t.nodes.chunk(c);
            for (i, n) in nodes.iter().enumerate() {
                if n.kind != K_FILE || n.flags & F_REMOVED != 0 {
                    continue;
                }
                let id = base + i as u32;
                if n.size == 0 {
                    // A further name of a linked file is 0 on purpose.
                    if n.flags & F_SHARED == 0 && now.saturating_sub(n.mtime) < RECENT_SECS {
                        likely.push((n.mtime, id));
                    }
                } else if n.allocated > 0 {
                    // With nothing on disk it is a cloud placeholder: left alone.
                    if largest.len() < LARGEST || largest.peek().is_some_and(|&Reverse((size, _))| n.size > size) {
                        largest.push(Reverse((n.size, id)));
                        if largest.len() > LARGEST {
                            largest.pop();
                        }
                    }
                    let ext = t.name_of(n).rsplit_once('.').map_or("", |x| x.1);
                    if KEPT_OPEN.iter().any(|k| k.eq_ignore_ascii_case(ext)) {
                        likely.push((n.mtime, id));
                    }
                }
            }
        }
        likely.sort_unstable_by(|a, b| b.cmp(a));
        likely.truncate(LIKELY);
        // The likely ones first, in case the time runs out.
        let mut seen = HashSet::new();
        likely.into_iter().map(|x| x.1).chain(largest.into_iter().map(|r| r.0.1)).filter(|&id| seen.insert(id)).collect()
    }

    pub(in crate::scan) fn refresh(ctx: &Ctx, tree: &RwLock<Tree>) {
        // The MFT has the real sizes already, named streams included.
        if !ctx.local_ntfs() || ctx.shared.mft.load(Ordering::Relaxed) || ctx.cancelled() {
            return;
        }
        let start = Instant::now();
        let ids = candidates(tree);
        let next = AtomicUsize::new(0);
        let found = Mutex::new(Vec::new());
        let work = || {
            while !ctx.cancelled() && start.elapsed() < BUDGET {
                let Some(&node) = ids.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                if let Some(real) = real_size(ctx, tree, node) {
                    found.lock().push((node, real));
                }
            }
        };
        std::thread::scope(|s| {
            for _ in 1..THREADS {
                // Fewer threads only take longer.
                let _ = std::thread::Builder::new().spawn_scoped(s, work);
            }
            work();
        });
        for batch in found.into_inner().chunks(GROUPS) {
            let mut t = tree.write();
            for &(node, (size, allocated)) in batch {
                if live(&t, node) {
                    resize(ctx, &mut t, node, size, allocated);
                }
            }
            t.generation += 1;
        }
    }
}
