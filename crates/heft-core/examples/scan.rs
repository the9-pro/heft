//! Benchmark the scanner: `cargo run --release -p heft-core --example scan -- <path>`.
//!
//! Environment: HEFT_THREADS=n worker count; HEFT_CANCEL_MS=n cancel after n
//! ms; HEFT_ERRORS=1 list the directories that could not be read;
//! HEFT_VERIFY=1 open every file and compare its real size with the listing
//! (slow); HEFT_READER=1 take read locks like a UI would and report the waits;
//! HEFT_DUMP=n print directory totals down to depth n; HEFT_VOLUMES=1 list volumes.

use heft_core::fmt::{Unit, format_count, format_size};
use heft_core::{NodeId, NodeKind, Scan, ScanOptions, SortKey, Tree};
use std::time::{Duration, Instant};

fn env(name: &str) -> bool {
    std::env::var_os(name).is_some()
}

fn ms(d: Duration) -> String {
    format!("{:.2} ms", d.as_secs_f64() * 1000.0)
}

fn gb(b: u64) -> String {
    format_size(b, Unit::Auto)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    if env("HEFT_VOLUMES") {
        for v in heft_core::platform::volumes() {
            println!("volume:    {v:?}");
        }
        println!("space:     {:?} (total, free) used {:?}", heft_core::platform::disk_space(path.as_ref()), heft_core::platform::volume_used_bytes(path.as_ref()));
    }
    let threads = std::env::var("HEFT_THREADS").ok().and_then(|s| s.parse().ok());
    #[cfg(windows)]
    {
        let (paged, nonpaged, handles) = kernel_pool();
        println!("kernel:    pool paged {} MB, nonpaged {} MB, system handles {} (before)", paged >> 20, nonpaged >> 20, handles);
    }
    let scan = Scan::start(&path, ScanOptions { threads, ..Default::default() });
    let cancel_at = std::env::var("HEFT_CANCEL_MS").ok().and_then(|s| s.parse::<u64>().ok());
    let reader = env("HEFT_READER");
    let t0 = Instant::now();
    let mut cancelled_at = None;
    let (mut read_max, mut read_total, mut reads) = (Duration::ZERO, Duration::ZERO, 0u32);
    while !scan.is_finished() {
        std::thread::sleep(Duration::from_millis(1));
        if reader {
            // What a frame does: take the read lock, look at the root's rows.
            let t = Instant::now();
            let tree = scan.tree().read();
            let wait = t.elapsed();
            let _ = tree.sorted_children(tree.root(), SortKey::Size, true);
            drop(tree);
            read_max = read_max.max(wait);
            read_total += wait;
            reads += 1;
        }
        if cancelled_at.is_none() && cancel_at.is_some_and(|ms| t0.elapsed().as_millis() as u64 >= ms) {
            scan.cancel();
            cancelled_at = Some(Instant::now());
        }
    }
    if let Some(at) = cancelled_at {
        println!("cancel:    stopped {:.1} ms after cancel()", at.elapsed().as_secs_f64() * 1000.0);
    }
    let p = scan.progress();
    let secs = p.elapsed.as_secs_f64().max(1e-9);
    println!("backend:   {}", scan.backend());
    println!("files:     {}", format_count(p.files));
    println!("dirs:      {}", format_count(p.dirs));
    println!("size:      {} ({} B)", gb(p.bytes), p.bytes);
    println!("allocated: {} ({} B)", gb(p.allocated), p.allocated);
    println!("errors:    {}", p.errors);
    println!("elapsed:   {:.3} s", secs);
    println!("entries/s: {}", format_count(((p.files + p.dirs) as f64 / secs) as u64));
    if let Some(u) = scan.unaccounted_bytes() {
        println!("unaccounted: {} ({} B) in use on the volume but not found", gb(u), u);
    }
    let pr = scan.profile();
    let per = |d: Duration| d.as_secs_f64() / pr.threads as f64;
    println!(
        "profile:   {} threads; per thread: open {:.2} s, close {:.2} s, query {:.2} s ({} calls), parse {:.2} s, lock wait {:.2} s, lock hold {:.2} s, idle {:.2} s",
        pr.threads,
        per(pr.open),
        per(pr.close),
        per(pr.query),
        pr.queries,
        per(pr.parse),
        per(pr.lock_wait),
        per(pr.lock_hold),
        per(pr.idle)
    );
    println!(
        "locks:     {} write locks, longest hold {}, mean {:.1} us; {} steals, {} deferred listings",
        pr.locks,
        ms(pr.lock_hold_max),
        pr.lock_hold.as_secs_f64() * 1e6 / pr.locks.max(1) as f64,
        pr.steals,
        pr.deferred
    );
    println!("hardlinks: {} extra links not counted again, {}", format_count(pr.dup_links), gb(pr.dup_bytes));
    cpu_times();
    if reader {
        println!("reader:    {} read locks, longest wait {}, mean {:.1} us", reads, ms(read_max), read_total.as_secs_f64() * 1e6 / reads.max(1) as f64);
    }
    let tree = scan.tree().read();
    let root = tree.get(tree.root());
    println!("tree:      {} nodes, root files {} size {}", tree.len(), root.files, root.size);
    for id in tree.sorted_children(tree.root(), SortKey::Size, true).into_iter().take(10) {
        let n = tree.get(id);
        println!("  {:>10} {:>10} alloc {:>9} files  {}", gb(n.size), gb(n.allocated), n.files, n.name);
    }
    queries(&tree);
    if env("HEFT_ERRORS") {
        errors(&tree);
    }
    if let Some(d) = std::env::var("HEFT_DUMP").ok().and_then(|s| s.parse().ok()) {
        dump(&tree, tree.root(), d);
    }
    if env("HEFT_VERIFY") {
        verify(&tree);
    }
}

fn walk(tree: &Tree, f: &mut impl FnMut(NodeId)) {
    let mut stack = vec![tree.root()];
    while let Some(id) = stack.pop() {
        f(id);
        stack.extend(tree.children_iter(id));
    }
}

/// Timings of the queries the UI runs.
fn queries(tree: &Tree) {
    let mut widest = (tree.root(), 0u32);
    walk(tree, &mut |id| {
        let n = tree.get(id);
        if n.child_count > widest.1 {
            widest = (id, n.child_count);
        }
    });
    let time = |f: &dyn Fn() -> usize| {
        let t = Instant::now();
        let n = f();
        (t.elapsed(), n)
    };
    let (d, _) = time(&|| tree.sorted_children(tree.root(), SortKey::Size, true).len());
    println!("query:     sorted_children(root, Size) {}", ms(d));
    for key in [SortKey::Size, SortKey::Name] {
        let (d, n) = time(&|| tree.sorted_children(widest.0, key, true).len());
        println!("query:     sorted_children(widest dir, {n} children, {key:?}) {}", ms(d));
    }
    let (d, _) = time(&|| tree.largest_files(200).len());
    println!("query:     largest_files(200) {}", ms(d));
    let (d, n) = time(&|| tree.extension_stats().len());
    println!("query:     extension_stats() {} ({n} extensions)", ms(d));
}

/// Directories that could not be read.
fn errors(tree: &Tree) {
    walk(tree, &mut |id| {
        if tree.get(id).flags.error {
            println!("denied:    {}", tree.path(id).display());
        }
    });
}

/// Compare the sizes the listing gave with what the files say themselves.
fn verify(tree: &Tree) {
    let (mut checked, mut unreadable, mut differ, mut listed, mut real) = (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut worst: Vec<(u64, u64, std::path::PathBuf)> = Vec::new();
    walk(tree, &mut |id| {
        let n = tree.get(id);
        // Size 0 is either an empty file or a hard link counted elsewhere.
        if n.kind != NodeKind::File || n.size == 0 {
            return;
        }
        let path = tree.path(id);
        let Ok(m) = std::fs::metadata(&path) else {
            unreadable += 1;
            return;
        };
        checked += 1;
        listed += n.size;
        real += m.len();
        if m.len() != n.size {
            differ += 1;
            worst.push((m.len().abs_diff(n.size), n.size, path));
        }
    });
    worst.sort_by(|a, b| b.0.cmp(&a.0));
    println!("verify:    {checked} files opened ({unreadable} could not be), {differ} differ; listing {listed} B, real {real} B");
    for (diff, size, path) in worst.iter().take(15) {
        println!("  off by {:>10}  listed {:>10}  {}", gb(*diff), gb(*size), path.display());
    }
}

/// HEFT_DUMP=depth: directories down to that depth with their totals, to diff two runs.
fn dump(tree: &Tree, id: NodeId, depth: u32) {
    let n = tree.get(id);
    println!("dump: {} files {} dirs {} alloc {}", tree.path(id).display(), n.files, n.dirs, n.allocated);
    if depth > 0 {
        for c in tree.sorted_children(id, SortKey::Name, false) {
            if tree.get(c).kind == NodeKind::Dir {
                dump(tree, c, depth - 1);
            }
        }
    }
}

/// CPU time of this process, to tell real work from waiting.
#[cfg(windows)]
fn cpu_times() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn GetProcessTimes(process: *mut std::ffi::c_void, creation: *mut u64, exit: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    }
    let (mut c, mut e, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) };
    println!("cpu:       kernel {:.2} s, user {:.2} s", k as f64 / 1e7, u as f64 / 1e7);
    let (paged, nonpaged, handles) = kernel_pool();
    println!("kernel:    pool paged {} MB, nonpaged {} MB, system handles {}", paged >> 20, nonpaged >> 20, handles);
}

/// System-wide kernel pool sizes in bytes and the handle count (PERFORMANCE_INFORMATION).
#[cfg(windows)]
fn kernel_pool() -> (usize, usize, u32) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn K32GetPerformanceInfo(info: *mut [usize; 13], size: u32) -> i32;
    }
    // cb, CommitTotal, CommitLimit, CommitPeak, PhysicalTotal, PhysicalAvailable, SystemCache,
    // KernelTotal, KernelPaged, KernelNonpaged, PageSize, then three u32 counts.
    let mut info = [0usize; 13];
    info[0] = 104;
    unsafe { K32GetPerformanceInfo(&mut info, 104) };
    (info[8] * info[10], info[9] * info[10], info[11] as u32)
}

#[cfg(not(windows))]
fn cpu_times() {}
