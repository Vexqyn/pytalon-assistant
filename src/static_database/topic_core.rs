//! Static data ported from `static_database/topic_core.py`.
//!
//! Contents match the Python 2.3.01 database exactly. The sets are ported whole,
//! including ones the engine does not read yet, so the data stays comparable to
//! the reference the Rust port was verified against.
#![allow(clippy::all, dead_code)]

pub static SIMPLE_RESPONSES: &'static [&'static str] = &[
    "yes", "y", "no", "n", "ok", "okay", "exit", "e", "quit", "bye", "yeah", "yep", "nope", "nah",
    "sure", "fine", "done", "stop", "hmm", "huh", "what", "wait", "continue", "next", "alright",
    "go", "start", "begin", "skip", "back", "more", "repeat", "again", "later", "now", "ready",
    "pause", "resume", "teach", "learn", "show", "tell", "help", "menu", "topics",
];

pub static QUESTION_WORDS: &'static [&'static str] = &[
    "what", "how", "why", "when", "where", "who", "which", "can", "is", "are", "do", "does",
    "should", "could", "would", "will", "whose", "whom", "whether", "shall", "may", "might",
    "must", "explain", "describe", "define", "clarify",
];

pub static PYTHON_TERMS: &'static [&'static str] = &[
    "python",
    "function",
    "variable",
    "relational operator",
    "assignment operator",
    "logical operator",
    "type conversion",
    "input function",
    "comments",
    "strings",
    "programming",
    "coding",
    "data types",
    "conditional statements",
    "if statement",
    "else statement",
    "elif statement",
    "nested conditionals",
    "Indexing & Slicing",
    "Strings Operations",
    "Strings Formating",
    "indexing & slicing",
    "strings operations",
    "strings formatting",
    "indexing",
    "slicing",
    "formatting",
    "operators",
    "expressions",
    "statements",
    "syntax",
    "indentation",
    "whitespace",
    "keywords",
    "identifiers",
    "literals",
    "booleans",
    "none",
    "numbers",
    "integers",
    "floats",
    "characters",
    "sequences",
    "iteration",
    "recursion",
    "scope",
    "namespaces",
    "modules",
    "packages",
    "libraries",
    "imports",
    "builtins",
    "standard library",
];

pub static COMMAND_PREFIXES: &'static [&'static str] = &[
    "/", "\\", "!", "@", "#", "$", "%", "^", "&", "*", ">", ":", ";", "|", "~", "?", "-", "+", ".",
];
