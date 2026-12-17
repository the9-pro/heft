//! What the app gives the assistant (`heft_ai::Host`): a treemap picture of
//! a directory. Called on the engine's tool threads, so it only touches its
//! own copy of the tree, never UI state.

use crate::state::Mode;
use heft_core::fmt::Unit;
use heft_core::{NodeId, NodeKind, Tree};
use parking_lot::{Mutex, RwLock};
use std::path::{Component, Path};
use std::sync::Arc;

#[derive(Default)]
pub struct HeftHost {
    pub tree: Mutex<Option<Arc<RwLock<Tree>>>>,
}

fn same_name(a: &str, b: &str) -> bool {
    if cfg!(windows) { a.eq_ignore_ascii_case(b) || a.to_lowercase() == b.to_lowercase() } else { a == b }
}

fn comp_text(c: Component) -> String {
    c.as_os_str().to_string_lossy().trim_end_matches(['\\', '/']).to_string()
}

/// The node at `path`, walking down from the root by name (case-insensitive on Windows).
pub fn find_path(t: &Tree, path: &Path) -> Option<NodeId> {
    let real = |c: &Component| !matches!(c, Component::RootDir | Component::CurDir);
    let root: Vec<String> = t.root_path().components().filter(real).map(comp_text).collect();
    let mut comps = path.components().filter(real).map(comp_text);
    for r in &root {
        if !same_name(r, &comps.next()?) {
            return None;
        }
    }
    let mut cur = t.root();
    for name in comps {
        cur = t.children_iter(cur).find(|&c| !t.is_removed(c) && same_name(t.get(c).name, &name))?;
    }
    Some(cur)
}

impl heft_ai::Host for HeftHost {
    fn treemap_png(&self, dir: &Path, width: u32, height: u32) -> Option<heft_ai::LookImage> {
        let tree = self.tree.lock().clone()?;
        let (w, h) = (width.clamp(64, 2048) as f32, height.clamp(64, 2048) as f32);
        let t = tree.read();
        let id = find_path(&t, dir)?;
        if t.get(id).kind != NodeKind::Dir {
            return None;
        }
        let layout = crate::tm_layout::build(&t, id, w, h, Mode::Allocated, Unit::Auto, None, false, None);
        let (pw, ph, mut buf) = crate::tm_raster::pixels(&layout, 1., &crate::theme::pal_for(false), false)?;
        for px in buf.chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        // Numbered blocks, names and folder headers, and the legend that matches them.
        let legend = crate::tm_annotate::annotate(&mut buf, pw, ph, &layout, &t, &t.path(id), id);
        drop(t);
        let img = image::RgbaImage::from_raw(pw as u32, ph as u32, buf)?;
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).ok()?;
        Some(heft_ai::LookImage { png: out.into_inner(), legend })
    }
}
