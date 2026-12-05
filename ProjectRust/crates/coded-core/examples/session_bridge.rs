//! Development-only subprocess bridge to the real session implementation.
//! Requires explicit isolated roots; not a frontend or application protocol.
use coded_core::{
    session::{SaveSession, SessionStore},
    types::{ChatMessage, SessionMeta, Usage},
};
use serde_json::{Value, json};
use std::{error::Error, io::Read, path::PathBuf};

fn run() -> Result<Value, Box<dyn Error>> {
    let root = PathBuf::from(std::env::var("CODED_SESSION_TEST_ROOT")?).canonicalize()?;
    let home = PathBuf::from(std::env::var("CODED_HOME")?).canonicalize()?;
    let workspace =
        PathBuf::from(std::env::args().nth(1).ok_or("workspace required")?).canonicalize()?;
    if home == root
        || workspace == root
        || !home.starts_with(&root)
        || !workspace.starts_with(&root)
    {
        return Err("explicit home/workspace must be children of the isolated test root".into());
    }
    let mut input = String::new();
    std::io::stdin()
        .take(16 * 1024 * 1024)
        .read_to_string(&mut input)?;
    let request: Value = serde_json::from_str(&input)?;
    let store = SessionStore::new(workspace, &home);
    let id = || request["id"].as_str().ok_or("session id required");
    let result = match request["op"].as_str().ok_or("operation required")? {
        "path" => json!(store.path()),
        "list" => serde_json::to_value(store.list()?)?,
        "latest" => serde_json::to_value(store.latest()?)?,
        "load" => serde_json::to_value(store.load(id()?)?)?,
        "delete" => {
            store.delete(id()?)?;
            Value::Null
        }
        "save" => {
            let meta: SessionMeta = serde_json::from_value(request["meta"].clone())?;
            let messages: Vec<ChatMessage> = serde_json::from_value(request["messages"].clone())?;
            let usage: Option<Usage> = serde_json::from_value(request["usage"].clone())?;
            serde_json::to_value(store.save(
                &messages,
                SaveSession {
                    id: Some(meta.id),
                    title: meta.title,
                    model: meta.model,
                    mode: meta.mode,
                    created_at: Some(meta.created_at),
                    parent_id: meta.parent_id,
                    usage,
                },
            )?)?
        }
        _ => return Err("unknown session operation".into()),
    };
    Ok(result)
}

fn main() {
    let output = match run() {
        Ok(value) => json!({"ok": true, "value": value}),
        Err(error) => json!({"ok": false, "error": error.to_string()}),
    };
    println!("{output}");
}
