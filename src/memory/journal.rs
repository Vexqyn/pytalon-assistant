//! The privacy-respecting session journal: derived events only, never text.

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

const ALLOWED_FIELDS: &[&str] = &[
    "messages_total",
    "casual_messages",
    "emoji_messages",
    "answer_yes",
    "answer_no",
    "practice_pass",
    "practice_fail",
    "topic",
    "state",
    "generation",
];

const MAX_EVENTS: usize = 200;

pub struct SessionJournal {
    pub path: PathBuf,
    pub events: Vec<Value>,
}

impl SessionJournal {
    pub fn open(store_dir: &Path) -> Self {
        let path = store_dir.join("session_journal.json");
        let events = load_events(&path);
        SessionJournal { path, events }
    }

    /// Record one derived event. Any raw-text field is dropped.
    pub fn record(&mut self, kind: &str, fields: &[(&str, Value)]) {
        let mut event = Map::new();
        event.insert("at".to_string(), Value::from(crate::memory::store::now()));
        event.insert("kind".to_string(), Value::from(kind));
        for (key, value) in fields {
            if ALLOWED_FIELDS.contains(key) {
                event.insert((*key).to_string(), value.clone());
            }
        }
        self.events.push(Value::Object(event));
        let _ = self.save();
    }

    fn save(&self) -> std::io::Result<()> {
        let start = self.events.len().saturating_sub(MAX_EVENTS);
        let payload = json!({
            "schema_version": 2,
            "events": self.events[start..].to_vec(),
        });
        let text = serde_json::to_string_pretty(&payload).unwrap_or_default();
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &self.path)
    }
}

fn load_events(path: &Path) -> Vec<Value> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    match map.get("events") {
        Some(Value::Array(events)) => events.clone(),
        _ => Vec::new(),
    }
}
