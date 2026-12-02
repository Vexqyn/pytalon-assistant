//! Static data ported from `static_database/intent_settings.py`.
//!
//! Contents match the Python 2.3.01 database exactly. The sets are ported whole,
//! including ones the engine does not read yet, so the data stays comparable to
//! the reference the Rust port was verified against.
#![allow(clippy::all, dead_code)]

pub static PROTECTED_TOPIC_WORDS: &'static [&'static str] = &[
    "bye", "exit", "hello", "help", "hey", "hi", "how", "no", "ok", "okay", "quit", "sure",
    "thank", "thanks", "what", "when", "where", "which", "who", "why", "yes",
];

pub static SOCIAL_INTENTS: &'static [&'static str] = &["greeting"];

pub static SUBSTANTIVE_INTENTS: &'static [&'static str] = &[
    "clarification",
    "confusion",
    "general_question",
    "help_request",
    "practice_request",
    "topic_request",
];

pub static CONVERSATION_INTENTS: &'static [&'static str] = &[
    "clarification",
    "confusion",
    "defer",
    "farewell",
    "gratitude",
    "greeting",
    "small_talk",
];

pub static HIGH_PRIORITY_INTENTS: &'static [&'static str] = &[
    "clarification",
    "defer",
    "general_question",
    "gratitude",
    "small_talk",
];

/// Casual chit-chat with Pytalon itself — chatting, not asking for a lesson.
pub static SMALL_TALK_PATTERNS: &'static [&'static str] = &[
    "anything new",
    "what's new with you",
    "whats new with you",
    "what is new with you",
    "how are you",
    "how're you",
    "how are things",
    "how's it going",
    "hows it going",
    "how is it going",
    "how have you been",
    "how you been",
    "how's your day",
    "hows your day",
    "how is your day",
    "how's life",
    "hows life",
    "how is life",
    "what are you up to",
    "what you up to",
    "are you busy",
    "you good",
    "you okay",
    "you alright",
    "are you okay",
    "are you alright",
    "long time no see",
    "miss me",
    "what's on your mind",
    "whats on your mind",
];

pub static CONF_YES_NO: f64 = 0.95;

pub static CONF_DEFER: f64 = 0.85;

pub static CONF_GREETING: f64 = 0.9;

pub static CONF_FAREWELL: f64 = 0.9;

pub static CONF_GRATITUDE: f64 = 0.9;

pub static CONF_CONFUSION: f64 = 0.8;

pub static CONF_PRACTICE: f64 = 0.8;

pub static CONF_HELP: f64 = 0.8;

pub static CONF_HELP_BOOST: f64 = 0.95;

pub static CONF_GENERIC_PYTHON: f64 = 0.85;

pub static CONF_GENERAL_QUESTION: f64 = 0.7;

pub static CONF_UNCERTAIN: f64 = 0.75;

pub static CONF_REPEAT: f64 = 0.85;

pub static CONF_CLARIFICATION: f64 = 0.8;

pub static CONF_MEMORY: f64 = 0.95;

pub static CONF_MEMORY_SHORT: f64 = 0.9;

pub static CONF_TOPIC_FALLBACK: f64 = 0.7;

pub static CONF_TOPIC_KEYWORD: f64 = 0.7;

pub static CONF_SMALL_TALK: f64 = 0.9;

pub static NATURAL_EXIT_PHRASES: &'static [&'static str] = &[
    "i want to exit",
    "i wanna exit",
    "i want to leave",
    "i wanna leave",
    "i need to leave",
    "let me out",
    "get me out",
    "let me go",
    "i want to quit",
    "i wanna quit",
    "i need to go",
    "time to go",
];

pub static TOPIC_MENU_PHRASES: &'static [&'static str] = &[
    "show topics",
    "show topic",
    "list topics",
    "topics list",
    "topic menu",
    "topics menu",
    "open topics",
    "view topics",
    "topics please",
    "all topics",
    "what topics can",
    "what topics do you",
    "show me topics",
    "show me the topics",
];

pub static MEMORY_ASK_WORDS: &'static [&'static str] = &[
    "check",
    "describe",
    "drop",
    "explain",
    "give",
    "hit",
    "know",
    "open",
    "profile",
    "read",
    "recall",
    "remember",
    "save",
    "saved",
    "show",
    "stats",
    "sum",
    "summarize",
    "tell",
    "view",
    "what",
    "what's",
    "whats",
    "who",
];

pub static TEACH_REQUEST_MARKERS: &'static [&'static str] = &[
    "teach",
    "teaching",
    "learn",
    "learning",
    "lesson",
    "lessons",
    "class",
    "course",
    "tutorial",
    "study",
    "practice",
    "exercise",
    "walk me",
    "explain to",
    "show me how",
    "get into",
    "dive in",
    "start the lesson",
];
