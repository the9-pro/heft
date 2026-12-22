use crate::fmt::{Unit, format_count, format_date_utc, format_percent, format_size};
use crate::{NodeKind, Scan, ScanOptions, SortKey};
use std::fs;
use std::time::Duration;

#[test]
fn fmt_functions() {
    assert_eq!(format_size(0, Unit::Auto), "0 B");
    assert_eq!(format_size(1536, Unit::Auto), "1.5 KB");
    assert_eq!(format_count(682_904), "682 904");
    assert_eq!(format_percent(758, 1000), "75.8 %");
    assert_eq!(format_percent(1, 0), "0.0 %");
    assert_eq!(format_date_utc(1_700_000_000), "2023-11-14");
    assert_eq!(crate::fmt::format_date(0), "");
    assert_eq!(crate::fmt::format_date(1_700_000_000).len(), 10);
}

#[test]
fn scan_aggregates_and_remove() {
    let root = std::env::temp_dir().join(format!("heft-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("a/b")).unwrap();
    fs::create_dir_all(root.join("c")).unwrap();
    fs::write(root.join("a/one.TXT"), vec![0u8; 1000]).unwrap();
    fs::write(root.join("a/b/two.txt"), vec![0u8; 3000]).unwrap();
    fs::write(root.join("c/three.bin"), vec![0u8; 500]).unwrap();
    fs::write(root.join("four"), vec![0u8; 7]).unwrap();

    let scan = Scan::start(&root, ScanOptions { threads: Some(4), ..Default::default() });
    while !scan.is_finished() {
        std::thread::sleep(Duration::from_millis(2));
    }
    let p = scan.progress();
    assert_eq!((p.files, p.dirs, p.bytes, p.errors), (4, 3, 4507, 0));
    let mut t = scan.tree().write();
    let r = t.root();
    assert!(t.is_complete(r));
    let info = t.get(r);
    assert_eq!((info.size, info.files, info.dirs, info.child_count), (4507, 4, 3, 3));
    assert!(info.allocated >= 4507);

    let kids = t.sorted_children(r, SortKey::Size, true);
    let names: Vec<&str> = kids.iter().map(|&k| t.get(k).name).collect();
    assert_eq!(names, ["a", "c", "four"]);
    let a = kids[0];
    assert_eq!(t.path(a), root.join("a"));
    assert_eq!(t.get(t.largest_files(1)[0]).name, "two.txt");
    let ext = t.extension_stats();
    assert_eq!((ext[0].ext.as_str(), ext[0].files, ext[0].size), ("txt", 2, 4000));

    t.remove(a);
    let info = t.get(r);
    assert_eq!((info.size, info.files, info.dirs, info.child_count), (507, 2, 1, 2));
    assert_eq!(t.get(t.largest_files(1)[0]).name, "three.bin");
    assert!(t.children(r).iter().all(|&c| t.get(c).kind != NodeKind::Dir || t.get(c).name == "c"));
    drop(t);
    let _ = fs::remove_dir_all(&root);
}

/// Snapshot round trip: a scanned tree with a removed subtree comes back with
/// the same totals, names and paths; another version or root is refused.
#[test]
fn snapshot_round_trip() {
    use crate::snapshot;
    let root = std::env::temp_dir().join(format!("heft-snap-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("a/b")).unwrap();
    fs::create_dir_all(root.join("gone/x")).unwrap();
    fs::create_dir_all(root.join("\u{43f}\u{443}\u{441}\u{442}\u{43e}")).unwrap();
    fs::write(root.join("a/one.txt"), vec![0u8; 1000]).unwrap();
    fs::write(root.join("a/b/\u{434}\u{432}\u{430}.txt"), vec![0u8; 3000]).unwrap();
    fs::write(root.join("gone/x/y.bin"), vec![0u8; 900]).unwrap();
    fs::write(root.join("four"), vec![0u8; 7]).unwrap();
    let scan = Scan::start(&root, ScanOptions { threads: Some(2), ..Default::default() });
    while !scan.is_finished() {
        std::thread::sleep(Duration::from_millis(2));
    }
    {
        let mut t = scan.tree().write();
        let gone = t.children(t.root()).into_iter().find(|&c| t.get(c).name == "gone").unwrap();
        t.remove(gone);
    }
    let snaps = root.with_extension("snapshots");
    let file = snapshot::file_in(&snaps, &root);
    let meta = snapshot::save(scan.tree(), 1_700_000_000, 42, &file).unwrap();
    assert_eq!(meta.nodes, 7);
    let (t, m) = snapshot::load(&file, &root).unwrap();
    assert_eq!((m.taken, m.scan_ms, m.nodes, m.errors), (1_700_000_000, 42, 7, 0));
    let old = scan.tree().read();
    let walk = |t: &crate::Tree| {
        let mut out = Vec::new();
        let mut stack = vec![t.root()];
        while let Some(id) = stack.pop() {
            let n = t.get(id);
            out.push((t.path(id), n.size, n.allocated, n.files, n.dirs, n.mtime, n.child_count, n.kind));
            stack.extend(t.children(id));
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    };
    assert_eq!(walk(&t), walk(&old));
    assert!(!walk(&t).iter().any(|x| x.0.starts_with(root.join("gone"))));
    assert!(t.is_complete(t.root()));
    assert!(snapshot::load(&file, &root.join("a")).is_none());
    let mut bytes = fs::read(&file).unwrap();
    bytes[8] = bytes[8].wrapping_add(1);
    fs::write(&file, &bytes).unwrap();
    assert!(snapshot::load(&file, &root).is_none());
    bytes[8] = bytes[8].wrapping_sub(1);
    let last = bytes.len() - 1;
    bytes[last] ^= 0xff;
    fs::write(&file, &bytes).unwrap();
    assert!(snapshot::load(&file, &root).is_none());
    drop(old);
    let _ = fs::remove_dir_all(&snaps);
    let _ = fs::remove_dir_all(&root);
}

/// A listing with `files` files of `size` bytes and `dirs` entered subdirectories.
#[cfg(test)]
fn listing(files: usize, size: u64, dirs: usize) -> crate::scan::Listing {
    let mut l = crate::scan::Listing::default();
    for i in 0..dirs {
        let off = l.name_start();
        l.names.push_str(&format!("dir{i}"));
        l.push(off, NodeKind::Dir, 0, 0, 5, false, Some(crate::scan::test_path()));
    }
    for i in 0..files {
        let off = l.name_start();
        l.names.push_str(&format!("file{i}.dat"));
        l.push(off, NodeKind::File, size, size, 7, false, None);
    }
    l
}

#[test]
fn apply_out_of_order_and_in_slices() {
    use crate::tree::{Added, Applied, Tree};
    use crate::NodeId;
    let mut t = Tree::new("root".into());
    let mut added = Added::default();
    // Ids: the root listing gets 1..=5 (dir0 = 1, dir1 = 2, files 3..=5), dir0's listing 6..=9.
    let root = listing(3, 10, 2);
    let sub = listing(4, 100, 0);
    // The child listing arrives first: its directory node does not exist yet.
    assert_eq!(t.apply(NodeId(1), 6, &sub, 0..4, &mut added), Applied::NotReady);
    // The root listing in two slices.
    assert_eq!(t.apply(NodeId(0), 1, &root, 0..2, &mut added), Applied::Done);
    assert!(t.get(NodeId(0)).flags.pending);
    assert_eq!(t.apply(NodeId(0), 1, &root, 2..5, &mut added), Applied::Done);
    assert!(!t.get(NodeId(0)).flags.pending);
    assert!(!t.is_complete(NodeId(0)));
    assert_eq!(t.apply(NodeId(1), 6, &sub, 0..4, &mut added), Applied::Done);
    let r = t.get(NodeId(0));
    assert_eq!((r.size, r.files, r.dirs, r.child_count, r.mtime), (430, 7, 2, 5, 7));
    assert_eq!((added.files, added.dirs, added.size), (7, 2, 430));
    assert_eq!(t.get(NodeId(1)).size, 400);
    assert_eq!(t.path(NodeId(6)), std::path::Path::new("root").join("dir0").join("file0.dat"));
    // dir1 was never listed.
    assert!(t.is_complete(NodeId(1)) && !t.is_complete(NodeId(2)));
    // Removing dir0, then a late listing for a directory inside a removed one.
    t.remove(NodeId(1));
    let r = t.get(NodeId(0));
    assert_eq!((r.size, r.files, r.dirs, r.child_count), (30, 3, 1, 4));
    t.remove(NodeId(2));
    assert_eq!(t.apply(NodeId(2), 10, &sub, 0..4, &mut added), Applied::Done);
    assert!(t.is_removed(NodeId(10)));
    assert_eq!(t.get(NodeId(0)).size, 30);
    assert_eq!(t.largest_files(10).len(), 3);
}

#[test]
fn sorted_children_matches_cmp_names() {
    use crate::tree::{Added, Tree};
    use crate::NodeId;
    let names = ["b", "A", "a.txt", "Zeta", "zeta2", "Ärger", "ärger2", "abcdefgh1", "ABCDEFGH0", "\u{44f}", "\u{42f}1", "", "abc"];
    let mut l = crate::scan::Listing::default();
    for (i, n) in names.iter().enumerate() {
        let off = l.name_start();
        l.names.push_str(n);
        l.push(off, NodeKind::File, (i % 3) as u64, 0, 0, false, None);
    }
    let mut t = Tree::new("root".into());
    t.apply(NodeId(0), 1, &l, 0..names.len(), &mut Added::default());
    let mut expect: Vec<&str> = names.to_vec();
    expect.sort_by(|a, b| crate::cmp_names(a, b));
    let got: Vec<&str> = t.sorted_children(NodeId(0), SortKey::Name, false).iter().map(|&c| t.get(c).name).collect();
    assert_eq!(got, expect);
    expect.reverse();
    let got: Vec<&str> = t.sorted_children(NodeId(0), SortKey::Name, true).iter().map(|&c| t.get(c).name).collect();
    assert_eq!(got, expect);
    // By size descending, ties by name ascending.
    let got = t.sorted_children(NodeId(0), SortKey::Size, true);
    for w in got.windows(2) {
        let (a, b) = (t.get(w[0]), t.get(w[1]));
        assert!(a.size > b.size || (a.size == b.size && crate::cmp_names(a.name, b.name) != std::cmp::Ordering::Greater));
    }
}

/// A directory without read permission fails, and `rescan_denied` reads it
/// once the permission is there; a stopped scan is completed the same way.
#[cfg(unix)]
#[test]
fn rescan_denied_reads_what_failed() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("heft-rescan-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("open/deep")).unwrap();
    fs::create_dir_all(root.join("locked/inner")).unwrap();
    fs::write(root.join("open/deep/a"), vec![0u8; 100]).unwrap();
    fs::write(root.join("locked/b"), vec![0u8; 2000]).unwrap();
    fs::write(root.join("locked/inner/c"), vec![0u8; 30]).unwrap();
    let wait = |scan: &Scan| {
        while !scan.is_finished() {
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let chmod = |mode| fs::set_permissions(root.join("locked"), fs::Permissions::from_mode(mode)).unwrap();

    chmod(0o000);
    let scan = Scan::start(&root, ScanOptions { threads: Some(2), ..Default::default() });
    wait(&scan);
    let p = scan.progress();
    assert_eq!((p.files, p.dirs, p.bytes, p.errors), (1, 3, 100, 1));
    chmod(0o755);
    assert!(scan.rescan_denied());
    wait(&scan);
    let p = scan.progress();
    assert_eq!((p.files, p.dirs, p.bytes, p.errors), (3, 4, 2130, 0));
    {
        let t = scan.tree().read();
        let info = t.get(t.root());
        assert_eq!((info.size, info.files, info.dirs), (2130, 3, 4));
        assert!(t.is_complete(t.root()));
    }

    // Stopped before anything was listed: the root is the failed directory.
    let scan = Scan::start(&root, ScanOptions { threads: Some(2), ..Default::default() });
    scan.cancel();
    wait(&scan);
    assert!(scan.rescan_denied());
    wait(&scan);
    let p = scan.progress();
    assert_eq!((p.files, p.dirs, p.bytes, p.errors, p.cancelled), (3, 4, 2130, 0, false));
    let t = scan.tree().read();
    let info = t.get(t.root());
    assert_eq!((info.size, info.files, info.dirs), (2130, 3, 4));
    assert!(t.is_complete(t.root()));
    drop(t);
    let _ = fs::remove_dir_all(&root);
}
