//! Static data ported from `static_database/validator_settings.py`.
//!
//! Contents match the Python 2.3.01 database exactly. The sets are ported whole,
//! including ones the engine does not read yet, so the data stays comparable to
//! the reference the Rust port was verified against.
#![allow(clippy::all, dead_code)]

pub static MATCH_THRESHOLD: f64 = 0.75;

pub static EXAMPLES_MATCH_THRESHOLD: f64 = 0.65;

pub static MIN_OVERLAP: i64 = 2;

pub static YES_WORDS: &'static [&'static str] =
    &["ok", "okay", "sure", "y", "ye", "yeah", "yep", "yes", "yup"];

pub static NO_WORDS: &'static [&'static str] = &["n", "nah", "naw", "no", "nope", "whatever"];

pub static DECLINE_WORDS: &'static [&'static str] = &["nah", "nope"];
