//! The tools Heft's bridge serves an agent (dsh-agents `bridge`, reached through `heft mcp --attach`): the
//! assistant's whole tool set (the reading ones, `look`, the web, and flag/unflag/highlight/summary/tip/
//! status/clear that change Heft's findings) bound to the window's current scan.

use super::DATA_NOTE;
use crate::hub::Inner;
use base64::Engine as _;
use dsh_agents::mcp::Server;
use serde_json::{Value, json};
use std::sync::{Arc, Weak};

struct Hub(Weak<Inner>);

impl Server for Hub {
    fn info(&self) -> Value {
        crate::mcp::server_info()
    }

    fn instructions(&self) -> &str {
        crate::tools::SERVER_INSTRUCTIONS
    }

    fn tools(&self) -> Value {
        let mut list = crate::tools::schemas();
        for t in list.as_array_mut().into_iter().flatten() {
            let read = !crate::tools::WRITES.contains(&t["name"].as_str().unwrap_or(""));
            // The writing ones only change Heft's own findings: nothing on disk.
            t["annotations"] = json!({ "readOnlyHint": read, "destructiveHint": false, "openWorldHint": t["name"] == "web_search" || t["name"] == "web_read" });
        }
        list
    }

    fn call(&self, name: &str, args: Value) -> Result<Vec<Value>, String> {
        let inner = self.0.upgrade().ok_or("Heft is closing")?;
        let out = crate::tools::call(&inner, name, &args)?;
        Ok(match out.image {
            // The picture goes to the agent itself; `look-<n>` lets the chat show it too.
            Some(png) => {
                let data = base64::engine::general_purpose::STANDARD.encode(&png);
                let n = crate::looks::store(png);
                vec![json!({ "type": "text", "text": format!("{DATA_NOTE}{}\n(picture look-{n}, attached)", out.text) }), json!({ "type": "image", "data": data, "mimeType": "image/png" })]
            }
            None => vec![json!({ "type": "text", "text": format!("{DATA_NOTE}{}", out.text) })],
        })
    }
}

pub fn start(inner: &Arc<Inner>) -> std::io::Result<dsh_agents::Bridge> {
    dsh_agents::bridge::start(super::app(), Arc::new(Hub(Arc::downgrade(inner))))
}
