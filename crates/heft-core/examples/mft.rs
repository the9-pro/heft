//! Verify the NTFS MFT backend against the directory walker.
//!
//! From an ELEVATED terminal:
//!   cargo run --release -p heft-core --example mft -- C:\
//! Or unelevated, through the UAC helper (this binary is its own helper):
//!   cargo run --release -p heft-core --example mft -- C:\ --uac
//!
//! Scans the volume twice, with the walker and with HEFT_MFT=1, and prints
//! files, directories, size and allocated per top-level folder side by side.
//! Rows that differ are marked with `*`. Expected differences: the metafiles
//! ($MFT, $LogFile, \$Extend...) and "System Volume Information", which the
//! walker cannot see; allocated bytes of named streams (alternate data
//! streams, WOF-compressed system files), reported in the "mft:" line.

use heft_core::fmt::{Unit, format_count, format_size};
use heft_core::{Scan, ScanOptions, elevate, platform};
use std::collections::BTreeMap;
use std::time::Duration;

type Row = (u64, u64, u64, u64);

fn run(root: &str) -> (BTreeMap<String, Row>, Row, f64, &'static str, u64) {
    let scan = Scan::start(root, ScanOptions::default());
    while !scan.is_finished() {
        std::thread::sleep(Duration::from_millis(1));
    }
    let p = scan.progress();
    let tree = scan.tree().read();
    let mut rows = BTreeMap::new();
    for id in tree.children(tree.root()) {
        let n = tree.get(id);
        rows.insert(n.name.to_string(), (n.files, n.dirs, n.size, n.allocated));
    }
    let r = tree.get(tree.root());
    (rows, (r.files, r.dirs, r.size, r.allocated), p.elapsed.as_secs_f64(), scan.backend(), p.errors)
}

fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    if let Some(code) = elevate::helper_main(&args) {
        std::process::exit(code);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = args.iter().find(|a| !a.starts_with("--")).cloned().unwrap_or_else(|| "C:\\".into());
    if args.iter().any(|a| a == "--uac") {
        if let Err(e) = elevate::request() {
            eprintln!("elevation failed: {e}");
            std::process::exit(1);
        }
        println!("helper connected (the MFT is read in the elevated helper and streamed over the pipe)");
    }
    if !elevate::active() {
        eprintln!("Not elevated: the MFT cannot be read. Run from an elevated terminal, or add --uac.");
        std::process::exit(1);
    }
    println!("process elevated: {}", platform::is_elevated());
    // SAFETY: no other thread is running yet.
    unsafe { std::env::set_var("HEFT_MFT_STATS", "1") };
    unsafe { std::env::remove_var("HEFT_MFT") };
    let (walk, walk_total, walk_secs, walk_backend, walk_errors) = run(&root);
    unsafe { std::env::set_var("HEFT_MFT", "1") };
    let (mft, mft_total, mft_secs, mft_backend, _) = run(&root);
    if mft_backend != "NTFS MFT" {
        eprintln!("The MFT backend did not run (not an NTFS volume root, or the volume could not be read).");
        std::process::exit(1);
    }
    println!();
    println!("{:<34} {:>11} {:>11} {:>9} {:>9} {:>16} {:>16} {:>16} {:>16}", "top-level", "files walk", "files mft", "dirs walk", "dirs mft", "size walk", "size mft", "alloc walk", "alloc mft");
    let names: Vec<&String> = walk.keys().chain(mft.keys().filter(|k| !walk.contains_key(*k))).collect();
    let line = |name: &str, w: Row, m: Row| {
        let mark = if w == m { ' ' } else { '*' };
        let name: String = name.chars().take(32).collect();
        println!("{mark} {name:<32} {:>11} {:>11} {:>9} {:>9} {:>16} {:>16} {:>16} {:>16}", w.0, m.0, w.1, m.1, w.2, m.2, w.3, m.3);
    };
    for name in names {
        line(name, walk.get(name).copied().unwrap_or_default(), mft.get(name).copied().unwrap_or_default());
    }
    line("TOTAL", walk_total, mft_total);
    let d = |a: u64, b: u64| b as i128 - a as i128;
    println!();
    println!(
        "difference (mft - walker): files {}, dirs {}, size {} B, allocated {} B",
        d(walk_total.0, mft_total.0),
        d(walk_total.1, mft_total.1),
        d(walk_total.2, mft_total.2),
        d(walk_total.3, mft_total.3)
    );
    println!("walker: {walk_backend}, {walk_secs:.3} s, {walk_errors} unreadable directories");
    let entries = mft_total.0 + mft_total.1;
    println!(
        "mft:    {mft_backend}, {mft_secs:.3} s, {} entries/s, {} ({:.1}x)",
        format_count((entries as f64 / mft_secs.max(1e-9)) as u64),
        format_size(mft_total.3, Unit::Auto),
        walk_secs / mft_secs.max(1e-9)
    );
}
