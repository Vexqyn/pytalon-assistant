//! Static data ported from `static_database/memory_settings.py`.
//!
//! Contents match the Python 2.3.01 database exactly. The sets are ported whole,
//! including ones the engine does not read yet, so the data stays comparable to
//! the reference the Rust port was verified against.
#![allow(clippy::all, dead_code)]

pub static MEMORY_FOLDER_NAME: &'static str = "Pytalon_Memory";

pub static STORE_FOLDER_NAME: &'static str = "store";

pub static PROFILE_FILE: &'static str = "learner_profile.json";

pub static LONG_TERM_FILE: &'static str = "long_term_memory.json";

pub static EXPORT_FILE: &'static str = "memory_report.txt";

pub static SESSION_FOLDER_NAME: &'static str = "session_snapshots";

pub static SCHEMA_VERSION: i64 = 1;

pub static _BOX_STYLE_HINTS: &'static [&'static str] = &[
    "admin",
    "box",
    "detailed",
    "dump",
    "full",
    "fullreport",
    "report",
    "stat",
    "stats",
];

pub static _PATH_ASK_HINTS: &'static [&'static str] =
    &["dir", "directory", "folder", "location", "path", "where"];

pub static _EXPORT_ASK_HINTS: &'static [&'static str] = &[
    "export",
    "memory_report",
    "memoryreport",
    "reportfile",
    "savefile",
    "savetofile",
    "writetofile",
];

pub static _EXPORT_OFFER_LINE: &'static str =
    "   • You can export your own memory as a report — just tell me and I will do it for you.";

pub static _EXPORT_OFFER_EXAMPLE: &'static str =
    "   • Example: say \"export memory\" or \"export my memory as a report\".";

pub static _RENAME_PREFIXES: &'static [&'static str] = &[
    "call me ",
    "name me ",
    "rename me to ",
    "rename me ",
    "change my name to ",
    "change my name ",
    "my name is ",
    "my name's ",
];

pub static _RENAME_SKIP_WORDS: &'static [&'static str] = &[
    "anything",
    "confused",
    "don't",
    "done",
    "dont",
    "fine",
    "good",
    "here",
    "learning",
    "maybe",
    "no",
    "nobody",
    "not",
    "nothing",
    "ok",
    "okay",
    "ready",
    "someone",
    "something",
    "stuck",
    "unsure",
    "what",
    "whatever",
    "who",
];

pub static _RENAME_UNCERTAIN_PHRASES: &'static [&'static str] = &[
    "do not know",
    "don't know",
    "dont know",
    "dunno",
    "i don't know",
    "i dont know",
    "idk",
    "no idea",
    "no ideas",
    "no name",
    "none",
    "not sure",
    "not sure about",
    "not sure man",
    "not sure yet",
    "nothing yet",
    "still deciding",
];
