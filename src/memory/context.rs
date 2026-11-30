//! The in-session conversation context (RAM only).

use std::cell::RefCell;

use serde_json::{Map, Value};

/// Track the current chat session: history, topics, state, style counters.
pub struct Session {
    pub history: Vec<(String, String)>,
    pub topics_learned: Vec<String>,
    pub first_question: Option<String>,
    pub last_question: Option<String>,
    pub current_state: String,
    pub pending_topic: Option<String>,
    pub topics_taught: Vec<String>,
    pub taught_counts: Map<String, Value>,
    pub session_started_at: String,
    pub style: Map<String, Value>,
    persisted_style: Map<String, Value>,
}

impl Session {
    fn new() -> Self {
        let mut style = Map::new();
        for key in [
            "messages_total",
            "chars_total",
            "caps_messages",
            "emoji_messages",
            "question_messages",
            "casual_messages",
        ] {
            style.insert(key.to_string(), Value::from(0));
        }

        Session {
            history: Vec::new(),
            topics_learned: Vec::new(),
            first_question: None,
            last_question: None,
            current_state: "greeting".to_string(),
            pending_topic: None,
            topics_taught: Vec::new(),
            taught_counts: Map::new(),
            session_started_at: crate::memory::store::now(),
            style,
            persisted_style: Map::new(),
        }
    }

    pub fn add_message_to_history(&mut self, role: &str, content: &str) {
        self.history.push((role.to_string(), content.to_string()));
    }

    pub fn get_pytalon_last_response(&self) -> Option<String> {
        self.history
            .iter()
            .rev()
            .find(|(role, _)| role == "Pytalon")
            .map(|(_, content)| content.clone())
    }

    pub fn learn_topic(&mut self, topic: &str) {
        if !self.topics_learned.iter().any(|name| name == topic) {
            self.topics_learned.push(topic.to_string());
        }
    }

    pub fn get_learned_topics(&self) -> Vec<String> {
        self.topics_learned.clone()
    }

    pub fn mark_topic_taught(&mut self, topic: &str) {
        if topic.is_empty() {
            return;
        }
        if !self.topics_taught.iter().any(|name| name == topic) {
            self.topics_taught.push(topic.to_string());
        }
        let count = self
            .taught_counts
            .get(topic)
            .and_then(|value| value.as_i64())
            .unwrap_or(0);
        self.taught_counts
            .insert(topic.to_string(), Value::from(count + 1));
    }

    pub fn observe_input(&mut self, text: &str) {
        let signal = crate::assistant::behavior::observe_text(text);
        bump(&mut self.style, "messages_total", 1);
        bump(&mut self.style, "chars_total", signal.chars);
        for (flag, key) in [
            (signal.caps, "caps_messages"),
            (signal.emoji, "emoji_messages"),
            (signal.question, "question_messages"),
            (signal.casual, "casual_messages"),
        ] {
            if flag {
                bump(&mut self.style, key, 1);
            }
        }
        if let Some(generation) = signal.generation {
            bump(&mut self.style, &format!("generation_{}", generation), 1);
        }
    }

    pub fn note_event(&mut self, kind: &str) {
        bump(&mut self.style, kind, 1);
    }

    /// Counters accumulated since the last persist (derived patterns only).
    pub fn get_behavior_delta(&self) -> Map<String, Value> {
        let mut delta = Map::new();
        for (key, value) in &self.style {
            let is_counter = matches!(
                key.as_str(),
                "messages_total"
                    | "chars_total"
                    | "caps_messages"
                    | "emoji_messages"
                    | "question_messages"
                    | "casual_messages"
                    | "answer_yes"
                    | "answer_no"
                    | "answer_defer"
                    | "answer_exit"
                    | "practice_start"
                    | "practice_pass"
                    | "practice_fail"
            ) || key.starts_with("generation_");
            if !is_counter {
                continue;
            }
            let base = self
                .persisted_style
                .get(key)
                .and_then(|value| value.as_i64())
                .unwrap_or(0);
            let change = value.as_i64().unwrap_or(0) - base;
            if change != 0 {
                delta.insert(key.clone(), Value::from(change));
            }
        }
        delta
    }

    pub fn mark_behavior_persisted(&mut self) {
        self.persisted_style = self
            .style
            .iter()
            .filter(|(_, value)| value.is_i64() || value.is_u64())
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
    }

    /// Derived patterns for this session (no raw text).
    pub fn get_behavior_snapshot(&self) -> Map<String, Value> {
        let mut snapshot = self.style.clone();
        snapshot.insert(
            "taught_counts".to_string(),
            Value::Object(self.taught_counts.clone()),
        );
        snapshot.insert(
            "duration_minutes".to_string(),
            Value::from(crate::memory::store::minutes_since(
                &self.session_started_at,
            )),
        );
        snapshot
    }
}

fn bump(map: &mut Map<String, Value>, key: &str, amount: i64) {
    let current = map.get(key).and_then(|value| value.as_i64()).unwrap_or(0);
    map.insert(key.to_string(), Value::from(current + amount));
}

thread_local! {
    static SESSION: RefCell<Session> = RefCell::new(Session::new());
}

/// Run a closure with mutable access to the session.
pub fn with<R>(f: impl FnOnce(&mut Session) -> R) -> R {
    SESSION.with(|session| f(&mut session.borrow_mut()))
}

pub fn set_state(state: &str) {
    with(|session| session.current_state = state.to_string());
}

pub fn set_pending_topic(topic: Option<&str>) {
    with(|session| session.pending_topic = topic.map(|value| value.to_string()));
}

pub fn get_pending_topic() -> Option<String> {
    with(|session| session.pending_topic.clone())
}

pub fn add_message_to_history(role: &str, content: &str) {
    with(|session| session.add_message_to_history(role, content));
}

pub fn get_pytalon_last_response() -> Option<String> {
    with(|session| session.get_pytalon_last_response())
}

pub fn learn_topic(topic: &str) {
    with(|session| session.learn_topic(topic));
}

pub fn get_learned_topics() -> Vec<String> {
    with(|session| session.get_learned_topics())
}

pub fn mark_topic_taught(topic: &str) {
    with(|session| session.mark_topic_taught(topic));
}

pub fn note_event(kind: &str) {
    with(|session| session.note_event(kind));
}

pub fn observe_input(text: &str) {
    with(|session| session.observe_input(text));
}

pub fn get_behavior_delta() -> Map<String, Value> {
    with(|session| session.get_behavior_delta())
}

pub fn mark_behavior_persisted() {
    with(|session| session.mark_behavior_persisted());
}

pub fn behavior_snapshot() -> Map<String, Value> {
    with(|session| session.get_behavior_snapshot())
}
