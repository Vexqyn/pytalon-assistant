//! Static data ported from `static_database/behavior_settings.py`.
//!
//! Contents match the Python 2.3.01 database exactly. The sets are ported whole,
//! including ones the engine does not read yet, so the data stays comparable to
//! the reference the Rust port was verified against.
#![allow(clippy::all, dead_code)]

pub static BEHAVIOR_CASUAL_MARKERS: &'static [&'static str] = &[
    "bet", "bro", "bruh", "cap", "deadass", "dude", "fr", "frfr", "gg", "gonna", "gotta", "haha",
    "hehe", "highkey", "idk", "kk", "lit", "lmao", "lol", "lowkey", "nah", "nahh", "ngl", "ong",
    "pls", "plz", "rofl", "smh", "sus", "tbh", "thx", "ty", "vibe", "vibes", "wanna", "yess",
    "yesss", "yo",
];

pub static BEHAVIOR_EMOJI_RANGES: &'static [(i64, i64)] = &[
    (127744, 129791),
    (9728, 10175),
    (11008, 11263),
    (8592, 8703),
    (10084, 10084),
    (65039, 65039),
];

pub static BEHAVIOR_COUNTER_KEYS: &'static [&'static str] = &[
    "messages_total",
    "chars_total",
    "caps_messages",
    "emoji_messages",
    "question_messages",
    "casual_messages",
    "answer_yes",
    "answer_no",
    "answer_defer",
    "answer_exit",
    "practice_start",
    "practice_pass",
    "practice_fail",
    "generation_boomer",
    "generation_gen_x",
    "generation_millennial",
    "generation_gen_z",
    "generation_gen_alpha",
];

pub static BEHAVIOR_MIN_MESSAGES_FOR_VOICE: i64 = 3;

pub static BEHAVIOR_CASUAL_RATIO_THRESHOLD: f64 = 0.3;

pub static BEHAVIOR_EMOJI_RATIO_THRESHOLD: f64 = 0.25;

pub static BEHAVIOR_MIN_ANSWERS_FOR_OFFERS: i64 = 4;

pub static BEHAVIOR_LIKES_OFFERS_RATIO: f64 = 0.6;

pub static BEHAVIOR_GENTLE_PACING_DEFERS: i64 = 2;

pub static BEHAVIOR_GENTLE_MIN_ANSWERS: i64 = 6;

pub static BEHAVIOR_REVISIT_THRESHOLD: i64 = 2;
