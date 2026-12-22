//! `query`: read-only SQL over in-memory tables of a finished scan. The engine's
//! worker cannot run programs, so this is how the model computes. The tables are
//! as big as the tree itself: built at the first query, dropped when idle.

use super::common::*;
use crate::hub::Inner;
use crate::kinds;
use heft_core::{NodeId, NodeKind, Tree};
use parking_lot::{Mutex, RwLock};
use rusqlite::{Connection, types::ValueRef};
use serde_json::{Value, json};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

/// Tables nobody queried for this long are dropped.
const IDLE: Duration = Duration::from_secs(5 * 60);

/// The tree and its generation. The weak pointer keeps the address from being reused by the next tree.
struct Key(Weak<RwLock<Tree>>, u64);

impl Key {
    fn of(tree: &Arc<RwLock<Tree>>, generation: u64) -> Key {
        Key(Arc::downgrade(tree), generation)
    }

    fn is(&self, tree: &Arc<RwLock<Tree>>, generation: u64) -> bool {
        self.1 == generation && std::ptr::eq(self.0.as_ptr(), Arc::as_ptr(tree))
    }
}

type Tables = Arc<Mutex<Connection>>;

#[derive(Default)]
struct Slot {
    /// The tables of a tree, or why they could not be built.
    built: Option<(Key, Result<Tables, String>)>,
    building: bool,
    used: Option<Instant>,
}

/// The lock is only ever held for a moment: a query runs on its own copy of the pointer to the tables.
#[derive(Default, Clone)]
pub struct SqlCache(Arc<Mutex<Slot>>);

/// The scan in use changed: tables of another tree go. Called on the UI thread.
pub fn invalidate(inner: &Inner) {
    let tree = inner.tree().filter(|t| t.1).map(|t| t.0);
    let mut s = inner.sql.0.lock();
    if s.built.as_ref().is_some_and(|(k, _)| tree.as_ref().is_none_or(|t| !k.is(t, k.1))) {
        drop_later(s.built.take());
    }
}

/// Freeing the tables of a big disk takes a while.
fn drop_later(x: Option<(Key, Result<Tables, String>)>) {
    if x.is_some() {
        std::thread::spawn(move || drop(x));
    }
}

/// The tables of the current tree, built now when there are none. Waits up to `max` for them.
fn tables(inner: &Inner, max: Duration) -> Result<Tables, String> {
    let t0 = Instant::now();
    loop {
        let tree = match inner.tree() {
            None => return Err("No scan yet.".into()),
            Some((_, false)) => return Err("The scan is still running; SQL tables appear when it finishes. Use find/list meanwhile.".into()),
            Some((tree, true)) => tree,
        };
        // Before the slot's lock: a writer may hold the tree.
        let generation = tree.read().generation();
        {
            let mut s = inner.sql.0.lock();
            if let Some((_, r)) = s.built.take_if(|(k, r)| k.is(&tree, generation) && r.is_err()) {
                return r;
            }
            if let Some((_, Ok(c))) = s.built.as_ref().filter(|(k, _)| k.is(&tree, generation)) {
                let c = c.clone();
                s.used = Some(Instant::now());
                return Ok(c);
            }
            if !s.building {
                // The old tables first: two sets of a big disk do not fit into memory together.
                drop_later(s.built.take());
                s.building = true;
                let cache = inner.sql.clone();
                if std::thread::Builder::new().name("heft-ai-sql".into()).spawn(move || run_build(cache, tree, generation)).is_err() {
                    s.building = false;
                }
            }
        }
        if t0.elapsed() >= max {
            return Err("SQL tables are still being built; try again in a few seconds.".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Build, publish, then stay to drop the tables once nobody asks any more.
fn run_build(cache: SqlCache, tree: Arc<RwLock<Tree>>, generation: u64) {
    let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build(&tree, generation))).unwrap_or_else(|_| Err("internal error".into()));
    let built = built.map(|c| c.map(|c| Arc::new(Mutex::new(c)))).transpose();
    let ours = built.as_ref().and_then(|b| b.as_ref().ok()).map(Arc::downgrade);
    {
        let mut s = cache.0.lock();
        s.building = false;
        s.used = Some(Instant::now());
        // None: the tree changed under the walk, the next round builds anew.
        s.built = built.map(|b| (Key::of(&tree, generation), b.map_err(|e| format!("SQL tables could not be built: {e}"))));
    }
    drop(tree);
    let (Some(ours), slot) = (ours, Arc::downgrade(&cache.0)) else { return };
    drop(cache);
    while ours.strong_count() > 0 {
        std::thread::sleep(Duration::from_secs(20));
        let Some(slot) = slot.upgrade() else { return };
        let mut s = slot.lock();
        let mine = s.built.as_ref().is_some_and(|(_, r)| r.as_ref().is_ok_and(|c| std::ptr::eq(Arc::as_ptr(c), ours.as_ptr())));
        if !mine {
            return;
        }
        if s.used.is_none_or(|u| u.elapsed() >= IDLE) {
            let old = s.built.take();
            drop(s);
            drop(old);
            return;
        }
    }
}

struct DirRow {
    id: u32,
    parent: Option<u32>,
    path: String,
    name: String,
    depth: u32,
    size: u64,
    allocated: u64,
    files: u64,
    dirs: u64,
    own_size: u64,
    own_allocated: u64,
    own_files: u64,
    mtime_days: Option<i64>,
    looks_like: &'static str,
}

struct FileRow {
    path: String,
    dir: u32,
    name: String,
    ext: String,
    size: u64,
    allocated: u64,
    mtime_days: Option<i64>,
}

/// Folders read under one hold of the tree's lock.
const BATCH: usize = 2000;

/// `None` when the tree is no longer the one asked for. Rows go into the tables batch by batch: a copy of
/// a big tree in between would cost as much memory as the tables.
fn build(tree: &RwLock<Tree>, generation: u64) -> Result<Option<Connection>, String> {
    let err = |e: rusqlite::Error| e.to_string();
    let now = now_secs();
    let mut c = Connection::open_in_memory().map_err(err)?;
    c.execute_batch(
        "CREATE TABLE dirs(id INTEGER PRIMARY KEY, parent_id INTEGER, path TEXT, name TEXT, depth INTEGER, size INTEGER, allocated INTEGER,
           files INTEGER, dirs INTEGER, own_size INTEGER, own_allocated INTEGER, own_files INTEGER, mtime_days_ago INTEGER, looks_like TEXT);
         CREATE TABLE big_files(path TEXT, dir_id INTEGER, name TEXT, ext TEXT, category TEXT, size INTEGER, allocated INTEGER, mtime_days_ago INTEGER);
         CREATE TABLE ext_stats(ext TEXT, category TEXT, files INTEGER, size INTEGER, allocated INTEGER);",
    ).map_err(err)?;
    let tx = c.transaction().map_err(err)?;
    let (mut stack, exts) = {
        let t = tree.read();
        if t.generation() != generation {
            return Ok(None);
        }
        (vec![(t.root(), 0u32, t.root_path().to_string_lossy().into_owned())], t.extension_stats())
    };
    {
        let mut st = tx.prepare("INSERT INTO dirs VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)").map_err(err)?;
        let mut st_files = tx.prepare("INSERT INTO big_files VALUES(?,?,?,?,?,?,?,?)").map_err(err)?;
        while !stack.is_empty() {
            let (mut dirs, mut files) = (Vec::new(), Vec::new());
            {
                let t = tree.read();
                if t.generation() != generation {
                    return Ok(None);
                }
                while dirs.len() < BATCH && let Some(next) = stack.pop() {
                    dirs.push(read_dir(&t, next, now, &mut stack, &mut files));
                }
            }
            for d in &dirs {
                st.execute(rusqlite::params![d.id, d.parent, d.path, d.name, d.depth, d.size as i64, d.allocated as i64, d.files as i64, d.dirs as i64, d.own_size as i64, d.own_allocated as i64, d.own_files as i64, d.mtime_days, d.looks_like]).map_err(err)?;
            }
            for f in &files {
                st_files.execute(rusqlite::params![f.path, f.dir, f.name, f.ext, kinds::category(&f.ext), f.size as i64, f.allocated as i64, f.mtime_days]).map_err(err)?;
            }
        }
        let mut st = tx.prepare("INSERT INTO ext_stats VALUES(?,?,?,?,?)").map_err(err)?;
        for e in &exts {
            st.execute(rusqlite::params![e.ext, kinds::category(&e.ext), e.files as i64, e.size as i64, e.allocated as i64]).map_err(err)?;
        }
    }
    tx.commit().map_err(err)?;
    c.execute_batch("CREATE INDEX dirs_parent ON dirs(parent_id); CREATE INDEX dirs_alloc ON dirs(allocated); CREATE INDEX big_dir ON big_files(dir_id); PRAGMA query_only = ON;").map_err(err)?;
    Ok(Some(c))
}

/// One folder as a row; its subfolders go on the stack, its big files into `files`.
fn read_dir(t: &Tree, (id, depth, path): (NodeId, u32, String), now: i64, stack: &mut Vec<(NodeId, u32, String)>, files: &mut Vec<FileRow>) -> DirRow {
    let i = t.get(id);
    let (mut own_size, mut own_allocated, mut own_files) = (0, 0, 0);
    let sep = if path.ends_with(['/', '\\']) { "" } else { std::path::MAIN_SEPARATOR_STR };
    for c in t.children_iter(id) {
        let ci = t.get(c);
        if ci.kind == NodeKind::Dir {
            stack.push((c, depth + 1, format!("{path}{sep}{}", ci.name)));
            continue;
        }
        own_size += ci.size;
        own_allocated += ci.allocated;
        own_files += 1;
        if ci.allocated >= 1 << 20 || ci.size >= 1 << 20 {
            files.push(FileRow {
                path: format!("{path}{sep}{}", ci.name), dir: id.0, name: ci.name.to_string(), ext: kinds::ext_of(ci.name),
                size: ci.size, allocated: ci.allocated, mtime_days: days_ago(ci.mtime, now),
            });
        }
    }
    DirRow {
        id: id.0, parent: i.parent.map(|p| p.0), name: i.name.to_string(), depth, size: i.size, allocated: i.allocated, files: i.files, dirs: i.dirs,
        own_size, own_allocated, own_files, mtime_days: days_ago(i.mtime, now), looks_like: look_of(t, id).map_or("", |l| l.label), path,
    }
}

fn check_sql(sql: &str) -> Result<&str, String> {
    let q = sql.trim().trim_end_matches(';').trim();
    let head = q.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
    if head != "select" && head != "with" {
        return Err("Only one SELECT (or WITH ... SELECT) statement is allowed.".into());
    }
    if q.contains(';') {
        return Err("Only one statement: remove ';' inside the query.".into());
    }
    Ok(q)
}

pub fn query(inner: &Inner, a: &Value) -> Res {
    let sql = check_sql(s(a, "sql").ok_or("sql is required")?)?;
    let tables = tables(inner, Duration::from_secs(20))?;
    let mut c = tables.lock();
    let deadline = Instant::now() + Duration::from_secs(3);
    let _ = c.progress_handler(10_000, Some(move || Instant::now() > deadline));
    let res = run_query(&c, sql);
    let _ = c.progress_handler(0, None::<fn() -> bool>);
    res.map_err(|e| {
        let e = e.to_string();
        if e.contains("interrupt") { "Query took over 3 s and was stopped: add WHERE / LIMIT or use indexes (parent_id, allocated).".into() } else { format!("SQL error: {e}") }
    })
}

fn run_query(c: &Connection, sql: &str) -> rusqlite::Result<Value> {
    let mut st = c.prepare(sql)?;
    let cols: Vec<String> = st.column_names().map(|x| x.to_string()).collect();
    let ncol = cols.len();
    let mut rows = st.query([])?;
    let mut out = Vec::new();
    let mut total = 0usize;
    while let Some(r) = rows.next()? {
        total += 1;
        if out.len() >= 100 {
            if total > 1000 {
                break;
            }
            continue;
        }
        let row: Vec<Value> = (0..ncol).map(|i| match r.get_ref(i) {
            Ok(ValueRef::Integer(x)) => json!(x),
            Ok(ValueRef::Real(x)) => json!(x),
            Ok(ValueRef::Text(x)) => json!(String::from_utf8_lossy(x)),
            _ => Value::Null,
        }).collect();
        out.push(Value::Array(row));
    }
    let mut env = envelope(total, out, "Max 100 rows. Sizes are bytes: wrap with ROUND(x/1e9,1) for GB. Add LIMIT.");
    if total > 1000 {
        env.insert("total_is_at_least".into(), json!(true));
    }
    env.insert("columns".into(), json!(cols));
    Ok(Value::Object(env))
}
