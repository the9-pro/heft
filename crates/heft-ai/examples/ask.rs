//! `cargo run -p heft-ai --example ask -- <dir> ["<prompt>" | analyze | resume]...`: scan, run real turns one
//! after another through the in-process engine, print the transcript and the findings. `resume` (first) keeps
//! the conversation of the last run (as the app does at start) instead of starting a new one.
//! `stop@<seconds> <question>` presses Stop that long after asking.
//! Key: HEFT_DEEPSEEK_KEY (or DEEPSEEK_API_KEY, here only) or the stored one. HEFT_AI_VIA=claude|codex|key|auto picks what runs the turns
//! (an agent reaches the tools through this same executable started as `ask mcp --attach ...`).
//! HEFT_AI_API and HEFT_AI_KEY: another API provider and its key (see below).
mod common;
use heft_ai::{EngineState, ItemKind, Phase};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn main() {
    // Started by an agent as Heft's MCP proxy (`heft mcp --attach`), like heft.exe would be.
    if std::env::args().nth(1).is_some_and(|a| a == "mcp") {
        std::process::exit(heft_ai::mcp::serve());
    }
    if let (Ok(k), Err(_)) = (std::env::var("DEEPSEEK_API_KEY"), std::env::var("HEFT_DEEPSEEK_KEY")) {
        // SAFETY: no other thread runs yet.
        unsafe { std::env::set_var("HEFT_DEEPSEEK_KEY", k) };
    }
    // The UI language the assistant writes in: HEFT_LANG, else the system's.
    heft_i18n::init("");
    let a: Vec<String> = std::env::args().collect();
    let dir = a.get(1).expect("usage: ask <dir> [prompt|analyze|resume]...");
    let prompts: Vec<String> = if a.len() > 2 { a[2..].to_vec() } else { vec!["analyze".into()] };
    let scan = common::scan(dir);
    let t0 = Instant::now();
    let hub = heft_ai::AiHub::start(Arc::new(common::NoGui));
    hub.set_scan(Some(scan.tree().clone()), true);
    // HEFT_AI_API="openai|anthropic|openrouter|custom|deepseek[|base URL[|model]]" and HEFT_AI_KEY: an API route
    // and its key, as typed in the settings (development).
    if let Ok(spec) = std::env::var("HEFT_AI_API") {
        let mut p = spec.split('|');
        let provider = serde_json::from_value(serde_json::json!(p.next().unwrap_or(""))).expect("provider");
        hub.set_api(heft_ai::ApiConf { provider, base: p.next().unwrap_or("").into(), model: p.next().unwrap_or("").into() });
        if let Ok(k) = std::env::var("HEFT_AI_KEY") {
            hub.set_key(&k);
            // What the provider said about the key (its model list or balance).
            let t = Instant::now();
            while t.elapsed() < Duration::from_secs(40) && !matches!(hub.chat().key_check, heft_ai::KeyCheck::Ok(_) | heft_ai::KeyCheck::Rejected | heft_ai::KeyCheck::Offline) {
                std::thread::sleep(Duration::from_millis(100));
            }
            println!("key check: {:?}", hub.chat().key_check);
        }
    }
    let mut shown = 0usize;
    for prompt in &prompts {
        if prompt == "resume" {
            while hub.chat().engine != EngineState::Ready {
                std::thread::sleep(Duration::from_millis(100));
            }
            let c = hub.chat();
            let notes: Vec<_> = c.items.iter().filter_map(|i| if let ItemKind::Note(n) = &i.kind { Some(n) } else { None }).collect();
            println!("resumed {:?}: {} items, notes {notes:?}, context {:.3}", c.session, c.items.len(), c.context);
            shown = c.items.len();
            continue;
        }
        // "stop@<seconds> <question>": press Stop that long after asking.
        let (stop_at, prompt) = match prompt.strip_prefix("stop@").and_then(|r| r.split_once(' ')) {
            Some((n, q)) => (n.parse::<f64>().ok().map(|n| Instant::now() + Duration::from_secs_f64(n)), q),
            None => (None, prompt.as_str()),
        };
        let mut stop_at = stop_at;
        if prompt == "analyze" { hub.analyze() } else { hub.ask(prompt, None) }
        let (mut seen_working, mut last_gen, mut grown) = (false, 0, 0);
        loop {
            std::thread::sleep(Duration::from_millis(100));
            if stop_at.is_some_and(|t| Instant::now() >= t) {
                println!("[{:>5.1}s] pressing Stop", t0.elapsed().as_secs_f64());
                hub.stop();
                stop_at = None;
            }
            if hub.chat_generation() == last_gen { continue }
            last_gen = hub.chat_generation();
            let c = hub.chat();
            seen_working |= c.working;
            // Print items once they are complete.
            while shown < c.items.len() {
                let it = &c.items[shown];
                let done = match &it.kind {
                    ItemKind::Text { streaming, .. } | ItemKind::Thinking { streaming, .. } => !streaming,
                    ItemKind::Tool(t) => t.result.is_some(),
                    _ => true,
                };
                if !done { break }
                let at = t0.elapsed().as_secs_f64();
                match &it.kind {
                    ItemKind::User(t) => println!("[{at:>5.1}s] user: {}", t.chars().take(80).collect::<String>()),
                    ItemKind::Text { text, .. } => println!("[{at:>5.1}s] text: {text}"),
                    ItemKind::Thinking { ms, text, .. } => println!("[{at:>5.1}s] thinking {ms:?} ms, {} chars", text.len()),
                    ItemKind::Tool(t) => println!("[{at:>5.1}s] tool {} {} -> {}{} ({:?} ms){} context {:.3}", t.name, t.args, if t.failed { "FAILED " } else { "" }, t.result.as_deref().unwrap_or("").chars().take(100).collect::<String>().replace('\n', " "), t.ms, if t.image.is_some() { " [image]" } else { "" }, c.context),
                    ItemKind::Error { kind, text } => println!("[{at:>5.1}s] ERROR {kind:?}: {text}"),
                    ItemKind::Note(n) => println!("[{at:>5.1}s] note {n:?} context {:.3}", c.context),
                }
                shown += 1;
            }
            // An answer still being written: how far it has come (shows that it arrives in pieces).
            if let Some(ItemKind::Text { text, streaming: true }) = c.items.get(shown).map(|i| &i.kind) {
                if text.len() != grown {
                    grown = text.len();
                    println!("[{:>5.1}s] streaming: {grown} bytes", t0.elapsed().as_secs_f64());
                }
            }
            let failed = matches!(c.items.last().map(|i| &i.kind), Some(ItemKind::Error { .. }));
            if (seen_working && !c.working) || failed || hub.state().status.phase == Phase::Error { break }
        }
        std::thread::sleep(Duration::from_millis(300));
        let c = hub.chat();
        let notes: Vec<_> = c.items.iter().filter_map(|i| if let ItemKind::Note(n) = &i.kind { Some(n) } else { None }).collect();
        println!("turn done, context {:.3}, notes {notes:?}", c.context);
    }
    let st = hub.state();
    println!("status {:?} '{}' steps={}", st.status.phase, st.status.text, st.status.steps);
    for s in &st.suggestions {
        println!("suggestion [{:?}] {} — {} paths, {} bytes", s.verdict, s.title, s.paths.len(), s.bytes);
    }
    for l in &st.summary { println!("summary: {} ({} bytes)", l.text, l.bytes) }
    let c = hub.chat();
    println!("chat session {:?} title {:?}, {} chats, context {:.3}, models {:?}", c.session, c.title, c.chats.len(), c.context, c.models.iter().map(|m| (&m.id, &m.efforts)).collect::<Vec<_>>());
    println!("backend {:?}, via {:?} (chat {:?}), agent model {:?}, agents {:?}", c.backend, c.via, c.chat_via, c.agent_model, c.harnesses.iter().map(|h| (h.via, &h.version, h.signed_in)).collect::<Vec<_>>());
}
