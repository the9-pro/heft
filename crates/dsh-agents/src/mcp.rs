//! MCP over newline-delimited JSON-RPC, by hand without an SDK: one message in, its reply out. Speaks
//! both eras of the protocol: the `initialize` handshake (2024-11-05 to 2025-11-25) and the stateless
//! 2026-07-28 revision (`server/discover`, version and capabilities in each request's `_meta`,
//! `resultType` and cache hints in results). What the server offers comes from a `Server`.

use serde_json::{Value, json};

const VERSIONS: [&str; 5] = ["2026-07-28", "2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
/// Newest version that still has the `initialize` handshake.
const HANDSHAKE_LATEST: &str = "2025-11-25";
const UNSUPPORTED_VERSION: i64 = -32022;

/// What a server offers; `handle` speaks the protocol around it.
pub trait Server: Sync {
    /// `serverInfo`: name, title, version.
    fn info(&self) -> Value;
    fn instructions(&self) -> &str;
    /// The `tools` array of tools/list.
    fn tools(&self) -> Value;
    /// Content items of the result (text, image), or the error text.
    fn call(&self, name: &str, args: Value) -> Result<Vec<Value>, String>;
}

/// One message; `None` for notifications and responses (nothing to answer).
pub fn handle(server: &dyn Server, msg: Value) -> Option<Value> {
    let invalid = |id: Value| Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32600, "message": "Invalid request" } }));
    // A batch (2025-03-26 has them): the replies come as one array.
    if let Value::Array(batch) = msg {
        if batch.is_empty() {
            return invalid(Value::Null);
        }
        let replies: Vec<Value> = batch.into_iter().filter_map(|m| handle(server, m)).collect();
        return (!replies.is_empty()).then_some(Value::Array(replies));
    }
    if !msg.is_object() {
        return invalid(Value::Null);
    }
    let id = msg.get("id").cloned()?;
    let Some(method) = msg.get("method").and_then(Value::as_str) else {
        let response = msg.get("result").is_some() || msg.get("error").is_some();
        return if response { None } else { invalid(id) };
    };
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let asked = params["_meta"]["io.modelcontextprotocol/protocolVersion"].as_str();
    let res = match asked {
        Some(v) if !VERSIONS.contains(&v) => Err((UNSUPPORTED_VERSION, format!("Unsupported protocol version {v}"), json!({ "supported": VERSIONS }))),
        _ => dispatch(server, method, &params),
    };
    Some(match res {
        Ok(mut result) => {
            result["resultType"] = json!("complete");
            result["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": server.info() });
            json!({ "jsonrpc": "2.0", "id": id, "result": result })
        }
        Err((code, message, data)) => {
            let mut error = json!({ "code": code, "message": message });
            if !data.is_null() {
                error["data"] = data;
            }
            json!({ "jsonrpc": "2.0", "id": id, "error": error })
        }
    })
}

/// A line that is not JSON.
pub fn parse_error(e: &serde_json::Error) -> Value {
    json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("Parse error: {e}") } })
}

type Res = Result<Value, (i64, String, Value)>;

fn capabilities() -> Value {
    json!({ "tools": { "listChanged": false } })
}

fn dispatch(server: &dyn Server, method: &str, params: &Value) -> Res {
    let cache = |mut v: Value| {
        v["ttlMs"] = json!(3_600_000);
        v["cacheScope"] = json!("private");
        v
    };
    match method {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or("");
            let version = if VERSIONS[1..].contains(&asked) { asked } else { HANDSHAKE_LATEST };
            Ok(json!({ "protocolVersion": version, "capabilities": capabilities(), "serverInfo": server.info(), "instructions": server.instructions() }))
        }
        "server/discover" => Ok(cache(json!({ "supportedVersions": VERSIONS, "capabilities": capabilities(), "instructions": server.instructions() }))),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(cache(json!({ "tools": server.tools() }))),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or("");
            let t0 = std::time::Instant::now();
            // A panic must not leave the agent waiting for an answer that never comes.
            let call = std::panic::AssertUnwindSafe(|| server.call(name, params["arguments"].clone()));
            let r = std::panic::catch_unwind(call).unwrap_or_else(|_| Err("tool panicked".into()));
            eprintln!("[mcp] {name} {} in {} ms", if r.is_ok() { "ok" } else { "failed" }, t0.elapsed().as_millis());
            let (content, failed) = match r {
                Ok(c) => (c, false),
                Err(e) => (vec![json!({ "type": "text", "text": e })], true),
            };
            Ok(json!({ "content": content, "isError": failed }))
        }
        "resources/list" => Ok(cache(json!({ "resources": [] }))),
        "resources/templates/list" => Ok(cache(json!({ "resourceTemplates": [] }))),
        "prompts/list" => Ok(cache(json!({ "prompts": [] }))),
        _ => Err((-32601, format!("Method not found: {method}"), Value::Null)),
    }
}
