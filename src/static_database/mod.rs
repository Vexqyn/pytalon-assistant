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
pub mod practice_data;
pub mod practice_runtime;
pub mod practice_specs;
pub mod response_followups;
pub mod response_phrases;
pub mod small_talk;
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

/// Topic name -> menu number, in menu order.
pub fn topic_name_to_number() -> Vec<(&'static str, &'static str)> {
    TOPICS
        .iter()
        .map(|(number, name)| (*name, *number))
        .collect()
}
