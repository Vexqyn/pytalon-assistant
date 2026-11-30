//! Static data ported from `static_database/emoji_database.py`.
//!
//! Contents match the Python 2.3.01 database exactly. The sets are ported whole,
//! including ones the engine does not read yet, so the data stays comparable to
//! the reference the Rust port was verified against.
#![allow(clippy::all, dead_code)]

pub static EMOJI_BY_GENERATION: &'static [(
    &'static str,
    &'static [(&'static str, &'static [&'static str])],
)] = &[
    (
        "boomer",
        &[
            ("greeting", &["👋"]),
            ("laughter", &["😂"]),
            ("sadness", &["😢"]),
            ("approval", &["👍"]),
            ("surprise", &["😮"]),
            ("love", &["❤️"]),
            ("sarcasm", &["🙄"]),
            ("encouragement", &["💪"]),
            ("celebration", &["🎉"]),
        ],
    ),
    (
        "gen_x",
        &[
            ("greeting", &["👋", "🤙"]),
            ("laughter", &["😂", "🤣"]),
            ("sadness", &["😢"]),
            ("approval", &["👍", "🙌"]),
            ("surprise", &["😲"]),
            ("love", &["❤️", "💕"]),
            ("sarcasm", &["🙄"]),
            ("encouragement", &["💪"]),
            ("celebration", &["🎉", "🍾"]),
        ],
    ),
    (
        "millennial",
        &[
            ("greeting", &["👋", "🙌"]),
            ("laughter", &["😂", "🤣"]),
            ("sadness", &["😢", "😭"]),
            ("approval", &["👍", "🙌"]),
            ("surprise", &["😮", "😱"]),
            ("love", &["❤️", "💖"]),
            ("sarcasm", &["🙄"]),
            ("encouragement", &["💪", "✨"]),
            ("celebration", &["🎉", "🥂"]),
        ],
    ),
    (
        "gen_z",
        &[
            ("greeting", &["👋", "🤙", "💅"]),
            ("laughter", &["💀", "😭", "🤣"]),
            ("sadness", &["😢", "🫠"]),
            ("approval", &["👍", "🔥", "💅"]),
            ("surprise", &["😮", "👁️👄👁️"]),
            ("love", &["🫶", "❤️", "💖"]),
            ("sarcasm", &["🤡", "💅", "🧍"]),
            ("encouragement", &["💪", "✨", "🫡"]),
            ("celebration", &["🎉", "🪦", "🔥"]),
        ],
    ),
    (
        "gen_alpha",
        &[
            ("greeting", &["👋", "🦄"]),
            ("laughter", &["🤣", "😆"]),
            ("sadness", &["😢"]),
            ("approval", &["👍", "🔥"]),
            ("surprise", &["😮", "🤯"]),
            ("love", &["❤️", "💜"]),
            ("sarcasm", &["🙃"]),
            ("encouragement", &["💪", "🌟"]),
            ("celebration", &["🎉", "🎊"]),
        ],
    ),
];

pub static EMOJI_MEANING: &'static [(&'static str, &'static [(&'static str, &'static str)])] = &[
    (
        "😂",
        &[
            ("millennial", "laughter"),
            ("gen_z", "old-fashioned laughter"),
        ],
    ),
    (
        "💀",
        &[
            ("gen_z", "I'm dead (laughter)"),
            ("millennial", "exhaustion"),
        ],
    ),
    ("😭", &[("gen_z", "laughter"), ("millennial", "sadness")]),
    ("🤡", &[("gen_z", "mockery")]),
    ("🫶", &[("gen_z", "warmth")]),
    ("🧍", &[("gen_z", "awkwardness")]),
    ("👁️👄👁️", &[("gen_z", "shock")]),
    ("🪦", &[("gen_z", "I'm dead (emphasis)")]),
    ("💅", &[("gen_z", "sarcasm")]),
];

pub static GENERATION_STYLE_EMOJI: &'static [(&'static str, &'static str)] = &[
    ("boomer", "👋"),
    ("gen_x", "🤙"),
    ("millennial", "🙌"),
    ("gen_z", "🔥"),
    ("gen_alpha", "🦄"),
];

pub static EMOJI_EMOTION: &'static [(&'static str, &'static str)] = &[
    ("💀", "amusement"),
    ("😭", "sadness"),
    ("🤣", "amusement"),
    ("😂", "amusement"),
    ("😊", "happiness"),
    ("😄", "happiness"),
    ("🙂", "happiness"),
    ("🎉", "happiness"),
    ("😢", "sadness"),
    ("😔", "sadness"),
    ("💔", "sadness"),
    ("😡", "anger"),
    ("😠", "anger"),
    ("🤬", "anger"),
    ("🤔", "confusion"),
    ("😵", "confusion"),
    ("😵‍💫", "confusion"),
    ("👍", "approval"),
    ("🔥", "approval"),
    ("✨", "approval"),
    ("🙌", "approval"),
    ("🙏", "gratitude"),
    ("❤️", "love"),
    ("💖", "love"),
    ("🫶", "love"),
    ("💅", "sarcasm"),
    ("🤡", "mockery"),
    ("🧍", "awkwardness"),
    ("🫠", "exhaustion"),
    ("👀", "curiosity"),
    ("👁️👄👁️", "shock"),
    ("😎", "confidence"),
    ("🤩", "excitement"),
    ("🥰", "love"),
    ("😋", "happiness"),
    ("😆", "amusement"),
    ("🤪", "amusement"),
    ("😅", "amusement"),
];

pub static GENERATION_MARKERS: &'static [(&'static str, &'static [&'static str])] = &[
    (
        "gen_z",
        &[
            "lol", "lmao", "ngl", "fr", "frfr", "lowkey", "highkey", "sus", "cap", "bet", "vibe",
            "vibes", "slay", "rizz", "gyat", "skibidi", "sigma", "no cap", "deadass", "ong",
        ],
    ),
    (
        "millennial",
        &[
            "lol", "lmao", "rofl", "tbh", "omg", "yolo", "fomo", "adulting", "basic", "squad",
            "goals",
        ],
    ),
    (
        "gen_x",
        &["whatever", "as if", "talk to the hand", "booyah"],
    ),
];
