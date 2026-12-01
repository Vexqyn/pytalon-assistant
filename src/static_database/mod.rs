//! The static database: configuration data, split exactly like the Python
//! `static_database/` folder.
//!
//! Data lives in one module per original file. Nothing here contains logic.

pub mod app_identity;
pub mod behavior_settings;
pub mod conversation_intents;
pub mod conversation_patterns;
pub mod emoji_database;
pub mod intent_settings;
pub mod memory_patterns;
pub mod memory_settings;
pub mod response_followups;
pub mod response_phrases;
pub mod small_talk;
pub mod task_data;
pub mod task_runtime;
pub mod task_specs;
pub mod topic_catalog;
pub mod topic_core;
pub mod topic_matching;
pub mod validator_sets;
pub mod validator_settings;

pub use app_identity::TOPICS;

/// Read one entry out of a static key/value table.
pub fn lookup<'a, V>(map: &'a [(&'a str, V)], key: &str) -> Option<&'a V> {
    map.iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value)
}

/// Topic menu number -> topic name.
pub fn topic_name(number: &str) -> Option<&'static str> {
    lookup(TOPICS, number).copied()
}

/// Topic name -> topic menu number.
pub fn topic_number(name: &str) -> Option<&'static str> {
    TOPICS
        .iter()
        .find(|(_, topic)| *topic == name)
        .map(|(number, _)| *number)
}
