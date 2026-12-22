//! A scanned folder that is not there (removed, or its drive is not connected) told apart from one
//! that may not be read: only the second is helped by administrator rights.

use crate::app::{HeftApp, P_STATUS, P_TABLE};
use gpui_kit::*;
use std::io::ErrorKind;
use std::path::Path;

/// Nothing is at `path`, or its drive or server does not answer. Asks the disk: not for the UI thread.
pub fn is_missing(path: &Path) -> bool {
    // Drive not ready, no such device, device not connected.
    const WINDOWS: [i32; 3] = [21, 433, 1167];
    std::fs::metadata(path).is_err_and(|e| {
        matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::HostUnreachable | ErrorKind::NetworkUnreachable)
            || cfg!(windows) && e.raw_os_error().is_some_and(|c| WINDOWS.contains(&c))
    })
}

impl HeftApp {
    /// The scan ended: when its root could not be read, find out whether it is there at all.
    pub fn check_missing(&mut self, cx: &mut Context<Self>) {
        let (Some(scan), Some(path)) = (&self.scan, self.root_path.clone()) else { return };
        let (tree, epoch) = (scan.tree().clone(), self.scan_epoch);
        let task = cx.background_spawn(async move {
            let unread = {
                let t = tree.read();
                t.get(t.root()).flags.error
            };
            unread && is_missing(&path)
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let missing = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.scan_epoch == epoch && this.root_missing != missing {
                    this.root_missing = missing;
                    this.touch(P_TABLE | P_STATUS, cx);
                }
            });
        })
        .detach();
    }
}
