//! NTFS on-disk structures: boot sector, file record, attributes, run lists.
//! Pure parsing over byte slices, no I/O. Disk data is not trusted: every
//! access is bounds-checked and a malformed record is skipped.

pub(crate) const NONE: u32 = u32::MAX;
/// Record is in use (set for every parsed record).
pub(crate) const R_USED: u8 = 1;
pub(crate) const R_DIR: u8 = 2;
/// Has a $REPARSE_POINT attribute; `tag` holds the reparse tag.
pub(crate) const R_REPARSE: u8 = 4;
/// The unnamed $DATA attribute (its first piece) was seen.
pub(crate) const R_DATA: u8 = 8;
/// Builder marks: directory already linked into the tree / named streams of the file already added up.
pub(crate) const R_LINKED: u8 = 16;
pub(crate) const R_COUNTED: u8 = 32;

const ATTR_STANDARD_INFORMATION: u32 = 0x10;
const ATTR_ATTRIBUTE_LIST: u32 = 0x20;
const ATTR_FILE_NAME: u32 = 0x30;
const ATTR_DATA: u32 = 0x80;
const ATTR_REPARSE_POINT: u32 = 0xC0;
const ATTR_END: u32 = 0xFFFF_FFFF;
/// Attribute flags: compressed, sparse. Such attributes carry the really allocated size.
const AF_COMPRESSED_OR_SPARSE: u16 = 0x8001;
const NS_DOS: u8 = 2;
/// $BadClus: its named stream spans the whole volume and holds only the bad clusters.
const BAD_CLUSTERS: u32 = 8;
/// Seconds between 1601-01-01 and 1970-01-01.
const EPOCH_DIFF: i64 = 11_644_473_600;
/// Update sequence fixups protect every 512 bytes whatever the sector size.
const FIXUP_STRIDE: usize = 512;

fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}

fn u64_at(b: &[u8], o: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(o..o + 8)?.try_into().ok()?))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Geometry {
    pub cluster: u64,
    /// Bytes per file record (1024 on almost every volume, 4096 on some).
    pub record: usize,
    pub mft_lcn: u64,
}

/// Geometry from the NTFS boot sector; None when the volume is not NTFS.
pub(crate) fn parse_boot(b: &[u8]) -> Option<Geometry> {
    if b.get(3..11)? != b"NTFS    " {
        return None;
    }
    let sector = u16_at(b, 0x0B)? as u64;
    // Sectors per cluster; values above 0x80 are a negative power of two.
    let spc = *b.get(0x0D)?;
    let spc = if spc > 0x80 { 1u64 << (256 - spc as u32) } else { spc as u64 };
    let cluster = sector * spc;
    let mft_lcn = u64_at(b, 0x30)?;
    // Clusters per record, or (negative) log2 of the record size in bytes.
    let c = *b.get(0x40)? as i8;
    let record = if c > 0 { c as u64 * cluster } else { 1u64 << (-(c as i32)) as u32 };
    let sane = sector.is_power_of_two() && cluster.is_power_of_two() && (512..=65536).contains(&record) && record.is_power_of_two();
    sane.then_some(Geometry { cluster, record: record as usize, mft_lcn })
}

/// Check the "FILE" signature and undo the update sequence fixups in place.
/// False for anything that is not an intact file record.
pub(crate) fn fixup(rec: &mut [u8]) -> bool {
    if rec.get(0..4) != Some(b"FILE") {
        return false;
    }
    let (Some(off), Some(count)) = (u16_at(rec, 4), u16_at(rec, 6)) else { return false };
    let (off, count) = (off as usize, count as usize);
    if count < 2 || off + count * 2 > rec.len() || (count - 1) * FIXUP_STRIDE > rec.len() {
        return false;
    }
    let usn = [rec[off], rec[off + 1]];
    for i in 1..count {
        let end = i * FIXUP_STRIDE;
        if rec[end - 2..end] != usn {
            // Torn write: the sector does not belong to this version of the record.
            return false;
        }
        rec[end - 2] = rec[off + i * 2];
        rec[end - 1] = rec[off + i * 2 + 1];
    }
    true
}

/// Attributes of a fixed-up record, each as its full byte slice.
pub(crate) fn attrs(rec: &[u8]) -> impl Iterator<Item = (u32, &[u8])> {
    let used = u32_at(rec, 0x18).map_or(0, |u| (u as usize).min(rec.len()));
    let mut off = u16_at(rec, 0x14).map_or(rec.len(), |o| o as usize);
    std::iter::from_fn(move || {
        let ty = u32_at(rec, off)?;
        if ty == ATTR_END {
            return None;
        }
        let len = u32_at(rec, off + 4)? as usize;
        if len < 16 || off + len > used {
            return None;
        }
        let a = &rec[off..off + len];
        off += len;
        Some((ty, a))
    })
}

/// Value of a resident attribute.
fn resident(a: &[u8]) -> Option<&[u8]> {
    if a[8] != 0 {
        return None;
    }
    let len = u32_at(a, 16)? as usize;
    let off = u16_at(a, 20)? as usize;
    a.get(off..off + len)
}

/// (lowest VCN, logical size, size on disk) of a non-resident attribute.
fn non_resident(a: &[u8]) -> Option<(u64, u64, u64)> {
    let lowest_vcn = u64_at(a, 16)?;
    let runs_off = u16_at(a, 32)?;
    let flags = u16_at(a, 12)?;
    let real = u64_at(a, 48)?;
    // Compressed and sparse attributes have one more field: the clusters really allocated.
    let allocated = if flags & AF_COMPRESSED_OR_SPARSE != 0 && runs_off >= 72 { u64_at(a, 64)? } else { u64_at(a, 40)? };
    Some((lowest_vcn, real, allocated))
}

/// Decode a run list into (LCN, cluster count) pairs; sparse runs are skipped.
pub(crate) fn decode_runs(mut b: &[u8]) -> Vec<(u64, u64)> {
    let mut out = Vec::new();
    let mut lcn = 0i64;
    while let Some(&head) = b.first() {
        let (len_size, off_size) = ((head & 15) as usize, (head >> 4) as usize);
        if head == 0 || len_size > 8 || off_size > 8 || b.len() < 1 + len_size + off_size {
            break;
        }
        let mut len = 0u64;
        for (i, &v) in b[1..1 + len_size].iter().enumerate() {
            len |= (v as u64) << (8 * i);
        }
        if off_size > 0 {
            let raw = &b[1 + len_size..1 + len_size + off_size];
            let mut delta = 0i64;
            for (i, &v) in raw.iter().enumerate() {
                delta |= (v as i64) << (8 * i);
            }
            // Sign-extend from the top byte.
            let shift = 64 - 8 * off_size as u32;
            delta = (delta << shift) >> shift;
            lcn += delta;
            out.push((lcn as u64, len));
        }
        b = &b[1 + len_size + off_size..];
    }
    out
}

/// The unnamed non-resident $DATA piece of a record: (lowest VCN, runs,
/// logical size). Used to locate the $MFT itself.
pub(crate) fn data_runs(rec: &[u8]) -> Option<(u64, Vec<(u64, u64)>, u64)> {
    let (_, a) = attrs(rec).find(|(ty, a)| *ty == ATTR_DATA && a[8] != 0 && a[9] == 0)?;
    let (vcn, real, _) = non_resident(a)?;
    let runs_off = u16_at(a, 32)? as usize;
    Some((vcn, decode_runs(a.get(runs_off..)?), real))
}

/// Record numbers that hold further pieces of the unnamed $DATA, from a
/// resident $ATTRIBUTE_LIST. Err when the list is not resident.
pub(crate) fn data_extension_records(rec: &[u8], own: u32) -> Result<Vec<u32>, ()> {
    let mut out = Vec::new();
    for (ty, a) in attrs(rec) {
        if ty != ATTR_ATTRIBUTE_LIST {
            continue;
        }
        let mut v = resident(a).ok_or(())?;
        // Entry: type@0 length@4 name_length@6 ... segment reference@16.
        while let (Some(ty), Some(len)) = (u32_at(v, 0), u16_at(v, 4)) {
            let len = len as usize;
            if len < 26 || len > v.len() {
                break;
            }
            let recno = (u64_at(v, 16).unwrap_or(0) & 0xFFFF_FFFF_FFFF) as u32;
            if ty == ATTR_DATA && v[6] == 0 && recno != own && !out.contains(&recno) {
                out.push(recno);
            }
            v = &v[len..];
        }
    }
    Ok(out)
}

/// What one in-use record says about its file.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Rec {
    /// Logical size of the unnamed data stream.
    pub size: u64,
    /// Size on disk of the unnamed data stream.
    pub alloc: u64,
    /// Size on disk of the named data streams (alternate streams, WOF
    /// compressed data, the streams of the metafiles).
    pub named_alloc: u64,
    pub mtime: u32,
    pub tag: u32,
    pub flags: u8,
}

/// One name of a file: `owner` (base record number) appears in directory `parent`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Link {
    pub owner: u32,
    pub parent: u32,
    pub name_off: u32,
    pub name_len: u16,
}

/// Output of the parser for a stretch of the MFT.
#[derive(Default)]
pub(crate) struct Chunk {
    /// (record number, base record number or NONE, data)
    pub recs: Vec<(u32, u32, Rec)>,
    pub links: Vec<Link>,
    pub names: String,
}

/// Parse one file record (fixups are applied in place) and append what it
/// holds to `out`. Returns the parsed data of a base record in use.
pub(crate) fn parse_record(rec: &mut [u8], recno: u32, out: &mut Chunk) -> Option<Rec> {
    if !fixup(rec) {
        return None;
    }
    let rec = &*rec;
    let flags = u16_at(rec, 0x16)?;
    if flags & 1 == 0 {
        return None;
    }
    // Extension records point at their base record; a base record has 0 here.
    let base_ref = u64_at(rec, 0x20)?;
    let base = if base_ref == 0 { NONE } else { (base_ref & 0xFFFF_FFFF_FFFF) as u32 };
    let owner = if base == NONE { recno } else { base };
    let mut r = Rec { flags: R_USED | if flags & 2 != 0 { R_DIR } else { 0 }, ..Default::default() };
    for (ty, a) in attrs(rec) {
        let named = a[9] != 0;
        match ty {
            ATTR_STANDARD_INFORMATION => {
                if let Some(ft) = resident(a).and_then(|v| u64_at(v, 8)) {
                    r.mtime = (ft as i64 / 10_000_000 - EPOCH_DIFF).clamp(0, u32::MAX as i64) as u32;
                }
            }
            ATTR_FILE_NAME => {
                let Some(v) = resident(a) else { continue };
                let (Some(parent), Some(&chars), Some(&ns)) = (u64_at(v, 0), v.get(64), v.get(65)) else { continue };
                let Some(raw) = v.get(66..66 + chars as usize * 2) else { continue };
                // The 8.3 alias of a long name is not a separate file.
                if ns == NS_DOS {
                    continue;
                }
                let name_off = out.names.len() as u32;
                let units = raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]));
                out.names.extend(char::decode_utf16(units).map(|c| c.unwrap_or('\u{FFFD}')));
                out.links.push(Link {
                    owner,
                    parent: (parent & 0xFFFF_FFFF_FFFF) as u32,
                    name_off,
                    name_len: (out.names.len() - name_off as usize) as u16,
                });
            }
            ATTR_DATA if a[8] == 0 => {
                // Resident: NTFS reports the value rounded up to 8 bytes as allocated.
                if let (false, Some(v)) = (named, resident(a)) {
                    r.size = v.len() as u64;
                    r.alloc = (v.len() as u64 + 7) & !7;
                    r.flags |= R_DATA;
                }
            }
            ATTR_DATA => {
                // Only the first piece (VCN 0) carries the sizes.
                let Some((0, real, allocated)) = non_resident(a) else { continue };
                if named {
                    if owner == BAD_CLUSTERS {
                        continue;
                    }
                    r.named_alloc += allocated;
                } else {
                    r.size = real;
                    r.alloc = allocated;
                    r.flags |= R_DATA;
                }
            }
            ATTR_REPARSE_POINT => {
                r.flags |= R_REPARSE;
                r.tag = resident(a).and_then(|v| u32_at(v, 0)).unwrap_or(0);
            }
            _ => {}
        }
    }
    out.recs.push((recno, base, r));
    (base == NONE).then_some(r)
}

#[cfg(test)]
#[path = "ntfs_mft_tests.rs"]
pub(crate) mod tests;
