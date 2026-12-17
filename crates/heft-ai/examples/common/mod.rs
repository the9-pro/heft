// Shared by the debug examples: scan a directory and a Host without a GUI.
use heft_core::{Scan, ScanOptions};
use std::path::Path;
use std::time::{Duration, Instant};

pub struct NoGui;

impl heft_ai::Host for NoGui {
    fn treemap_png(&self, _dir: &Path, _w: u32, _h: u32) -> Option<heft_ai::LookImage> {
        None
    }
}

pub fn scan(dir: &str) -> Scan {
    let t0 = Instant::now();
    let scan = Scan::start(dir, ScanOptions::default());
    while !scan.is_finished() {
        std::thread::sleep(Duration::from_millis(50));
    }
    let p = scan.progress();
    eprintln!("scanned {dir}: {} files, {} dirs in {:.1?} ({})", p.files, p.dirs, t0.elapsed(), scan.backend());
    scan
}
