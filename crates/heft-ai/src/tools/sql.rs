//! `query`: read-only SQL over in-memory tables built from a finished scan.
//! The engine's worker cannot run programs, so this is how the model computes.

use super::common::*;
use crate::hub::Inner;
use crate::kinds;
use heft_core::{NodeKind, Tree};
use parking_lot::{Mutex, RwLock};
use rusqlite::{Connection, types::ValueRef};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Slot {
    /// (root, tree generation) the connection was built from.
    key: Option<(String, u64)>,
    conn: Option<Connection>,
    building: bool,
}

#[derive(Default, Clone)]
pub struct SqlCache(Arc<Mutex<Slot>>);

fn key_of(t: &Tree) -> (String, u64) {
    (t.root_path().to_string_lossy().into_owned(), t.generation())
}

/// Rebuild the tables in the background when the finished tree changed.
pub fn invalidate(inner: &Inner) {
    let Some((tree, true)) = inner.tree() else { return };
    let cache = inner.sql.clone();
    let key = key_of(&tree.read());
    {
        let mut s = cache.0.lock();
        if s.key.as_ref() == Some(&key) || s.building {
            return;
        }
        s.building = true;
    }
    std::thread::Builder::new()
        .name("heft-ai-sql".into())
        .spawn(move || {
            let built = build(&tree);
            let mut s = cache.0.lock();
            s.building = false;
            match built {
                Ok((k, c)) => {
                    s.key = Some(k);
                    s.conn = Some(c);
                }
                Err(e) => eprintln!("heft-ai: building SQL tables failed: {e}"),
            }
        })
        .ok();
}

pub fn wait_ready(inner: &Inner, max: Duration) -> bool {
    invalidate(inner);
    let t0 = Instant::now();
    while t0.elapsed() < max {
        let s = inner.sql.0.lock();
        if s.conn.is_some() && !s.building {
            return true;
        }
        drop(s);
        std::thread::sleep(Duration::from_millis(50));
    }
    false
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
    own_files: u64,
    mtime_days: Option<i64>,
    looks_like: String,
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

fn build(tree: &RwLock<Tree>) -> rusqlite::Result<((String, u64), Connection)> {
    let now = now_secs();
    let (key, dirs, files, exts) = {
        let t = tree.read();
        let mut dirs = Vec::new();
        let mut files = Vec::new();
        let mut stack = vec![(t.root(), 0u32, t.root_path().to_string_lossy().into_owned())];
        while let Some((id, depth, path)) = stack.pop() {
            let i = t.get(id);
            let (mut own_size, mut own_files) = (0, 0);
            for c in t.children_iter(id) {
                let ci = t.get(c);
                let cpath = format!("{}{}{}", path, if path.ends_with(['/', '\\']) { "" } else { std::path::MAIN_SEPARATOR_STR }, ci.name);
                if ci.kind == NodeKind::Dir {
                    stack.push((c, depth + 1, cpath));
                } else {
                    own_size += ci.allocated;
                    own_files += 1;
                    if ci.allocated >= 1 << 20 || ci.size >= 1 << 20 {
                        files.push(FileRow { path: cpath, dir: id.0, name: ci.name.to_string(), ext: kinds::ext_of(ci.name), size: ci.size, allocated: ci.allocated, mtime_days: days_ago(ci.mtime, now) });
                    }
                }
            }
            dirs.push(DirRow {
                id: id.0, parent: i.parent.map(|p| p.0), name: i.name.to_string(), depth, size: i.size, allocated: i.allocated,
                files: i.files, dirs: i.dirs, own_size, own_files, mtime_days: days_ago(i.mtime, now),
                looks_like: look_of(&t, id).map(|l| l.label.to_string()).unwrap_or_default(), path,
            });
        }
        (key_of(&t), dirs, files, t.extension_stats())
    };
    let mut c = Connection::open_in_memory()?;
    c.execute_batch(
        "CREATE TABLE dirs(id INTEGER PRIMARY KEY, parent_id INTEGER, path TEXT, name TEXT, depth INTEGER, size INTEGER, allocated INTEGER,
           files INTEGER, dirs INTEGER, own_size INTEGER, own_files INTEGER, mtime_days_ago INTEGER, looks_like TEXT);
         CREATE TABLE big_files(path TEXT, dir_id INTEGER, name TEXT, ext TEXT, category TEXT, size INTEGER, allocated INTEGER, mtime_days_ago INTEGER);
         CREATE TABLE ext_stats(ext TEXT, category TEXT, files INTEGER, size INTEGER, allocated INTEGER);",
    )?;
    let tx = c.transaction()?;
    {
        let mut st = tx.prepare("INSERT INTO dirs VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)")?;
        for d in &dirs {
            st.execute(rusqlite::params![d.id, d.parent, d.path, d.name, d.depth, d.size as i64, d.allocated as i64, d.files as i64, d.dirs as i64, d.own_size as i64, d.own_files as i64, d.mtime_days, d.looks_like])?;
        }
        let mut st = tx.prepare("INSERT INTO big_files VALUES(?,?,?,?,?,?,?,?)")?;
        for f in &files {
            st.execute(rusqlite::params![f.path, f.dir, f.name, f.ext, kinds::category(&f.ext), f.size as i64, f.allocated as i64, f.mtime_days])?;
        }
        let mut st = tx.prepare("INSERT INTO ext_stats VALUES(?,?,?,?,?)")?;
        for e in &exts {
            st.execute(rusqlite::params![e.ext, kinds::category(&e.ext), e.files as i64, e.size as i64, e.allocated as i64])?;
        }
    }
    tx.commit()?;
    c.execute_batch("CREATE INDEX dirs_parent ON dirs(parent_id); CREATE INDEX dirs_alloc ON dirs(allocated); CREATE INDEX big_dir ON big_files(dir_id); PRAGMA query_only = ON;")?;
    Ok((key, c))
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
    match inner.tree() {
        None => return Err("No scan yet.".into()),
        Some((_, false)) => return Err("The scan is still running; SQL tables appear when it finishes. Use find/list meanwhile.".into()),
        _ => {}
    }
    if !wait_ready(inner, Duration::from_secs(20)) {
        return Err("SQL tables are still being built; try again in a few seconds.".into());
    }
    let mut slot = inner.sql.0.lock();
    let c = slot.conn.as_mut().ok_or("SQL tables unavailable")?;
    let deadline = Instant::now() + Duration::from_secs(3);
    let _ = c.progress_handler(10_000, Some(move || Instant::now() > deadline));
    let res = run_query(c, sql);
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
