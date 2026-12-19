//! HEFT_PERF=1: frame/render/rebuild timings appended to target/perf.log once a second.
//!
//! "frame" is the time from the start of the root render() to the end of the
//! last paint of the same frame (render + layout + prepaint + paint of every
//! view). "render" is the sum of all view render() calls of that frame.
//! "stall" is how long the UI thread took to pick up a task posted to it:
//! the longest time it was busy and could not react.

use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

static ON: AtomicBool = AtomicBool::new(false);
static ACC: Mutex<Option<Acc>> = Mutex::new(None);

#[derive(Default)]
struct Bucket {
    render: Vec<f32>,
    frame: Vec<f32>,
    rows_n: u32,
    rows_max: f32,
    rows_sum: f32,
    tm_n: u32,
    tm_max: f32,
    tm_sum: f32,
    lock_max: f32,
    lock_miss: u32,
    stall_max: f32,
    gap_max: f32,
}

struct Acc {
    started: Instant,
    phase: &'static str,
    scanning: bool,
    frame_start: Option<Instant>,
    last_frame: Option<Instant>,
    cur_render: f32,
    sec: Bucket,
    /// Whole-run totals: [while scanning, after the scan].
    total: [Bucket; 2],
    out: String,
}

fn ms(d: Duration) -> f32 {
    d.as_secs_f32() * 1000.
}

#[inline]
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

fn with(f: impl FnOnce(&mut Acc)) {
    if !on() {
        return;
    }
    if let Some(a) = ACC.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        f(a);
    }
}

fn log_path() -> std::path::PathBuf {
    std::env::var_os("HEFT_PERF_LOG").map(Into::into).unwrap_or_else(|| "target/perf.log".into())
}

pub fn init() {
    if std::env::var_os("HEFT_PERF").is_none() {
        return;
    }
    *ACC.lock().unwrap_or_else(|e| e.into_inner()) = Some(Acc {
        started: Instant::now(),
        phase: "start",
        scanning: false,
        frame_start: None,
        last_frame: None,
        cur_render: 0.,
        sec: Bucket::default(),
        total: Default::default(),
        out: String::new(),
    });
    ON.store(true, Ordering::Relaxed);
    append(&format!("--- heft perf, args: {:?}\n", std::env::args().skip(1).collect::<Vec<_>>()));
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(Duration::from_secs(1));
            flush_second();
        }
    });
}

fn append(text: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log_path()) {
        let _ = f.write_all(text.as_bytes());
    }
}

fn pct(v: &mut [f32], p: f32) -> f32 {
    if v.is_empty() {
        return 0.;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f32 * p).round() as usize]
}

fn describe(b: &mut Bucket) -> String {
    let mut s = String::new();
    let _ = write!(
        s,
        "frames={} render_ms p50={:.2} p99={:.2} max={:.2} | frame_ms p50={:.2} p99={:.2} max={:.2} | rows n={} avg={:.2} max={:.2} | treemap n={} avg={:.2} max={:.2} | lock_wait_max={:.3} lock_miss={} | stall_max={:.1} frame_gap_max={:.1}",
        b.frame.len(),
        pct(&mut b.render, 0.5),
        pct(&mut b.render, 0.99),
        pct(&mut b.render, 1.),
        pct(&mut b.frame, 0.5),
        pct(&mut b.frame, 0.99),
        pct(&mut b.frame, 1.),
        b.rows_n,
        if b.rows_n > 0 { b.rows_sum / b.rows_n as f32 } else { 0. },
        b.rows_max,
        b.tm_n,
        if b.tm_n > 0 { b.tm_sum / b.tm_n as f32 } else { 0. },
        b.tm_max,
        b.lock_max,
        b.lock_miss,
        b.stall_max,
        b.gap_max,
    );
    s
}

fn merge(into: &mut Bucket, b: &Bucket) {
    into.render.extend_from_slice(&b.render);
    into.frame.extend_from_slice(&b.frame);
    into.rows_n += b.rows_n;
    into.rows_sum += b.rows_sum;
    into.rows_max = into.rows_max.max(b.rows_max);
    into.tm_n += b.tm_n;
    into.tm_sum += b.tm_sum;
    into.tm_max = into.tm_max.max(b.tm_max);
    into.lock_max = into.lock_max.max(b.lock_max);
    into.lock_miss += b.lock_miss;
    into.stall_max = into.stall_max.max(b.stall_max);
    into.gap_max = into.gap_max.max(b.gap_max);
}

fn flush_second() {
    let mut line = String::new();
    with(|a| {
        let mut b = std::mem::take(&mut a.sec);
        let ix = if a.scanning { 0 } else { 1 };
        merge(&mut a.total[ix], &b);
        let _ = writeln!(
            line,
            "t={:>3} {} phase={:<8} {}",
            a.started.elapsed().as_secs(),
            if a.scanning { "scan" } else { "idle" },
            a.phase,
            describe(&mut b)
        );
        line.push_str(&std::mem::take(&mut a.out));
    });
    append(&line);
}

/// Write the whole-run summary; call before quitting.
pub fn finish() {
    flush_second();
    let mut text = String::new();
    with(|a| {
        for (i, name) in ["SUMMARY while scanning", "SUMMARY after the scan"].into_iter().enumerate() {
            let _ = writeln!(text, "{name}: {}", describe(&mut a.total[i]));
        }
    });
    append(&text);
}

pub fn note(text: String) {
    with(|a| {
        a.out.push_str(&text);
        a.out.push('\n');
    });
}

pub fn phase(p: &'static str) {
    with(|a| a.phase = p);
}

pub fn scanning(on: bool) {
    with(|a| a.scanning = on);
}

/// Root render() starts: a new frame.
pub fn frame_begin() {
    with(|a| {
        let now = Instant::now();
        // The gap only says something while frames follow each other.
        if let Some(prev) = a.last_frame {
            let gap = ms(now - prev);
            if gap < 250. {
                a.sec.gap_max = a.sec.gap_max.max(gap);
            }
        }
        a.last_frame = Some(now);
        a.frame_start = Some(now);
        a.cur_render = 0.;
    });
}

/// One view's render() took `d`.
pub fn render(d: Duration) {
    with(|a| a.cur_render += ms(d));
}

/// The last element of the frame was painted.
pub fn frame_end() {
    with(|a| {
        if let Some(t) = a.frame_start.take() {
            a.sec.frame.push(ms(t.elapsed()));
            a.sec.render.push(a.cur_render);
        }
    });
}

pub fn rows(d: Duration) {
    with(|a| {
        a.sec.rows_n += 1;
        a.sec.rows_sum += ms(d);
        a.sec.rows_max = a.sec.rows_max.max(ms(d));
    });
}

pub fn treemap(d: Duration) {
    with(|a| {
        a.sec.tm_n += 1;
        a.sec.tm_sum += ms(d);
        a.sec.tm_max = a.sec.tm_max.max(ms(d));
    });
}

/// The UI thread waited `d` for the tree lock.
pub fn lock_wait(d: Duration) {
    with(|a| a.sec.lock_max = a.sec.lock_max.max(ms(d)));
}

/// The UI thread found the tree locked and used cached data instead.
pub fn lock_miss() {
    with(|a| a.sec.lock_miss += 1);
}

/// Names a UI-thread section in the log when it takes longer than 8 ms.
pub struct Slow(&'static str, Instant);

impl Slow {
    pub fn new(name: &'static str) -> Slow {
        Slow(name, Instant::now())
    }
}

impl Drop for Slow {
    fn drop(&mut self) {
        let d = ms(self.1.elapsed());
        if d > 8. {
            note(format!("  SLOW {} {:.1} ms", self.0, d));
        }
    }
}

pub fn stall(d: Duration) {
    with(|a| a.sec.stall_max = a.sec.stall_max.max(ms(d)));
}
