//! `cargo run -p heft-ai --example tool -- <dir> <tool> '<json>'`: call one tool and print the result.
mod common;
use std::sync::Arc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (dir, tool) = (a.get(1).expect("usage: tool <dir> <tool> [json]"), a.get(2).expect("tool name"));
    let json = a.get(3).map(String::as_str).unwrap_or("{}");
    let scan = common::scan(dir);
    let hub = heft_ai::AiHub::offline(Arc::new(common::NoGui));
    hub.set_scan(Some(scan.tree().clone()), true);
    let t0 = std::time::Instant::now();
    let r = hub.call_tool(tool, json);
    eprintln!("{tool} took {:.1?}", t0.elapsed());
    match r {
        Ok(text) => println!("{text}"),
        Err(e) => println!("ERROR: {e}"),
    }
}
