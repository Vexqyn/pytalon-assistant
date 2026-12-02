//! Permanent learner memory: the same JSON files, field order and words as the
//! Python version. Ported from `Pytalon_Memory/memory_store.py`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde_json::{json, Map, Value};

use crate::assistant::text::{most_common, py_round};
use crate::console;
use crate::static_database as data;
use crate::static_database::memory_settings::*;

thread_local! {
    static PROFILE_CACHE: RefCell<Option<Value>> = const { RefCell::new(None) };
    static LONG_TERM_CACHE: RefCell<Option<Value>> = const { RefCell::new(None) };
}

static PROJECT_ROOT: OnceLock<PathBuf> = OnceLock::new();

/// Local timestamp for autosave fields.
pub fn now() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

/// Minutes between a stored ISO timestamp and now (one decimal).
pub fn minutes_since(stamp: &str) -> f64 {
    match chrono::NaiveDateTime::parse_from_str(stamp, "%Y-%m-%dT%H:%M:%S") {
        Ok(then) => {
            let now = chrono::Local::now().naive_local();
            let seconds = (now - then).num_seconds() as f64;
            py_round(seconds / 60.0, 1)
        }
        Err(_) => 0.0,
    }
}

/// The folder that holds the project (the one with `Cargo.toml`).
pub fn find_project_root() -> PathBuf {
    PROJECT_ROOT
        .get_or_init(|| {
            let mut current = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            if let Ok(exe) = std::env::current_exe() {
                current = exe.parent().map(Path::to_path_buf).unwrap_or(current);
            }
            let start = current.clone();
            loop {
                if current.join("Cargo.toml").is_file() {
                    return current;
                }
                match current.parent() {
                    Some(parent) if parent != current => current = parent.to_path_buf(),
                    _ => break,
                }
            }
            start
        })
        .clone()
}

pub fn memory_folder() -> PathBuf {
    find_project_root().join(MEMORY_FOLDER_NAME)
}

pub fn memory_dir() -> PathBuf {
    let path = memory_folder().join(STORE_FOLDER_NAME);
    let _ = std::fs::create_dir_all(&path);
    path
}

pub fn session_snapshots_dir() -> PathBuf {
    let path = memory_dir().join(SESSION_FOLDER_NAME);
    let _ = std::fs::create_dir_all(&path);
    path
}

fn read_json(filename: &str, default: Value) -> Value {
    let path = memory_dir().join(filename);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return default;
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(value @ Value::Object(_)) => value,
        _ => default,
    }
}

fn write_json(filename: &str, value: &Value) {
    let path = memory_dir().join(filename);
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(value).unwrap_or_default();
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

fn default_profile() -> Value {
    let mut map = Map::new();
    map.insert("schema_version".into(), Value::from(SCHEMA_VERSION));
    map.insert("created_at".into(), Value::from(now()));
    map.insert("updated_at".into(), Value::from(now()));
    map.insert("name".into(), Value::Null);
    map.insert("username".into(), Value::Null);
    map.insert("display_name".into(), Value::Null);
    map.insert(
        "project_root".into(),
        Value::from(find_project_root().to_string_lossy().to_string()),
    );
    map.insert("profile_complete".into(), Value::Bool(false));
    Value::Object(map)
}

pub fn default_long_term() -> Value {
    let mut preferences = Map::new();
    preferences.insert("likes_examples".into(), Value::Null);
    preferences.insert("last_topic".into(), Value::Null);
    preferences.insert("defer_count".into(), Value::from(0));

    let mut stats = Map::new();
    stats.insert("session_count".into(), Value::from(0));
    stats.insert("topics_total_completed".into(), Value::from(0));
    stats.insert("practice_attempts_total".into(), Value::from(0));
    stats.insert("last_session_date".into(), Value::Null);
    stats.insert("last_practice_date".into(), Value::Null);

    let mut map = Map::new();
    map.insert("schema_version".into(), Value::from(SCHEMA_VERSION));
    map.insert("updated_at".into(), Value::from(now()));
    map.insert("topics_learned".into(), Value::Array(Vec::new()));
    map.insert("practice_completed".into(), Value::Object(Map::new()));
    map.insert("preferences".into(), Value::Object(preferences));
    map.insert("stats".into(), Value::Object(stats));
    map.insert("sessions".into(), Value::Array(Vec::new()));
    Value::Object(map)
}

pub fn load_profile() -> Value {
    PROFILE_CACHE.with(|cache| {
        if let Some(value) = cache.borrow().as_ref() {
            return value.clone();
        }
        let value = read_json(PROFILE_FILE, default_profile());
        *cache.borrow_mut() = Some(value.clone());
        value
    })
}

pub fn save_profile(mut profile: Value) -> Value {
    {
        let map = profile.as_object_mut().expect("profile is an object");
        map.insert("updated_at".into(), Value::from(now()));
        map.insert("schema_version".into(), Value::from(SCHEMA_VERSION));
        map.insert(
            "project_root".into(),
            Value::from(find_project_root().to_string_lossy().to_string()),
        );
        let has_name = map
            .get("name")
            .map(|value| !value.is_null())
            .unwrap_or(false);
        let has_display = map
            .get("display_name")
            .map(|value| !value.is_null())
            .unwrap_or(false);
        if has_name && !has_display {
            let name = map.get("name").cloned().unwrap_or(Value::Null);
            map.insert("display_name".into(), name);
        }
        if has_name {
            map.insert("profile_complete".into(), Value::Bool(true));
        }
    }
    write_json(PROFILE_FILE, &profile);
    PROFILE_CACHE.with(|cache| *cache.borrow_mut() = Some(profile.clone()));
    profile
}

pub fn ensure_learner_profile() -> Value {
    let mut profile = load_profile();

    let complete = profile
        .get("profile_complete")
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    let has_name = profile
        .get("name")
        .map(|value| !value.is_null())
        .unwrap_or(false);
    if complete && has_name {
        return profile;
    }

    console::say("\nI'll remember you on this computer — no need to tell me every time.");
    let mut name = console::ask("What should I call you? ").trim().to_string();
    if name.is_empty() {
        name = "Learner".to_string();
    }
    {
        let map = profile.as_object_mut().expect("profile is an object");
        map.insert("name".into(), Value::from(name.clone()));
        map.insert("display_name".into(), Value::from(name));
    }
    let username = console::ask("Username (optional, press Enter to skip): ")
        .trim()
        .to_string();
    {
        let map = profile.as_object_mut().expect("profile is an object");
        map.insert(
            "username".into(),
            if username.is_empty() {
                Value::Null
            } else {
                Value::from(username)
            },
        );
    }
    let saved = save_profile(profile);
    let display = saved
        .get("display_name")
        .and_then(|value| value.as_str())
        .unwrap_or("Learner")
        .to_string();
    console::say(&format!(
        "\nNice to meet you, {}! I'll remember you next time.",
        display
    ));
    saved
}

pub fn rename_learner(new_name: &str) -> (Value, String) {
    let mut profile = load_profile();
    let cleaned = new_name.trim();
    if cleaned.is_empty() {
        return (
            profile,
            "I need a name after that — for example: call me Ahmed".to_string(),
        );
    }
    let cleaned: String = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let cleaned: String = cleaned.chars().take(40).collect();
    {
        let map = profile.as_object_mut().expect("profile is an object");
        map.insert("name".into(), Value::from(cleaned.clone()));
        map.insert("display_name".into(), Value::from(cleaned.clone()));
        map.insert("profile_complete".into(), Value::Bool(true));
    }
    save_profile(profile.clone());
    (
        profile,
        format!("Got it — I'll call you {} from now on.", cleaned),
    )
}

/// Return a new name if the learner asked to be renamed, else None.
pub fn try_extract_rename(user_text: &str) -> Option<String> {
    let text = user_text.trim().to_lowercase();
    if text.is_empty() {
        return None;
    }
    for prefix in _RENAME_PREFIXES {
        if let Some(rest) = text.strip_prefix(prefix) {
            // Strip stray characters around the name (a loose slash, quotes,
            // etc.) while keeping the letters, apostrophe, hyphen, space and
            // period that names may legitimately contain.
            let rest = rest
                .trim_matches(|ch: char| !(ch.is_alphanumeric() || "'- .".contains(ch)))
                .trim();
            if rest.is_empty() {
                return None;
            }
            if _RENAME_SKIP_WORDS.contains(&rest) {
                return None;
            }
            if text.contains('?') {
                return None;
            }

            let cleaned: String = rest.split_whitespace().collect::<Vec<_>>().join(" ");
            let has_alpha = cleaned.chars().any(|ch| ch.is_alphabetic());
            let length = cleaned.chars().count();
            if !has_alpha || !(2..=30).contains(&length) {
                return None;
            }
            if _RENAME_UNCERTAIN_PHRASES.contains(&cleaned.as_str()) {
                return None;
            }
            // Periods are allowed so names written with initials work:
            // "my name is M. Qasim. Farooqi".
            if !cleaned
                .chars()
                .all(|ch| ch.is_alphabetic() || "'- .".contains(ch))
            {
                return None;
            }
            if cleaned.split_whitespace().count() > 3 {
                return None;
            }
            let capitalised: Vec<String> = cleaned
                .split_whitespace()
                .map(|word| {
                    let mut chars = word.chars();
                    match chars.next() {
                        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                        None => String::new(),
                    }
                })
                .collect();
            return Some(capitalised.join(" "));
        }
    }
    None
}

pub fn load_long_term() -> Result<Value, String> {
    LONG_TERM_CACHE.with(|cache| {
        if let Some(value) = cache.borrow().as_ref() {
            return Ok(value.clone());
        }
        let mut value = read_json(LONG_TERM_FILE, default_long_term());

        let base = default_long_term();
        let base_map = base.as_object().expect("default long term");
        let map = value.as_object_mut().expect("long term object");
        for (key, default) in base_map {
            if !map.contains_key(key) {
                map.insert(key.clone(), default.clone());
            }
        }
        if let Some(Value::Object(preferences)) = map.get_mut("preferences") {
            if let Some(Value::Object(defaults)) = base_map.get("preferences") {
                for (key, default) in defaults {
                    preferences
                        .entry(key.clone())
                        .or_insert_with(|| default.clone());
                }
            }
        }
        if let Some(Value::Object(stats)) = map.get_mut("stats") {
            if let Some(Value::Object(defaults)) = base_map.get("stats") {
                for (key, default) in defaults {
                    stats.entry(key.clone()).or_insert_with(|| default.clone());
                }
            }
        }

        *cache.borrow_mut() = Some(value.clone());
        Ok(value)
    })
}

pub fn save_long_term(mut value: Value) -> Value {
    {
        let map = value.as_object_mut().expect("long term object");
        map.insert("updated_at".into(), Value::from(now()));
        map.insert("schema_version".into(), Value::from(SCHEMA_VERSION));
    }
    write_json(LONG_TERM_FILE, &value);
    LONG_TERM_CACHE.with(|cache| *cache.borrow_mut() = Some(value.clone()));
    value
}

fn str_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(|text| text.to_string()))
                .collect()
        })
        .unwrap_or_default()
}

pub fn remember_topic_completed(topic_name: &str) {
    let Ok(mut value) = load_long_term() else {
        return;
    };
    {
        let map = value.as_object_mut().expect("long term object");
        let topics = map
            .entry("topics_learned")
            .or_insert_with(|| Value::Array(Vec::new()));
        if let Some(items) = topics.as_array_mut() {
            if !topic_name.is_empty() && !items.iter().any(|item| item.as_str() == Some(topic_name))
            {
                items.push(Value::from(topic_name));
            }
        }
        if !topic_name.is_empty() {
            let preferences = map
                .entry("preferences")
                .or_insert_with(|| Value::Object(Map::new()));
            if let Some(preferences) = preferences.as_object_mut() {
                preferences.insert("last_topic".into(), Value::from(topic_name));
            }
        }
        let count = map
            .get("topics_learned")
            .and_then(|value| value.as_array())
            .map(|items| items.len() as i64)
            .unwrap_or(0);
        let stats = map
            .entry("stats")
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(stats) = stats.as_object_mut() {
            stats.insert("topics_total_completed".into(), Value::from(count));
        }
    }
    save_long_term(value);
}

pub fn remember_practice(topic_name: &str, completed: bool) {
    let Ok(mut value) = load_long_term() else {
        return;
    };
    {
        let map = value.as_object_mut().expect("long term object");
        let practice = map
            .entry("practice_completed")
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(practice) = practice.as_object_mut() {
            let mut row = practice
                .get(topic_name)
                .and_then(|value| value.as_object().cloned())
                .unwrap_or_default();
            let attempts = row
                .get("attempts")
                .and_then(|value| value.as_i64())
                .unwrap_or(0)
                + 1;
            row.insert("attempts".into(), Value::from(attempts));
            if completed {
                row.insert("completed".into(), Value::Bool(true));
            }
            row.entry("completed".to_string())
                .or_insert(Value::Bool(false));
            row.insert("last_practice_at".into(), Value::from(now()));
            practice.insert(topic_name.to_string(), Value::Object(row));
        }
        let total: i64 = map
            .get("practice_completed")
            .and_then(|value| value.as_object())
            .map(|practice| {
                practice
                    .values()
                    .map(|row| {
                        row.get("attempts")
                            .and_then(|value| value.as_i64())
                            .unwrap_or(0)
                    })
                    .sum()
            })
            .unwrap_or(0);
        let stats = map
            .entry("stats")
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(stats) = stats.as_object_mut() {
            stats.insert("practice_attempts_total".into(), Value::from(total));
            stats.insert("last_practice_date".into(), Value::from(now()));
        }
    }
    save_long_term(value);
}

pub fn remember_defer() {
    let Ok(mut value) = load_long_term() else {
        return;
    };
    {
        let map = value.as_object_mut().expect("long term object");
        let preferences = map
            .entry("preferences")
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(preferences) = preferences.as_object_mut() {
            let count = preferences
                .get("defer_count")
                .and_then(|value| value.as_i64())
                .unwrap_or(0);
            preferences.insert("defer_count".into(), Value::from(count + 1));
        }
    }
    save_long_term(value);
}

pub fn remember_topic_taught(topic_name: &str) -> Value {
    let Ok(mut value) = load_long_term() else {
        return default_long_term();
    };
    if topic_name.is_empty() {
        return value;
    }
    {
        let map = value.as_object_mut().expect("long term object");
        let preferences = map
            .entry("preferences")
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(preferences) = preferences.as_object_mut() {
            preferences.insert("last_topic".into(), Value::from(topic_name));
        }
        let taught = map
            .entry("topics_taught_session")
            .or_insert_with(|| Value::Array(Vec::new()));
        if let Some(items) = taught.as_array_mut() {
            if !items.iter().any(|item| item.as_str() == Some(topic_name)) {
                items.push(Value::from(topic_name));
            }
        }
    }
    save_long_term(value)
}

/// Roll a session's derived patterns into the lifetime behavior totals.
pub fn remember_behavior_snapshot(snapshot: &Map<String, Value>) {
    let Ok(mut value) = load_long_term() else {
        return;
    };
    {
        let map = value.as_object_mut().expect("long term object");
        let behavior = map
            .entry("behavior")
            .or_insert_with(|| Value::Object(Map::new()));
        let behavior = behavior
            .as_object_mut()
            .expect("behavior object is an object");
        for key in crate::static_database::behavior_settings::BEHAVIOR_COUNTER_KEYS {
            if let Some(change) = snapshot.get(*key) {
                let current = behavior
                    .get(*key)
                    .and_then(|value| value.as_i64())
                    .unwrap_or(0);
                behavior.insert(
                    (*key).to_string(),
                    Value::from(current + change.as_i64().unwrap_or(0)),
                );
            }
        }
        let mut revisits = behavior
            .get("topic_revisits")
            .and_then(|value| value.as_object().cloned())
            .unwrap_or_default();
        if let Some(Value::Object(taught)) = snapshot.get("taught_counts") {
            for (topic, count) in taught {
                let current = revisits
                    .get(topic)
                    .and_then(|value| value.as_i64())
                    .unwrap_or(0);
                revisits.insert(
                    topic.clone(),
                    Value::from(current + count.as_i64().unwrap_or(0)),
                );
            }
        }
        behavior.insert("topic_revisits".into(), Value::Object(revisits));
    }
    save_long_term(value);
}

/// Copy permanent topics into the session RAM object.
pub fn seed_context_from_memory() {
    let Ok(mut value) = load_long_term() else {
        return;
    };
    let has_taught = value
        .get("topics_taught_session")
        .and_then(|value| value.as_array())
        .map(|items| !items.is_empty())
        .unwrap_or(false);
    if has_taught {
        if let Some(map) = value.as_object_mut() {
            map.insert("topics_taught_session".into(), Value::Array(Vec::new()));
        }
        save_long_term(value.clone());
    }
    for topic in str_list(value.get("topics_learned").unwrap_or(&Value::Null)) {
        crate::memory::context::learn_topic(&topic);
    }
}

fn record_journal_event(behavior_snapshot: &Map<String, Value>, session_row: &Map<String, Value>) {
    let mut journal = crate::memory::journal::SessionJournal::open(&memory_dir());

    let mut gen_counts: Vec<(String, i64)> = Vec::new();
    for (key, value) in behavior_snapshot {
        if let Some(rest) = key.strip_prefix("generation_") {
            gen_counts.push((rest.to_string(), value.as_i64().unwrap_or(0)));
        }
    }
    let generation = if gen_counts.iter().map(|(_, count)| *count).sum::<i64>() == 0 {
        Value::Null
    } else {
        most_common(&gen_counts)
            .map(Value::from)
            .unwrap_or(Value::Null)
    };

    let touched = str_list(session_row.get("topics_touched").unwrap_or(&Value::Null));
    let topic = touched
        .first()
        .map(|value| Value::from(value.clone()))
        .unwrap_or(Value::Null);

    let fields = [
        (
            "messages_total",
            Value::from(int_of(behavior_snapshot, "messages_total")),
        ),
        (
            "casual_messages",
            Value::from(int_of(behavior_snapshot, "casual_messages")),
        ),
        (
            "emoji_messages",
            Value::from(int_of(behavior_snapshot, "emoji_messages")),
        ),
        (
            "answer_yes",
            Value::from(int_of(behavior_snapshot, "answer_yes")),
        ),
        (
            "answer_no",
            Value::from(int_of(behavior_snapshot, "answer_no")),
        ),
        (
            "practice_pass",
            Value::from(int_of(behavior_snapshot, "practice_pass")),
        ),
        (
            "practice_fail",
            Value::from(int_of(behavior_snapshot, "practice_fail")),
        ),
        ("topic", topic),
        (
            "state",
            session_row
                .get("last_state")
                .cloned()
                .unwrap_or(Value::Null),
        ),
        ("generation", generation),
    ];
    journal.record("session_end", &fields);
}

fn int_of(map: &Map<String, Value>, key: &str) -> i64 {
    map.get(key).and_then(|value| value.as_i64()).unwrap_or(0)
}

/// Bump the lifetime session counter and stamp the last-session date.
fn bump_session_stats(value: &mut Value) {
    let map = value.as_object_mut().expect("long term object");
    let stats = map
        .entry("stats")
        .or_insert_with(|| Value::Object(Map::new()));
    if let Some(stats) = stats.as_object_mut() {
        let count = stats
            .get("session_count")
            .and_then(|value| value.as_i64())
            .unwrap_or(0);
        stats.insert("session_count".into(), Value::from(count + 1));
        stats.insert("last_session_date".into(), Value::from(now()));
    }
}

/// The topics this session touched: the caller's list plus any taught topics,
/// in first-seen order, without duplicates.
fn topics_this_session(
    value: &Value,
    topics_touched: &[String],
    snapshot: Option<&Map<String, Value>>,
) -> Vec<String> {
    let map = value.as_object().expect("long term object");
    let mut taught_extra: Vec<String> =
        str_list(map.get("topics_taught_session").unwrap_or(&Value::Null));
    if let Some(snapshot) = snapshot {
        if let Some(Value::Object(taught)) = snapshot.get("taught_counts") {
            for topic in taught.keys() {
                taught_extra.push(topic.clone());
            }
        }
    }
    let mut touched = topics_touched.to_vec();
    for topic in taught_extra {
        if !touched.contains(&topic) {
            touched.push(topic);
        }
    }
    touched
}

/// The per-session style summary, or None when the session had no messages.
fn session_style(snapshot: &Map<String, Value>) -> Option<Value> {
    let messages = int_of(snapshot, "messages_total");
    if messages == 0 {
        return None;
    }
    let mut style = Map::new();
    style.insert("messages".into(), Value::from(messages));
    style.insert(
        "casual_ratio".into(),
        Value::from(py_round(
            int_of(snapshot, "casual_messages") as f64 / messages as f64,
            2,
        )),
    );
    style.insert(
        "emoji_ratio".into(),
        Value::from(py_round(
            int_of(snapshot, "emoji_messages") as f64 / messages as f64,
            2,
        )),
    );
    style.insert(
        "question_ratio".into(),
        Value::from(py_round(
            int_of(snapshot, "question_messages") as f64 / messages as f64,
            2,
        )),
    );
    style.insert(
        "duration_minutes".into(),
        snapshot
            .get("duration_minutes")
            .cloned()
            .unwrap_or(Value::from(0)),
    );
    style.insert(
        "topics_taught".into(),
        Value::from(
            snapshot
                .get("taught_counts")
                .and_then(|value| value.as_object())
                .map(|taught| taught.len() as i64)
                .unwrap_or(0),
        ),
    );
    Some(Value::Object(style))
}

/// Build the record for one finished session.
fn build_session_row(
    value: &Value,
    topics_touched: Vec<String>,
    last_state: &str,
    snapshot: Option<&Map<String, Value>>,
) -> Map<String, Value> {
    let mut row = Map::new();
    row.insert(
        "started_at".into(),
        value.get("updated_at").cloned().unwrap_or(Value::Null),
    );
    row.insert("ended_at".into(), Value::from(now()));
    row.insert(
        "topics_touched".into(),
        Value::Array(
            topics_touched
                .iter()
                .map(|topic| Value::from(topic.clone()))
                .collect(),
        ),
    );
    row.insert("last_state".into(), Value::from(last_state));
    if let Some(style) = snapshot.and_then(session_style) {
        row.insert("style".into(), style);
    }
    row
}

/// Append the row to session history (newest 50 kept) and clear the
/// per-session taught list.
fn append_session(value: &mut Value, session_row: &Map<String, Value>) {
    let map = value.as_object_mut().expect("long term object");
    let sessions = map
        .entry("sessions")
        .or_insert_with(|| Value::Array(Vec::new()));
    if let Some(items) = sessions.as_array_mut() {
        items.push(Value::Object(session_row.clone()));
        if items.len() > 50 {
            let excess = items.len() - 50;
            items.drain(0..excess);
        }
    }
    map.insert("topics_taught_session".into(), Value::Array(Vec::new()));
}

/// Write the optional per-exit snapshot for offline review.
fn write_session_snapshot(value: &Value, session_row: &Map<String, Value>) {
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H%M%S").to_string();
    let snap_path = session_snapshots_dir().join(format!("{}_session.json", stamp));
    let payload = json!({
        "schema_version": SCHEMA_VERSION,
        "saved_at": now(),
        "profile": load_profile(),
        "long_term": value,
        "session": Value::Object(session_row.clone()),
    });
    if let Ok(text) = serde_json::to_string_pretty(&payload) {
        let _ = std::fs::write(snap_path, text);
    }
}

/// Record the end of a session, merge style patterns, write the snapshot.
pub fn record_session_end(
    topics_touched: Vec<String>,
    last_state: &str,
    behavior_snapshot: Option<Map<String, Value>>,
) {
    if load_long_term().is_err() {
        return;
    }

    // Merge this session's derived patterns first; it writes the whole file.
    if let Some(snapshot) = &behavior_snapshot {
        remember_behavior_snapshot(snapshot);
    }
    let Ok(mut value) = load_long_term() else {
        return;
    };

    bump_session_stats(&mut value);
    let touched = topics_this_session(&value, &topics_touched, behavior_snapshot.as_ref());
    let session_row = build_session_row(&value, touched, last_state, behavior_snapshot.as_ref());
    append_session(&mut value, &session_row);
    save_long_term(value.clone());
    write_session_snapshot(&value, &session_row);

    if let Some(snapshot) = &behavior_snapshot {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            record_journal_event(snapshot, &session_row);
        }));
    }
}

pub fn remember_session_end(
    topics_touched: Vec<String>,
    last_state: &str,
    behavior_snapshot: Option<Map<String, Value>>,
) {
    record_session_end(topics_touched, last_state, behavior_snapshot);
}

pub fn has_new_practice_this_session() -> bool {
    let Ok(data) = load_long_term() else {
        return false;
    };
    let sessions = data
        .get("sessions")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    let practice = data
        .get("practice_completed")
        .and_then(|value| value.as_object())
        .cloned()
        .unwrap_or_default();

    let any_completed = |practice: &Map<String, Value>| {
        practice.values().any(|row| {
            row.get("completed")
                .and_then(|value| value.as_bool())
                .unwrap_or(false)
                && row
                    .get("last_practice_at")
                    .map(|value| !value.is_null())
                    .unwrap_or(false)
        })
    };

    if sessions.is_empty() {
        return any_completed(&practice);
    }
    let last_ended = sessions
        .last()
        .and_then(|row| row.get("ended_at"))
        .and_then(|value| value.as_str())
        .map(|value| value.to_string());
    let Some(last_ended) = last_ended else {
        return any_completed(&practice);
    };

    practice.values().any(|row| {
        let completed = row
            .get("completed")
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        match row.get("last_practice_at").and_then(|value| value.as_str()) {
            Some(stamp) if completed => stamp >= last_ended.as_str(),
            _ => false,
        }
    })
}

fn learner_display_name() -> String {
    let profile = load_profile();
    profile
        .get("display_name")
        .and_then(|value| value.as_str())
        .or_else(|| profile.get("name").and_then(|value| value.as_str()))
        .unwrap_or("Learner")
        .to_string()
}

fn next_unfinished_topic() -> Option<String> {
    let Ok(data) = load_long_term() else {
        return None;
    };
    let done = str_list(data.get("topics_learned").unwrap_or(&Value::Null));
    let revisits = data
        .get("behavior")
        .and_then(|value| value.get("topic_revisits"))
        .and_then(|value| value.as_object())
        .cloned()
        .unwrap_or_default();
    let candidates: Vec<&str> = crate::static_database::TOPICS
        .iter()
        .map(|(_, name)| *name)
        .filter(|name| !done.iter().any(|topic| topic == name))
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let mut best = candidates[0];
    let mut best_count = revisits
        .get(best)
        .and_then(|value| value.as_i64())
        .unwrap_or(0);
    for candidate in &candidates[1..] {
        let count = revisits
            .get(*candidate)
            .and_then(|value| value.as_i64())
            .unwrap_or(0);
        if count > best_count {
            best = candidate;
            best_count = count;
        }
    }
    Some(best.to_string())
}

pub fn build_welcome_summary() -> String {
    let name = learner_display_name();
    let Ok(data) = load_long_term() else {
        return String::new();
    };
    let topics = str_list(data.get("topics_learned").unwrap_or(&Value::Null));

    let mut lines = vec![format!("\nWelcome back, {}!", name)];
    if topics.is_empty() {
        lines.push("📌 No topics completed yet — let's start when you're ready.".to_string());
    } else {
        let shown = topics
            .iter()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        let extra = if topics.len() > 5 {
            format!(" (+{} more)", topics.len() - 5)
        } else {
            String::new()
        };
        lines.push(format!(
            "📌 So far: {} topic(s) completed ({}{}).",
            topics.len(),
            shown,
            extra
        ));
    }
    lines.push("💬 Ask me \"what do you remember?\" anytime for the full memory.".to_string());
    lines.push(_EXPORT_OFFER_LINE.to_string());
    lines.join("\n")
}

pub fn build_topic_saved_summary(topic_name: &str) -> String {
    let Ok(data) = load_long_term() else {
        return String::new();
    };
    let count = str_list(data.get("topics_learned").unwrap_or(&Value::Null)).len();
    let next_topic = next_unfinished_topic();
    let mut lines = vec![
        String::new(),
        format!("✅ Saved to memory: {}", topic_name),
        format!(
            "📌 Total completed: {} — ask \"what do you remember?\" anytime.",
            count
        ),
    ];
    if let Some(next) = next_topic {
        if next != topic_name {
            lines.push(format!("👉 Suggested next: {}", next));
        }
    }
    lines.join("\n")
}

pub struct SummaryData {
    pub who: String,
    pub name: String,
    pub username: Option<String>,
    pub root: String,
    pub folder: String,
    pub topics: Vec<String>,
    pub practice: Map<String, Value>,
    pub last_topic: Option<String>,
    pub taught_session: Vec<String>,
    pub behavior: Map<String, Value>,
    pub defer_count: i64,
    pub updated: Option<String>,
    pub stats: Map<String, Value>,
    pub next_topic: Option<String>,
}

pub fn build_summary_lines() -> SummaryData {
    let profile = load_profile();
    let data = load_long_term().unwrap_or_else(|_| default_long_term());

    let name = profile
        .get("display_name")
        .and_then(|value| value.as_str())
        .or_else(|| profile.get("name").and_then(|value| value.as_str()))
        .unwrap_or("Learner")
        .to_string();
    let username = profile
        .get("username")
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .map(|value| value.to_string());
    let who = match &username {
        Some(username) => format!("{} (@{})", name, username),
        None => name.clone(),
    };

    let root = profile
        .get("project_root")
        .and_then(|value| value.as_str())
        .map(|value| value.to_string())
        .unwrap_or_else(|| find_project_root().to_string_lossy().to_string());

    let preferences = data
        .get("preferences")
        .and_then(|value| value.as_object())
        .cloned()
        .unwrap_or_default();

    SummaryData {
        who,
        name,
        username,
        root,
        folder: memory_dir().to_string_lossy().to_string(),
        topics: str_list(data.get("topics_learned").unwrap_or(&Value::Null)),
        practice: data
            .get("practice_completed")
            .and_then(|value| value.as_object())
            .cloned()
            .unwrap_or_default(),
        last_topic: preferences
            .get("last_topic")
            .and_then(|value| value.as_str())
            .map(|value| value.to_string()),
        taught_session: str_list(data.get("topics_taught_session").unwrap_or(&Value::Null)),
        behavior: data
            .get("behavior")
            .and_then(|value| value.as_object())
            .cloned()
            .unwrap_or_default(),
        defer_count: preferences
            .get("defer_count")
            .and_then(|value| value.as_i64())
            .unwrap_or(0),
        updated: data
            .get("updated_at")
            .and_then(|value| value.as_str())
            .map(|value| value.to_string()),
        stats: data
            .get("stats")
            .and_then(|value| value.as_object())
            .cloned()
            .unwrap_or_default(),
        next_topic: next_unfinished_topic(),
    }
}

fn human_report(s: &SummaryData) -> String {
    let mut lines = vec![
        String::new(),
        "🧠 Here's what I remember about you (saved on this computer):".to_string(),
        format!("   • Name: {}", s.name),
        format!(
            "   • Username: {}",
            s.username
                .clone()
                .unwrap_or_else(|| "(not set)".to_string())
        ),
        format!("   • Project folder: {}", s.root),
        format!("   • Memory store: {}", s.folder),
        format!(
            "   • Topics completed: {}",
            if s.topics.is_empty() {
                "none yet".to_string()
            } else {
                s.topics.join(", ")
            }
        ),
        format!("   • Topics count: {}", s.topics.len()),
        format!(
            "   • Last topic: {}",
            s.last_topic
                .clone()
                .unwrap_or_else(|| "(none yet)".to_string())
        ),
        format!(
            "   • Topics taught this session: {}",
            if s.taught_session.is_empty() {
                "none yet".to_string()
            } else {
                s.taught_session.join(", ")
            }
        ),
        format!("   • Times you paused/deferred: {}", s.defer_count),
        format!(
            "   • Sessions remembered: {}",
            s.stats
                .get("session_count")
                .and_then(|value| value.as_i64())
                .unwrap_or(0)
        ),
        format!(
            "   • Practice attempts total: {}",
            s.stats
                .get("practice_attempts_total")
                .and_then(|value| value.as_i64())
                .unwrap_or(0)
        ),
        format!(
            "   • Memory last updated: {}",
            s.updated.clone().unwrap_or_else(|| "(unknown)".to_string())
        ),
    ];

    if let Some(next) = &s.next_topic {
        lines.push(format!("   • Suggested next topic: {}", next));
    }

    if s.practice.is_empty() {
        lines.push("   • Practice record: none yet".to_string());
    } else {
        lines.push("   • Practice record:".to_string());
        for (topic, row) in &s.practice {
            let done = if row
                .get("completed")
                .and_then(|value| value.as_bool())
                .unwrap_or(false)
            {
                "done"
            } else {
                "not completed"
            };
            lines.push(format!(
                "       - {}: {} attempt(s), {}",
                topic,
                row.get("attempts")
                    .and_then(|value| value.as_i64())
                    .unwrap_or(0),
                done
            ));
        }
    }

    lines.extend(crate::assistant::behavior::describe_behavior_lines(
        &s.behavior,
    ));
    lines.push(
        "   • I remember how you learn, not what you said — patterns and progress only, never full chats."
            .to_string(),
    );
    lines.push(_EXPORT_OFFER_LINE.to_string());
    lines.push(_EXPORT_OFFER_EXAMPLE.to_string());
    lines.join("\n")
}

fn box_report(s: &SummaryData) -> String {
    let bar = "─".repeat(48);
    let mut lines = vec![
        String::new(),
        format!("┌── PYTALON MEMORY SUMMARY {}┐", "─".repeat(20)),
        format!("│ Learner: {}", s.who),
        format!("│ Project: {}", s.root),
        format!("│ Memory store: {}", s.folder),
        "│".to_string(),
        format!("│ Topics completed ({})", s.topics.len()),
    ];
    if s.topics.is_empty() {
        lines.push("│   (none yet)".to_string());
    } else {
        for (index, topic) in s.topics.iter().enumerate() {
            lines.push(format!("│   {}. {}", index + 1, topic));
        }
    }
    lines.push("│".to_string());
    lines.push("│ Practice".to_string());
    if s.practice.is_empty() {
        lines.push("│   (none yet)".to_string());
    } else {
        for (topic, row) in &s.practice {
            let done = if row
                .get("completed")
                .and_then(|value| value.as_bool())
                .unwrap_or(false)
            {
                "completed"
            } else {
                "not completed"
            };
            lines.push(format!(
                "│   {} — {} attempt(s), {}",
                topic,
                row.get("attempts")
                    .and_then(|value| value.as_i64())
                    .unwrap_or(0),
                done
            ));
        }
    }
    lines.push("│".to_string());
    lines.push(format!(
        "│ Sessions: {}",
        s.stats
            .get("session_count")
            .and_then(|value| value.as_i64())
            .unwrap_or(0)
    ));
    lines.push(format!(
        "│ Practice attempts: {}",
        s.stats
            .get("practice_attempts_total")
            .and_then(|value| value.as_i64())
            .unwrap_or(0)
    ));
    lines.push(format!(
        "│ Last topic: {}",
        s.last_topic
            .clone()
            .unwrap_or_else(|| "none yet".to_string())
    ));
    lines.push(format!(
        "│ Taught this session: {}",
        if s.taught_session.is_empty() {
            "none yet".to_string()
        } else {
            s.taught_session.join(", ")
        }
    ));
    lines.push(format!("│ Pauses/defers: {}", s.defer_count));
    if let Some(next) = &s.next_topic {
        lines.push(format!("│ Suggested next: {}", next));
    }
    lines.push(format!(
        "│ Last saved: {}",
        s.updated.clone().unwrap_or_else(|| "unknown".to_string())
    ));
    lines.push("│".to_string());
    for style_line in crate::assistant::behavior::describe_behavior_lines(&s.behavior) {
        lines.push(format!("│ {}", style_line.trim()));
    }
    lines.push("│ Store: patterns + progress (never full chats)".to_string());
    lines.push(format!("└{}┘", bar));
    lines.join("\n")
}

pub fn format_memory_summary(style: &str) -> String {
    let Ok(s) = Ok::<_, ()>(build_summary_lines()) else {
        return "\n🤖 Memory files live in Pytalon_Memory, but I could not read them right now. Nothing is lost on disk — try again.".to_string();
    };

    if style == "short" {
        let last = s
            .last_topic
            .clone()
            .unwrap_or_else(|| "none yet".to_string());
        return format!(
            "\n📌 Memory: {} — {} topic(s) done, last: {}. Say \"what do you remember?\" for details.\n{}",
            s.who,
            s.topics.len(),
            last,
            _EXPORT_OFFER_LINE
        );
    }

    if style == "goodbye" {
        let display = s.name.clone();
        let topics = if s.topics.is_empty() {
            String::new()
        } else {
            format!(" — {}", s.topics.join(", "))
        };
        return [
            String::new(),
            format!("👋 Goodbye, {}!", display),
            "📌 Here's your session memory summary:".to_string(),
            format!("   • Topics completed: {}{}", s.topics.len(), topics),
            format!(
                "   • Last topic: {}",
                s.last_topic
                    .clone()
                    .unwrap_or_else(|| "none yet".to_string())
            ),
            format!("   • Practice records: {} topic(s)", s.practice.len()),
            format!("   • Pauses: {}", s.defer_count),
            format!(
                "   • Sessions remembered: {}",
                s.stats
                    .get("session_count")
                    .and_then(|value| value.as_i64())
                    .unwrap_or(0)
            ),
            format!("   • Saved in: {}", s.folder),
            "   • Next time I'll say welcome back — you won't re-enter your name.".to_string(),
            _EXPORT_OFFER_LINE.to_string(),
            _EXPORT_OFFER_EXAMPLE.to_string(),
        ]
        .join("\n");
    }

    if style == "box" {
        return box_report(&s);
    }

    human_report(&s)
}

pub fn build_memory_report() -> String {
    format_memory_summary("human")
}

pub fn export_memory_report() -> (Option<PathBuf>, String) {
    let report = build_memory_report();
    let path = memory_dir().join(EXPORT_FILE);
    match std::fs::write(&path, format!("{}\n", report.trim())) {
        Ok(()) => (Some(path), report),
        Err(error) => (
            None,
            format!(
                "\n🤖 I could not export the memory report right now ({}). Your saved JSON files are still safe.",
                error
            ),
        ),
    }
}

fn normalize_words(text: &str) -> Vec<String> {
    let mut cleaned = String::with_capacity(text.len());
    for ch in text.to_lowercase().chars() {
        if ch.is_alphabetic() {
            cleaned.push(ch);
        } else {
            cleaned.push(' ');
        }
    }
    cleaned
        .split_whitespace()
        .map(|word| word.to_string())
        .collect()
}

/// Reply when the learner asked only for their name (never the whole profile).
fn memory_name_reply(user_text: &str) -> Option<String> {
    let lowered = user_text.to_lowercase();
    if !data::memory_patterns::MEMORY_NAME_PATTERNS
        .iter()
        .any(|phrase| lowered.contains(phrase))
    {
        return None;
    }
    let profile = load_profile();
    let name = profile
        .get("display_name")
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            profile
                .get("name")
                .and_then(|value| value.as_str())
                .filter(|value| !value.is_empty())
        });
    Some(match name {
        Some(name) => format!("Your name is {}.", name),
        None => {
            "I don't have your name saved yet. Just say \"call me <your name>\" and I'll remember it."
                .to_string()
        }
    })
}

/// Answer any "what do you remember?" style question.
pub fn handle_memory_ask(user_text: &str) {
    let text = user_text.trim();
    let lowered = text.to_lowercase();
    let words = normalize_words(text);

    let has_any = |hints: &[&str]| words.iter().any(|word| hints.contains(&word.as_str()));

    if let Some(new_name) = try_extract_rename(text) {
        let (_profile, message) = rename_learner(&new_name);
        console::say(&format!("\n{}", message));
        console::say("💬 Ask me \"what do you remember?\" anytime to see your profile.");
        console::say(_EXPORT_OFFER_LINE);
        return;
    }

    if let Some(reply) = memory_name_reply(text) {
        console::say(&format!("\n🤖 {}", reply));
        return;
    }

    if has_any(_PATH_ASK_HINTS) || lowered.contains("memory path") {
        let folder = memory_dir();
        let root = find_project_root();
        console::say("\n📁 Your Pytalon memory is saved on this computer:");
        console::say(&format!("   • Project: {}", root.to_string_lossy()));
        console::say(&format!(
            "   • Memory package: {}",
            memory_folder().to_string_lossy()
        ));
        console::say(&format!(
            "   • Memory store (data): {}",
            folder.to_string_lossy()
        ));
        console::say(&format!(
            "   • Profile file: {}",
            folder.join(PROFILE_FILE).to_string_lossy()
        ));
        console::say(&format!(
            "   • Progress file: {}",
            folder.join(LONG_TERM_FILE).to_string_lossy()
        ));
        console::say(_EXPORT_OFFER_LINE);
        console::say(_EXPORT_OFFER_EXAMPLE);
        return;
    }

    let mut wants_export = has_any(_EXPORT_ASK_HINTS) || lowered.contains("export");
    if !wants_export {
        wants_export = data::memory_patterns::MEMORY_EXPORT_PATTERNS
            .iter()
            .any(|phrase| lowered.contains(phrase));
    }

    if wants_export {
        let (path, report) = export_memory_report();
        match path {
            Some(path) => {
                console::say("\n📄 Done — you asked, so I exported your memory report for you.");
                console::say(&format!("   File: {}", path.to_string_lossy()));
                console::say("   I will not export unless you tell me (e.g. \"export memory\").");
            }
            None => {
                console::say(&report);
                console::say(_EXPORT_OFFER_LINE);
            }
        }
        return;
    }

    let style = if has_any(_BOX_STYLE_HINTS) {
        "box"
    } else {
        "human"
    };
    console::say(&format_memory_summary(style));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_question_gets_a_direct_reply() {
        assert!(memory_name_reply("what is my name?").is_some());
        assert!(memory_name_reply("what's my name").is_some());
    }

    #[test]
    fn full_profile_request_is_not_name_only() {
        assert!(memory_name_reply("what do you remember?").is_none());
        assert!(memory_name_reply("show my profile").is_none());
    }
}
