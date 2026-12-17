//! Chunked storage behind the tree. Growing never moves existing data, so a
//! writer never copies hundreds of megabytes while it holds the tree lock:
//! the worst case is allocating one zeroed chunk.

use crate::tree::Node;
use std::ops::{Index, IndexMut};

const NODE_SHIFT: u32 = 16;
/// Nodes per chunk (65536 x 56 bytes = 3.5 MB).
pub(crate) const NODE_CHUNK: usize = 1 << NODE_SHIFT;
const NAME_SHIFT: u32 = 20;
const NAME_CHUNK: usize = 1 << NAME_SHIFT;

/// Node arena. Slots that were reserved but not written yet are all zero
/// bytes, which reads as `K_HOLE`.
#[derive(Default)]
pub(crate) struct Nodes {
    chunks: Vec<Box<[Node]>>,
    len: usize,
}

impl Nodes {
    pub fn len(&self) -> usize {
        self.len
    }

    /// Make ids below `len` addressable; new slots are holes.
    pub fn ensure(&mut self, len: usize) {
        while self.chunks.len() << NODE_SHIFT < len {
            // All-zero bytes are a valid Node (plain integers).
            self.chunks.push(unsafe { Box::<[Node]>::new_zeroed_slice(NODE_CHUNK).assume_init() });
        }
        self.len = self.len.max(len);
    }

    /// Chunks with the id of their first node; the last one is cut at `len`.
    pub fn chunks(&self) -> impl Iterator<Item = (u32, &[Node])> + '_ {
        self.chunks.iter().enumerate().map(move |(i, c)| {
            let base = i << NODE_SHIFT;
            (base as u32, &c[..(self.len - base).min(NODE_CHUNK)])
        })
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn chunk(&self, i: usize) -> (u32, &[Node]) {
        let base = i << NODE_SHIFT;
        (base as u32, &self.chunks[i][..(self.len - base).min(NODE_CHUNK)])
    }
}

impl Index<usize> for Nodes {
    type Output = Node;
    #[inline]
    fn index(&self, i: usize) -> &Node {
        &self.chunks[i >> NODE_SHIFT][i & (NODE_CHUNK - 1)]
    }
}

impl IndexMut<usize> for Nodes {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut Node {
        &mut self.chunks[i >> NODE_SHIFT][i & (NODE_CHUNK - 1)]
    }
}

/// Name bytes in 1 MB chunks; a name never spans two chunks.
#[derive(Default)]
pub(crate) struct Names {
    chunks: Vec<Box<[u8]>>,
    /// Global offset of the next free byte.
    end: usize,
}

impl Names {
    /// Append a name (at most u16::MAX bytes are kept) and return its offset.
    pub fn push(&mut self, name: &[u8]) -> u32 {
        let name = &name[..name.len().min(u16::MAX as usize)];
        if (self.end & (NAME_CHUNK - 1)) + name.len() > NAME_CHUNK {
            self.end = (self.end | (NAME_CHUNK - 1)) + 1;
        }
        if self.end >> NAME_SHIFT >= self.chunks.len() {
            self.chunks.push(unsafe { Box::<[u8]>::new_zeroed_slice(NAME_CHUNK).assume_init() });
        }
        let off = self.end;
        let at = off & (NAME_CHUNK - 1);
        self.chunks[off >> NAME_SHIFT][at..at + name.len()].copy_from_slice(name);
        self.end += name.len();
        off as u32
    }

    #[inline]
    pub fn get(&self, off: u32, len: u16) -> &[u8] {
        let at = off as usize & (NAME_CHUNK - 1);
        &self.chunks[off as usize >> NAME_SHIFT][at..at + len as usize]
    }
}
