//! Wire protocol between the app and the elevated helper: frames of
//! `u32 length (LE) | opcode | body`. Hand-written, no serde.
//!
//! A listing travels complete: every entry, and for each sub-directory to
//! enter the way to open it (file id or full path), exactly as the lister
//! produced it on the other side.

use crate::NodeKind;
use crate::scan::{Listing, NativePath};
use std::io::{self, Read, Write};

pub(crate) enum Msg {
    Ping,
    /// List one directory. `session` stands for one scan of the app: it
    /// selects the root that file ids are relative to
    /// (`root`, `local_ntfs` describe the scan the first time it is seen).
    ListDir { session: u64, local_ntfs: bool, root: Vec<u16>, path: NativePath },
    Delete { path: Vec<u16>, to_trash: bool },
    /// Read the MFT of a volume ("C:"); answered by Progress*, Listing*, End.
    MftScan { volume: String },
    EndSession { session: u64 },
    Pong,
    Listing(Listing),
    /// Outcome of Delete: OS error code (0 = ok, or `PROTECTED`) and a message.
    Result { code: i32, message: String },
    Progress { files: u64, dirs: u64, bytes: u64, allocated: u64 },
    /// End of an MftScan stream; `ok` false when nothing could be read.
    End { ok: bool },
}

/// `Result::code` of an item the helper did not touch, see `helper::protected`.
pub(crate) const PROTECTED: i32 = -2;

/// Upper bound of one frame, a guard against a corrupted length.
const MAX_FRAME: usize = 256 << 20;

fn put_u16s(out: &mut Vec<u8>, s: &[u16]) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    for c in s {
        out.extend_from_slice(&c.to_le_bytes());
    }
}

fn put_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u32).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

fn kind_code(k: NodeKind) -> u8 {
    match k {
        NodeKind::Dir => 0,
        NodeKind::File => 1,
        NodeKind::Symlink => 2,
        NodeKind::Other => 3,
    }
}

/// 0: placeholder (MFT listings carry no paths), 1: file id, 2: full path.
fn put_path(out: &mut Vec<u8>, p: &NativePath) {
    match p {
        NativePath::Id(0, 0) => out.push(0),
        NativePath::Id(lo, hi) => {
            out.push(1);
            out.extend_from_slice(&lo.to_le_bytes());
            out.extend_from_slice(&hi.to_le_bytes());
        }
        NativePath::Path(p) => {
            out.push(2);
            put_u16s(out, p);
        }
    }
}

pub(crate) fn encode_listing(l: &Listing, out: &mut Vec<u8>) {
    out.push(l.error as u8);
    out.extend_from_slice(&(l.entries.len() as u32).to_le_bytes());
    // `subdirs` is in entry order: one for every entry with `enter`.
    let mut subdirs = l.subdirs.iter();
    for e in &l.entries {
        let has_id = e.id != (0, 0);
        out.push(kind_code(e.kind) | (e.boundary as u8) << 2 | (e.enter as u8) << 3 | (has_id as u8) << 4);
        out.extend_from_slice(&e.name_len.to_le_bytes());
        out.extend_from_slice(&e.size.to_le_bytes());
        out.extend_from_slice(&e.allocated.to_le_bytes());
        out.extend_from_slice(&e.mtime.to_le_bytes());
        let off = e.name_off as usize;
        out.extend_from_slice(&l.names.as_bytes()[off..off + e.name_len as usize]);
        if has_id {
            out.extend_from_slice(&e.id.0.to_le_bytes());
            out.extend_from_slice(&e.id.1.to_le_bytes());
        }
        if e.enter {
            put_path(out, subdirs.next().map_or(&NativePath::Id(0, 0), |s| &s.1));
        }
    }
}

/// Cursor over a frame body; every getter returns None past the end.
struct Rd<'a>(&'a [u8]);

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.0.len() < n {
            return None;
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Some(a)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_le_bytes(b.try_into().unwrap()))
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4).map(|b| u32::from_le_bytes(b.try_into().unwrap()))
    }
    fn u64(&mut self) -> Option<u64> {
        self.take(8).map(|b| u64::from_le_bytes(b.try_into().unwrap()))
    }
    fn u16s(&mut self) -> Option<Vec<u16>> {
        let n = self.u32()? as usize;
        let b = self.take(n.checked_mul(2)?)?;
        Some(b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect())
    }
    fn path(&mut self) -> Option<NativePath> {
        Some(match self.u8()? {
            0 => NativePath::Id(0, 0),
            1 => NativePath::Id(self.u64()?, self.u64()?),
            2 => NativePath::Path(self.u16s()?),
            _ => return None,
        })
    }
    fn str(&mut self) -> Option<String> {
        let n = self.u32()? as usize;
        String::from_utf8(self.take(n)?.to_vec()).ok()
    }
}

fn decode_listing(r: &mut Rd) -> Option<Listing> {
    let mut l = Listing { error: r.u8()? != 0, ..Default::default() };
    let n = r.u32()? as usize;
    l.entries.reserve(n.min(1 << 20));
    for _ in 0..n {
        let bits = r.u8()?;
        let name_len = r.u16()? as usize;
        let size = r.u64()?;
        let allocated = r.u64()?;
        let mtime = r.u32()?;
        let name = std::str::from_utf8(r.take(name_len)?).ok()?;
        let name_off = l.name_start();
        l.names.push_str(name);
        let kind = match bits & 3 {
            0 => NodeKind::Dir,
            1 => NodeKind::File,
            2 => NodeKind::Symlink,
            _ => NodeKind::Other,
        };
        let id = if bits & 16 != 0 { (r.u64()?, r.u64()?) } else { (0, 0) };
        let enter = if bits & 8 != 0 { Some(r.path()?) } else { None };
        l.push(name_off, kind, size, allocated, mtime as i64, bits & 4 != 0, enter);
        if let Some(e) = l.entries.last_mut() {
            e.id = id;
        }
    }
    Some(l)
}

impl Msg {
    /// Append the whole frame (length prefix included) to `out`.
    pub fn encode(&self, out: &mut Vec<u8>) {
        let start = out.len();
        out.extend_from_slice(&[0; 4]);
        match self {
            Msg::Ping => out.push(1),
            Msg::ListDir { session, local_ntfs, root, path } => {
                out.push(2);
                out.extend_from_slice(&session.to_le_bytes());
                out.push(*local_ntfs as u8);
                put_u16s(out, root);
                put_path(out, path);
            }
            Msg::Delete { path, to_trash } => {
                out.push(3);
                out.push(*to_trash as u8);
                put_u16s(out, path);
            }
            Msg::MftScan { volume } => {
                out.push(4);
                put_str(out, volume);
            }
            Msg::EndSession { session } => {
                out.push(5);
                out.extend_from_slice(&session.to_le_bytes());
            }
            Msg::Pong => out.push(0x81),
            Msg::Listing(l) => {
                out.push(0x82);
                encode_listing(l, out);
            }
            Msg::Result { code, message } => {
                out.push(0x83);
                out.extend_from_slice(&code.to_le_bytes());
                put_str(out, message);
            }
            Msg::Progress { files, dirs, bytes, allocated } => {
                out.push(0x84);
                for v in [files, dirs, bytes, allocated] {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
            Msg::End { ok } => out.extend_from_slice(&[0x85, *ok as u8]),
        }
        let len = (out.len() - start - 4) as u32;
        out[start..start + 4].copy_from_slice(&len.to_le_bytes());
    }

    /// Decode a frame body (without the length prefix).
    pub fn decode(body: &[u8]) -> Option<Msg> {
        let mut r = Rd(body);
        Some(match r.u8()? {
            1 => Msg::Ping,
            2 => Msg::ListDir { session: r.u64()?, local_ntfs: r.u8()? != 0, root: r.u16s()?, path: r.path()? },
            3 => Msg::Delete { to_trash: r.u8()? != 0, path: r.u16s()? },
            4 => Msg::MftScan { volume: r.str()? },
            5 => Msg::EndSession { session: r.u64()? },
            0x81 => Msg::Pong,
            0x82 => Msg::Listing(decode_listing(&mut r)?),
            0x83 => Msg::Result { code: r.u32()? as i32, message: r.str()? },
            0x84 => Msg::Progress { files: r.u64()?, dirs: r.u64()?, bytes: r.u64()?, allocated: r.u64()? },
            0x85 => Msg::End { ok: r.u8()? != 0 },
            _ => return None,
        })
    }

    pub fn write(&self, w: &mut impl Write, scratch: &mut Vec<u8>) -> io::Result<()> {
        scratch.clear();
        self.encode(scratch);
        w.write_all(scratch)
    }

    pub fn read(r: &mut impl Read, scratch: &mut Vec<u8>) -> io::Result<Msg> {
        let mut len = [0u8; 4];
        r.read_exact(&mut len)?;
        let len = u32::from_le_bytes(len) as usize;
        if len > MAX_FRAME {
            return Err(io::ErrorKind::InvalidData.into());
        }
        scratch.resize(len, 0);
        r.read_exact(scratch)?;
        Msg::decode(scratch).ok_or_else(|| io::ErrorKind::InvalidData.into())
    }
}
