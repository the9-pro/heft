//! Parser tests on hand-built file records, and a miniature MFT taken all
//! the way into a `Tree`.

use super::*;
use crate::scan::ntfs_mft::{TreeSink, build};
use crate::tree::Tree;
use parking_lot::RwLock;

const RECORD: usize = 1024;
const WIN32: u8 = 1;
const DOS: u8 = 2;

fn pad8(v: &mut Vec<u8>) {
    while v.len() % 8 != 0 {
        v.push(0);
    }
}

fn utf16(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(|c| c.to_le_bytes()).collect()
}

fn resident(ty: u32, name: &str, value: &[u8]) -> Vec<u8> {
    let name = utf16(name);
    let value_off = (24 + name.len()).next_multiple_of(8);
    let mut a = vec![0u8; 24];
    a[0..4].copy_from_slice(&ty.to_le_bytes());
    a[9] = (name.len() / 2) as u8;
    a[10..12].copy_from_slice(&24u16.to_le_bytes());
    a[16..20].copy_from_slice(&(value.len() as u32).to_le_bytes());
    a[20..22].copy_from_slice(&(value_off as u16).to_le_bytes());
    a.extend_from_slice(&name);
    pad8(&mut a);
    a.extend_from_slice(value);
    pad8(&mut a);
    let len = a.len() as u32;
    a[4..8].copy_from_slice(&len.to_le_bytes());
    a
}

/// `total` present = compressed/sparse layout with the extra "really allocated" field.
fn non_resident(ty: u32, name: &str, flags: u16, vcn: u64, alloc: u64, real: u64, total: Option<u64>, runs: &[u8]) -> Vec<u8> {
    let name = utf16(name);
    let head = if total.is_some() { 72 } else { 64 };
    let runs_off = (head + name.len()).next_multiple_of(8);
    let mut a = vec![0u8; head];
    a[0..4].copy_from_slice(&ty.to_le_bytes());
    a[8] = 1;
    a[9] = (name.len() / 2) as u8;
    a[10..12].copy_from_slice(&(head as u16).to_le_bytes());
    a[12..14].copy_from_slice(&flags.to_le_bytes());
    a[16..24].copy_from_slice(&vcn.to_le_bytes());
    a[32..34].copy_from_slice(&(runs_off as u16).to_le_bytes());
    a[40..48].copy_from_slice(&alloc.to_le_bytes());
    a[48..56].copy_from_slice(&real.to_le_bytes());
    a[56..64].copy_from_slice(&real.to_le_bytes());
    if let Some(t) = total {
        a[64..72].copy_from_slice(&t.to_le_bytes());
    }
    a.extend_from_slice(&name);
    pad8(&mut a);
    a.extend_from_slice(runs);
    a.push(0);
    pad8(&mut a);
    let len = a.len() as u32;
    a[4..8].copy_from_slice(&len.to_le_bytes());
    a
}

fn file_name(parent: u32, name: &str, ns: u8) -> Vec<u8> {
    let mut v = vec![0u8; 66];
    // Parent reference: record number plus a sequence number in the top 16 bits.
    v[0..8].copy_from_slice(&(parent as u64 | 7 << 48).to_le_bytes());
    v[64] = name.encode_utf16().count() as u8;
    v[65] = ns;
    v.extend_from_slice(&utf16(name));
    resident(0x30, "", &v)
}

/// 2023-11-14 22:13:20 UTC as FILETIME.
const FT: u64 = (1_700_000_000 + 11_644_473_600) * 10_000_000;

fn std_info() -> Vec<u8> {
    let mut v = vec![0u8; 48];
    v[8..16].copy_from_slice(&FT.to_le_bytes());
    resident(0x10, "", &v)
}

/// Assemble a record and protect it with update sequence fixups.
fn record(flags: u16, base: u64, attrs: &[Vec<u8>]) -> Vec<u8> {
    let mut r = vec![0u8; RECORD];
    r[0..4].copy_from_slice(b"FILE");
    r[4..6].copy_from_slice(&48u16.to_le_bytes());
    r[6..8].copy_from_slice(&3u16.to_le_bytes());
    r[0x14..0x16].copy_from_slice(&56u16.to_le_bytes());
    r[0x16..0x18].copy_from_slice(&flags.to_le_bytes());
    r[0x1C..0x20].copy_from_slice(&(RECORD as u32).to_le_bytes());
    r[0x20..0x28].copy_from_slice(&base.to_le_bytes());
    let mut off = 56;
    for a in attrs {
        r[off..off + a.len()].copy_from_slice(a);
        off += a.len();
    }
    r[off..off + 4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    r[0x18..0x1C].copy_from_slice(&((off + 8) as u32).to_le_bytes());
    // Fixups: the last two bytes of each 512-byte sector move into the array.
    r[48..50].copy_from_slice(&[0xEF, 0xBE]);
    for i in 1..3 {
        let end = i * 512;
        r.copy_within(end - 2..end, 48 + i * 2);
        r[end - 2..end].copy_from_slice(&[0xEF, 0xBE]);
    }
    r
}

fn parse(rec: &[u8], recno: u32) -> (Option<Rec>, Chunk) {
    let mut c = Chunk::default();
    let r = parse_record(&mut rec.to_vec(), recno, &mut c);
    (r, c)
}

#[test]
fn boot_sector() {
    let mut b = vec![0u8; 512];
    b[3..11].copy_from_slice(b"NTFS    ");
    b[0x0B..0x0D].copy_from_slice(&512u16.to_le_bytes());
    b[0x0D] = 8;
    b[0x30..0x38].copy_from_slice(&786_432u64.to_le_bytes());
    b[0x40] = 0xF6; // -10: records of 2^10 bytes
    assert_eq!(parse_boot(&b), Some(Geometry { cluster: 4096, record: 1024, mft_lcn: 786_432 }));
    b[3] = b'X';
    assert_eq!(parse_boot(&b), None);
}

#[test]
fn run_list() {
    // 0x18 clusters at 0x5634; 0x30 clusters 16 clusters before that; a sparse run; 2 clusters further on.
    let runs = decode_runs(&[0x21, 0x18, 0x34, 0x56, 0x11, 0x30, 0xF0, 0x01, 0x10, 0x11, 0x02, 0x40, 0x00]);
    assert_eq!(runs, [(0x5634, 0x18), (0x5624, 0x30), (0x5664, 0x02)]);
}

#[test]
fn resident_file_with_short_name() {
    let rec = record(1, 0, &[
        std_info(),
        file_name(40, "Long File Name.txt", WIN32),
        file_name(40, "LONGFI~1.TXT", DOS),
        resident(0x80, "", b"0123456789"),
        resident(0x80, "Zone.Identifier", b"[ZoneTransfer]"),
    ]);
    let (r, c) = parse(&rec, 100);
    let r = r.unwrap();
    // Measured on NTFS: a 10-byte resident file lists as 16 bytes allocated.
    assert_eq!((r.size, r.alloc, r.named_alloc, r.mtime), (10, 16, 0, 1_700_000_000));
    assert_eq!(r.flags, R_USED | R_DATA);
    assert_eq!(c.links.len(), 1);
    assert_eq!((c.links[0].owner, c.links[0].parent, c.names.as_str()), (100, 40, "Long File Name.txt"));
}

#[test]
fn sparse_compressed_and_named_streams() {
    let rec = record(1, 0, &[
        file_name(5, "sparse.bin", 3),
        non_resident(0x80, "", 0x8000, 0, 1 << 20, 1_000_000, Some(65_536), &[0x21, 0x10, 0x00, 0x10]),
        non_resident(0x80, "WofCompressedData", 0, 0, 8192, 8000, None, &[0x21, 0x02, 0x00, 0x20]),
        // A later piece of a stream carries no sizes of its own.
        non_resident(0x80, "WofCompressedData", 0, 2, 999, 999, None, &[0x21, 0x02, 0x00, 0x30]),
        resident(0xC0, "", &0x8000_0017u32.to_le_bytes()),
    ]);
    let r = parse(&rec, 77).0.unwrap();
    assert_eq!((r.size, r.alloc, r.named_alloc), (1_000_000, 65_536, 8192));
    assert_eq!((r.flags & R_REPARSE, r.tag), (R_REPARSE, 0x8000_0017));
    // Plain non-resident: the allocated size is the cluster-rounded one.
    let rec = record(1, 0, &[non_resident(0x80, "", 0, 0, 8192, 5000, None, &[0x21, 0x02, 0x00, 0x20])]);
    let r = parse(&rec, 78).0.unwrap();
    assert_eq!((r.size, r.alloc), (5000, 8192));
}

#[test]
fn hard_links_and_rejects() {
    let rec = record(1, 0, &[file_name(40, "a.txt", WIN32), file_name(41, "b.txt", WIN32), resident(0x80, "", b"xyz")]);
    let (_, c) = parse(&rec, 9);
    assert_eq!(c.links.iter().map(|l| l.parent).collect::<Vec<_>>(), [40, 41]);
    // Not in use.
    assert!(parse(&record(0, 0, &[file_name(40, "gone", WIN32)]), 9).0.is_none());
    // Torn sector: the update sequence number does not match.
    let mut torn = rec.clone();
    torn[511] ^= 0xFF;
    assert!(parse(&torn, 9).0.is_none());
    // Garbage does not panic.
    let mut junk = rec.clone();
    junk[0x14] = 0xFF;
    junk[0x15] = 0xFF;
    assert!(parse(&junk, 9).1.links.is_empty());
    // $MFT run list and attribute list of record 0.
    let mut list = Vec::new();
    for (ty, recno) in [(0x30u32, 0u64), (0x80, 0), (0x80, 17), (0x80, 17), (0x80, 23)] {
        let mut e = vec![0u8; 32];
        e[0..4].copy_from_slice(&ty.to_le_bytes());
        e[4..6].copy_from_slice(&32u16.to_le_bytes());
        e[16..24].copy_from_slice(&(recno | 1 << 48).to_le_bytes());
        list.extend_from_slice(&e);
    }
    let mut mft = record(1, 0, &[
        resident(0x20, "", &list),
        non_resident(0x80, "", 0, 0, 1 << 30, 1 << 30, None, &[0x31, 0x40, 0x00, 0x00, 0x0C]),
    ]);
    assert!(fixup(&mut mft));
    assert_eq!(data_runs(&mft), Some((0, vec![(0x0C_0000, 0x40)], 1 << 30)));
    assert_eq!(data_extension_records(&mft, 0), Ok(vec![17, 23]));
}

/// A miniature volume: extension record, hard link, junction, metafile.
#[test]
fn mini_mft_into_tree() {
    let dir = 3u16;
    let records: Vec<(u32, Vec<u8>)> = vec![
        (0, record(1, 0, &[file_name(5, "$MFT", 3), non_resident(0x80, "", 0, 0, 262_144, 262_144, None, &[0x21, 0x40, 0x00, 0x10])])),
        (5, record(dir, 0, &[std_info(), file_name(5, ".", 3)])),
        (40, record(dir, 0, &[std_info(), file_name(5, "docs", 3)])),
        // One file under two names in two directories.
        (41, record(1, 0, &[file_name(40, "a.txt", WIN32), file_name(5, "b.txt", WIN32), resident(0x80, "", b"0123456789")])),
        (42, record(dir, 0, &[file_name(5, "junc", 3), resident(0xC0, "", &0xA000_0003u32.to_le_bytes())])),
        // Would sit below the junction: must not be reached.
        (45, record(1, 0, &[file_name(42, "hidden.bin", WIN32), resident(0x80, "", b"abcd")])),
        // The data of big.bin lives in an extension record.
        (43, record(1, 0, &[file_name(40, "big.bin", WIN32), file_name(40, "BIG~1.BIN", DOS)])),
        (44, record(1, 43 | 1 << 48, &[non_resident(0x80, "", 0, 0, 8192, 5000, None, &[0x21, 0x02, 0x00, 0x20])])),
        // A metafile that keeps everything in a named stream.
        (46, record(1, 0, &[file_name(5, "$Secure", 3), non_resident(0x80, "$SDS", 0, 0, 4096, 3000, None, &[0x21, 0x01, 0x00, 0x30])])),
    ];
    // Two "threads" worth of chunks, in scrambled order.
    let (mut c1, mut c2) = (Chunk::default(), Chunk::default());
    for (i, (no, rec)) in records.iter().enumerate().rev() {
        parse_record(&mut rec.clone(), *no, if i % 2 == 0 { &mut c1 } else { &mut c2 });
    }
    let parsed = build::merge(vec![c1, c2]);
    let tree = RwLock::new(Tree::new("X:\\".into()));
    let ctx = crate::scan::Ctx::detached(crate::scan::NativePath::Path(Vec::new()), false);
    let mut sink = TreeSink::new(&tree, &ctx);
    build::emit(parsed, &mut |l| {
        sink.push(l);
        true
    });
    sink.flush();
    let t = tree.read();
    let root = t.get(t.root());
    // Files: $MFT, b.txt, $Secure, a.txt, big.bin. Dirs: docs, junc.
    assert_eq!((root.files, root.dirs), (5, 2));
    assert_eq!(root.size, 262_144 + 10 + 5000 + 4096);
    assert_eq!(root.allocated, 262_144 + 16 + 8192 + 4096);
    assert!(t.is_complete(t.root()));
    let by_name = |parent, name: &str| t.children(parent).into_iter().find(|&c| t.get(c).name == name).unwrap();
    let docs = t.get(by_name(t.root(), "docs"));
    assert_eq!((docs.files, docs.child_count, docs.mtime), (2, 2, 1_700_000_000));
    let junc = t.get(by_name(t.root(), "junc"));
    assert!(junc.flags.boundary && junc.child_count == 0);
    // The size of the hard-linked file is counted exactly once.
    let a = t.get(by_name(by_name(t.root(), "docs"), "a.txt")).size;
    let b = t.get(by_name(t.root(), "b.txt")).size;
    assert_eq!(a + b, 10);
}

/// CPU cost of the MFT pipeline on synthetic records (no disk involved):
/// `cargo test --release -p heft-core -- --ignored --nocapture mft_cpu_bench`.
/// HEFT_BENCH_RECORDS sets the record count (default 2 000 000).
#[test]
#[ignore]
fn mft_cpu_bench() {
    use std::time::Instant;
    let total: usize = std::env::var("HEFT_BENCH_RECORDS").ok().and_then(|s| s.parse().ok()).unwrap_or(2_000_000);
    const PER_CHUNK: usize = 4096;
    let dir = 3u16;
    // Chunk 0: the root and 4080 directories. Every other chunk: files spread over them.
    let mut head = Vec::with_capacity(PER_CHUNK * RECORD);
    for i in 0..PER_CHUNK as u32 {
        let rec = match i {
            5 => record(dir, 0, &[std_info(), file_name(5, ".", 3)]),
            0..16 => record(0, 0, &[]),
            _ => record(dir, 0, &[std_info(), file_name(5, &format!("directory-{i}"), 3)]),
        };
        head.extend_from_slice(&rec);
    }
    let mut body = Vec::with_capacity(PER_CHUNK * RECORD);
    for i in 0..PER_CHUNK as u32 {
        let name = format!("some-typical-file-name-{i}.dat");
        let rec = record(1, 0, &[
            std_info(),
            file_name(16 + i % 4080, &name, WIN32),
            file_name(16 + i % 4080, "SOME-T~1.DAT", DOS),
            non_resident(0x80, "", 0, 0, 8192, 5000, None, &[0x21, 0x02, 0x00, 0x20]),
        ]);
        body.extend_from_slice(&rec);
    }
    let chunks = total / PER_CHUNK;
    let mut buf = vec![0u8; PER_CHUNK * RECORD];
    let mut out = Chunk::default();
    let t = Instant::now();
    for c in 0..chunks {
        // The copy stands in for the disk read; fixups are undone in place.
        buf.copy_from_slice(if c == 0 { &head } else { &body });
        for (i, rec) in buf.chunks_exact_mut(RECORD).enumerate() {
            parse_record(rec, (c * PER_CHUNK + i) as u32, &mut out);
        }
    }
    let parse = t.elapsed();
    let records = chunks * PER_CHUNK;
    let t = Instant::now();
    let parsed = build::merge(vec![out]);
    let merge = t.elapsed();
    let tree = RwLock::new(Tree::new("X:\\".into()));
    let ctx = crate::scan::Ctx::detached(crate::scan::NativePath::Path(Vec::new()), false);
    let mut sink = TreeSink::new(&tree, &ctx);
    let t = Instant::now();
    build::emit(parsed, &mut |l| {
        sink.push(l);
        true
    });
    sink.flush();
    let emit = t.elapsed();
    let t = tree.read();
    let root = t.get(t.root());
    assert_eq!(root.files as usize + root.dirs as usize, records - 16);
    println!(
        "records {records}: parse {:.0} ms on one thread ({:.0} ns/record, memcpy included), merge {:.0} ms, emit+apply {:.0} ms; tree {} files {} dirs",
        parse.as_secs_f64() * 1e3,
        parse.as_secs_f64() * 1e9 / records as f64,
        merge.as_secs_f64() * 1e3,
        emit.as_secs_f64() * 1e3,
        root.files,
        root.dirs
    );
}

/// Raw read throughput in the pattern the MFT reader uses (unbuffered 4 MB
/// reads, 8 threads, one handle each) on any big file:
/// `HEFT_BENCH_FILE=<file> cargo test --release -p heft-core -- --ignored --nocapture mft_read_bench`.
#[test]
#[ignore]
fn mft_read_bench() {
    use std::os::windows::fs::{FileExt, OpenOptionsExt};
    use std::sync::atomic::{AtomicU64, Ordering};
    let Ok(path) = std::env::var("HEFT_BENCH_FILE") else { return };
    let len = std::fs::metadata(&path).unwrap().len().min(6 << 30) / (4 << 20) * (4 << 20);
    for threads in [1u64, 4, 8] {
        let next = AtomicU64::new(0);
        let t = std::time::Instant::now();
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    let f = std::fs::OpenOptions::new().read(true).share_mode(7).custom_flags(0x2000_0000).open(&path).unwrap();
                    let mut v = vec![0u8; (4 << 20) + 4096];
                    let off = v.as_ptr().align_offset(4096);
                    loop {
                        let at = next.fetch_add(4 << 20, Ordering::Relaxed);
                        if at >= len {
                            break;
                        }
                        let mut done = 0;
                        while done < 4 << 20 {
                            done += f.seek_read(&mut v[off + done..off + (4 << 20)], at + done as u64).unwrap();
                        }
                    }
                });
            }
        });
        let secs = t.elapsed().as_secs_f64();
        println!("{threads} threads: {:.2} GB in {secs:.2} s = {:.2} GB/s", len as f64 / 1e9, len as f64 / 1e9 / secs);
    }
}
