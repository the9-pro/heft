//! The codec round trip, and the helper end to end WITHOUT elevation: the
//! helper is the `mft` example started as a plain child process. Same pipe,
//! same protocol, same listing and merge code; only the extra rights are
//! missing, so "access denied" is simulated by dropping a directory's
//! listing from a finished scan and marking it failed.

use super::client;
use super::proto::Msg;
use crate::scan::privileged::{Lister, root_path};
use crate::scan::{Ctx, Listing, NativePath};
use crate::tree::{F_ERROR, K_DIR};
use crate::{NodeId, Scan, ScanOptions};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;

fn round_trip(m: &Msg) -> Msg {
    let mut buf = Vec::new();
    m.encode(&mut buf);
    let mut scratch = Vec::new();
    let back = Msg::read(&mut buf.as_slice(), &mut scratch).unwrap();
    // Encoding the decoded message gives the same bytes.
    let mut again = Vec::new();
    back.encode(&mut again);
    assert_eq!(buf, again);
    back
}

#[test]
fn codec_round_trip() {
    let mut l = Listing { error: true, ..Default::default() };
    for (name, kind, size, enter) in [
        ("\u{444}\u{430}\u{439}\u{43b}.txt", crate::NodeKind::File, 1u64 << 40, None),
        ("sub", crate::NodeKind::Dir, 0, Some(NativePath::Id(0x0001_0000_0000_1234, 0))),
        ("by path", crate::NodeKind::Dir, 0, Some(NativePath::Path("\\??\\C:\\x\\by path".encode_utf16().collect()))),
        ("junction", crate::NodeKind::Dir, 0, None),
        ("link", crate::NodeKind::Symlink, 0, None),
    ] {
        let off = l.name_start();
        l.names.push_str(name);
        l.push(off, kind, size, size + 4096, 1_700_000_000, name == "junction", enter);
    }
    let Msg::Listing(back) = round_trip(&Msg::Listing(l)) else { panic!("not a listing") };
    assert!(back.error);
    assert_eq!(back.names, "\u{444}\u{430}\u{439}\u{43b}.txtsubby pathjunctionlink");
    let e = &back.entries;
    assert_eq!(e.len(), 5);
    assert_eq!((e[0].size, e[0].allocated, e[0].mtime, e[0].kind), (1 << 40, (1 << 40) + 4096, 1_700_000_000, crate::NodeKind::File));
    assert_eq!((e[1].enter, e[2].enter, e[3].enter, e[3].boundary, e[4].kind), (true, true, false, true, crate::NodeKind::Symlink));
    assert!(matches!(back.subdirs[0], (1, NativePath::Id(0x0001_0000_0000_1234, 0))));
    assert!(matches!(&back.subdirs[1], (2, NativePath::Path(p)) if String::from_utf16_lossy(p) == "\\??\\C:\\x\\by path"));

    let path = || NativePath::Path("\\??\\C:\\Windows".encode_utf16().collect());
    let root: Vec<u16> = "\\??\\C:\\".encode_utf16().collect();
    match round_trip(&Msg::ListDir { session: 7, local_ntfs: true, root: root.clone(), path: path() }) {
        Msg::ListDir { session: 7, local_ntfs: true, root: r, path: NativePath::Path(p) } => {
            assert_eq!((r, p.len()), (root, 14))
        }
        _ => panic!("ListDir"),
    }
    assert!(matches!(round_trip(&Msg::Delete { path: vec![67, 58], to_trash: true }), Msg::Delete { to_trash: true, path } if path == [67, 58]));
    assert!(matches!(round_trip(&Msg::MftScan { volume: "C:".into() }), Msg::MftScan { volume } if volume == "C:"));
    assert!(matches!(round_trip(&Msg::Result { code: 5, message: "denied".into() }), Msg::Result { code: 5, message } if message == "denied"));
    assert!(matches!(round_trip(&Msg::Progress { files: 1, dirs: 2, bytes: 3, allocated: 4 }), Msg::Progress { files: 1, dirs: 2, bytes: 3, allocated: 4 }));
    for m in [Msg::Ping, Msg::Pong, Msg::EndSession { session: 9 }, Msg::End { ok: true }] {
        round_trip(&m);
    }
    // Truncated and unknown frames are rejected, not panicked on.
    assert!(Msg::decode(&[2, 1, 2, 3]).is_none());
    assert!(Msg::decode(&[0x7F]).is_none());
    assert!(Msg::decode(&[]).is_none());
}

/// The example binary doubles as the helper executable.
fn helper_exe() -> PathBuf {
    let deps = std::env::current_exe().unwrap();
    let exe = deps.parent().unwrap().parent().unwrap().join("examples").join("mft.exe");
    assert!(exe.exists(), "build it first: cargo build -p heft-core --example mft ({exe:?})");
    exe
}

fn wait(scan: &Scan) {
    while !scan.is_finished() {
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn find(scan: &Scan, path: &Path) -> NodeId {
    let t = scan.tree().read();
    let mut cur = t.root();
    for part in path.strip_prefix(t.root_path()).unwrap().components() {
        let name = part.as_os_str().to_str().unwrap();
        cur = t.children(cur).into_iter().find(|&c| t.get(c).name == name).unwrap();
    }
    cur
}

/// Make a listed directory look like one that could not be read: its
/// children go away and it carries the error flag.
fn simulate_denied(scan: &Scan, dir: NodeId, keep_partial: bool) {
    let shared = &scan.ctx().shared;
    let mut t = scan.tree().write();
    for (i, child) in t.children(dir).into_iter().enumerate() {
        if keep_partial && i == 0 {
            // A listing that broke off after its first entry.
            continue;
        }
        let n = t.nodes[child.0 as usize];
        shared.files.fetch_sub(n.files as u64, Ordering::Relaxed);
        shared.dirs.fetch_sub(n.dirs as u64 + (n.kind == K_DIR) as u64, Ordering::Relaxed);
        shared.bytes.fetch_sub(n.size, Ordering::Relaxed);
        shared.allocated.fetch_sub(n.allocated, Ordering::Relaxed);
        t.remove(child);
    }
    t.nodes[dir.0 as usize].flags |= F_ERROR;
    shared.errors.fetch_add(1, Ordering::Relaxed);
}

/// (files, dirs, size, allocated) of the root, and the same from Progress.
fn totals(scan: &Scan) -> ((u64, u64, u64, u64), (u64, u64, u64, u64)) {
    let t = scan.tree().read();
    let r = t.get(t.root());
    let p = scan.progress();
    ((r.files, r.dirs, r.size, r.allocated), (p.files, p.dirs, p.bytes, p.allocated))
}

#[test]
fn helper_end_to_end() {
    let root = std::env::temp_dir().join(format!("heft-elevate-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for d in ["open/x", "locked/deep/deeper", "locked/other", "partial/sub"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    for (f, n) in [
        ("top.bin", 100),
        ("open/x/a.bin", 5000),
        ("locked/one.bin", 1000),
        ("locked/deep/two.bin", 20_000),
        ("locked/deep/deeper/three.bin", 7),
        ("locked/other/four.bin", 300_000),
        ("partial/five.bin", 9000),
        ("partial/sub/six.bin", 12),
    ] {
        fs::write(root.join(f), vec![1u8; n]).unwrap();
    }
    // A second name for one.bin inside the "protected" part: counted once.
    fs::hard_link(root.join("locked/one.bin"), root.join("locked/deep/one-again.bin")).unwrap();

    let reference = Scan::start(&root, ScanOptions::default());
    wait(&reference);
    let want = totals(&reference);
    assert_eq!(want.0, want.1);
    assert_eq!((want.0.0, want.0.1, want.0.2), (9, 8, 100 + 5000 + 1000 + 20_000 + 7 + 300_000 + 9000 + 12));

    // Without a helper nothing is privileged (unless the tests themselves run elevated).
    let elevated = crate::platform::is_elevated();
    assert_eq!(super::active(), elevated);
    assert_eq!(super::available(), !elevated);
    // An elevated helper serves only a copy of the app's own executable, and
    // here the helper is the `mft` example: nothing to check when the tests
    // themselves run elevated (GitHub's Windows runners do).
    if elevated {
        let _ = fs::remove_dir_all(&root);
        return;
    }
    super::request_with(&helper_exe(), false).unwrap();
    assert!(super::active() && !super::available());
    client::ping().unwrap();
    // A second request reuses the connected helper.
    super::request_with(Path::new("no such helper.exe"), false).unwrap();

    // ListDir through the pipe gives what the lister gives in-process.
    let ctx = Ctx::detached(root_path(&root), true);
    let (mut local, path) = (Listing::default(), root_path(&root.join("locked")));
    Lister::new(&ctx).list(&path, &ctx, &mut local);
    let remote = client::list_dir(&ctx, &path).unwrap();
    assert!(!remote.error && remote.names == local.names && remote.entries.len() == 3 && remote.subdirs.len() == 2);
    for (a, b) in remote.entries.iter().zip(&local.entries) {
        assert_eq!((a.kind, a.size, a.allocated, a.mtime, a.enter, a.boundary), (b.kind, b.size, b.allocated, b.mtime, b.enter, b.boundary));
    }
    // A directory that does not exist comes back as an error listing.
    assert!(client::list_dir(&ctx, &root_path(&root.join("missing"))).unwrap().error);

    // rescan_denied: two directories "denied", one of them with a partial listing.
    let scan = Scan::start(&root, ScanOptions::default());
    wait(&scan);
    assert_eq!(totals(&scan), want);
    simulate_denied(&scan, find(&scan, &root.join("locked")), false);
    simulate_denied(&scan, find(&scan, &root.join("partial")), true);
    let broken = totals(&scan);
    assert_eq!(broken.0, broken.1);
    assert!(broken.0.2 < want.0.2 && scan.progress().errors == 2);
    let generation = scan.tree().read().generation();
    scan.rescan_denied();
    assert!(!scan.is_finished());
    wait(&scan);
    assert_eq!(totals(&scan), want);
    assert_eq!(scan.progress().errors, 0);
    {
        let t = scan.tree().read();
        assert!(t.is_complete(t.root()) && t.generation() > generation);
        let locked = t.get(find_in(&t, &root.join("locked")));
        assert!(!locked.flags.error && !locked.flags.pending);
        assert_eq!((locked.files, locked.dirs, locked.child_count), (5, 3, 3));
        assert_eq!(t.get(find_in(&t, &root.join("locked/deep/deeper/three.bin"))).size, 7);
        assert_eq!(t.get(find_in(&t, &root.join("partial"))).child_count, 2);
    }
    // Nothing failed: a second pass is a no-op that still finishes.
    scan.rescan_denied();
    wait(&scan);
    assert_eq!(totals(&scan), want);

    // A directory nobody may list (deny ACL): a scan started while the helper
    // is connected hands it to the helper, which, unelevated here, is refused
    // as well. Once the ACL is gone, rescan_denied reads it through the helper.
    let denied = root.join("open/denied");
    fs::create_dir(&denied).unwrap();
    fs::write(denied.join("secret.bin"), [0u8; 10]).unwrap();
    let icacls = |args: &[&str]| std::process::Command::new("icacls").arg(&denied).args(args).output().unwrap().status.success();
    assert!(icacls(&["/deny", "*S-1-1-0:(RD)"]));
    let scan2 = Scan::start(&root, ScanOptions::default());
    wait(&scan2);
    let errors = scan2.progress().errors;
    assert!(icacls(&["/remove:d", "*S-1-1-0"]));
    client::ping().unwrap();
    if !elevated {
        assert_eq!(errors, 1);
        assert!(scan2.tree().read().get(find(&scan2, &denied)).flags.error);
        assert_eq!(totals(&scan2).0.0, want.0.0);
        scan2.rescan_denied();
        wait(&scan2);
        assert_eq!((scan2.progress().errors, totals(&scan2).0.0, totals(&scan2).1.0), (0, want.0.0 + 1, want.0.0 + 1));
        assert_eq!(scan2.tree().read().get(find(&scan2, &denied.join("secret.bin"))).size, 10);
    }

    // Delete through the helper, and the fallback of platform::delete_permanently.
    client::delete(&root.join("open/x/a.bin"), false).unwrap();
    assert!(!root.join("open/x/a.bin").exists());
    assert!(client::delete(&root.join("open/x/a.bin"), false).is_err());
    assert!(crate::platform::delete_permanently(&root.join("never was")).is_err());
    client::delete(&root.join("locked"), false).unwrap();
    assert!(!root.join("locked").exists());
    // To the Recycle Bin from the helper process (leaves a 100-byte file
    // there, so only on request: HEFT_TEST_TRASH=1).
    if std::env::var_os("HEFT_TEST_TRASH").is_some() {
        client::delete(&root.join("top.bin"), true).unwrap();
        assert!(!root.join("top.bin").exists());
    }

    // An MFT request for something that is not a readable volume ends cleanly
    // and leaves the connection usable.
    let mut listings = 0;
    assert!(!client::mft_scan("1:", &|_, _, _, _| {}, &mut |_| listings += 1).unwrap());
    assert_eq!(listings, 0);
    client::ping().unwrap();
    let _ = fs::remove_dir_all(&root);
}

fn find_in(t: &crate::Tree, path: &Path) -> NodeId {
    let mut cur = t.root();
    for part in path.strip_prefix(t.root_path()).unwrap().components() {
        let name = part.as_os_str().to_str().unwrap();
        cur = t.children(cur).into_iter().find(|&c| t.get(c).name == name).unwrap();
    }
    cur
}

/// Throughput of listing through the helper pipe (unelevated helper):
/// every top-level directory of HEFT_BENCH_DIR is marked failed and listed
/// again with `rescan_denied`, the whole subtree going through the pipe.
/// `HEFT_BENCH_DIR=<dir> cargo test --release -p heft-core -- --ignored --nocapture helper_rescan_bench`
#[test]
#[ignore]
fn helper_rescan_bench() {
    let Ok(dir) = std::env::var("HEFT_BENCH_DIR") else { return };
    super::request_with(&helper_exe(), false).unwrap();
    let t = std::time::Instant::now();
    for _ in 0..2000 {
        client::ping().unwrap();
    }
    println!("ping round trip: {:.1} us", t.elapsed().as_secs_f64() * 1e6 / 2000.0);
    let scan = Scan::start(&dir, ScanOptions::default());
    wait(&scan);
    let want = totals(&scan);
    let walk = scan.progress().elapsed;
    let top: Vec<NodeId> = {
        let t = scan.tree().read();
        t.children(t.root()).into_iter().filter(|&c| t.get(c).kind == crate::NodeKind::Dir && !t.get(c).flags.boundary).collect()
    };
    let errors_before = scan.progress().errors;
    for id in top {
        simulate_denied(&scan, id, false);
    }
    let t = std::time::Instant::now();
    scan.rescan_denied();
    wait(&scan);
    let rescan = t.elapsed();
    let got = totals(&scan);
    println!(
        "walk {:.3} s; rescan of everything through the helper {:.3} s; {} files {} dirs; {:.0} entries/s through the pipe; errors {} -> {}",
        walk.as_secs_f64(),
        rescan.as_secs_f64(),
        got.0.0,
        got.0.1,
        (got.0.0 + got.0.1) as f64 / rescan.as_secs_f64(),
        errors_before,
        scan.progress().errors
    );
    // Hard links spanning the two halves may shift sizes; counts must match.
    assert_eq!((got.0.0, got.0.1), (want.0.0, want.0.1));
    println!("size {} -> {}, allocated {} -> {}", want.0.2, got.0.2, want.0.3, got.0.3);
}
