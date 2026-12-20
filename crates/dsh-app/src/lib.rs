//! dsh-app: what a native app embedding the dsh-qjs engine shares with other such apps, besides the
//! engine itself.
//!
//! - `bundle`: the engine build (worker script, VFS image, version label), compiled in once here.
//! - `providers`: the API providers a key can be for, how the engine is pointed at them, key checks.
//! - `heft`: Heft's saved provider and key, read only, so another app of the same user can reuse them.
//! - the transcript: engine events folded into chat items (`ChatItem`, `Reducer`), and how items group
//!   into what a chat view shows (`segments`, `lines`). No UI toolkit: each app draws them its own way.

pub mod heft;
mod items;
pub mod providers;
mod rows;
mod transcript;

pub use items::{ChatItem, ErrorKind, ItemKind, Note, ToolCall};
pub use providers::KeyCheck;
pub use rows::{Line, Segment, clip, item_ms, lines, segments};
pub use transcript::{Log, Reducer, Style, classify, from_history, share};

/// The engine build every app ships: `vendor/dsh-engine` of this repository.
pub mod bundle {
    pub const WORKER: &str = include_str!("../../../vendor/dsh-engine/worker.js");
    pub const IMAGE: &[u8] = include_bytes!("../../../vendor/dsh-engine/vfs-image.tar.gz");
    pub const ENGINE_VERSION: &str = include_str!("../../../vendor/dsh-engine/ENGINE_VERSION");
}
