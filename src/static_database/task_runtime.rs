//! Static data ported from `static_database/practice_runtime.py`.
//!
//! Contents match the Python 2.3.01 database exactly. The sets are ported whole,
//! including ones the engine does not read yet, so the data stays comparable to
//! the reference the Rust port was verified against.
#![allow(clippy::all, dead_code)]

pub static CODE_END_TOKENS: &'static [&'static str] = &[
    "dn",
    "don",
    "done",
    "doned",
    "donee",
    "dun",
    "end",
    "fin",
    "finish",
    "finnish",
    "finsih",
    "send",
    "submit",
    "that's all",
    "thats all",
];

pub static EXIT_TOKENS: &'static [&'static str] =
    &["bye", "cancel", "enough", "exit", "leave", "quit", "stop"];

pub static EXIT_PHRASES: &'static [&'static str] = &[
    "i want to exit",
    "i wanna exit",
    "let me out",
    "get me out",
    "exit practice",
    "leave practice",
    "i want to leave",
    "i want to quit",
    "i wanna leave",
    "skip practice",
    "i am done",
    "im done",
    "not now",
    "take a break",
    "i need a break",
    "i want a break",
    "let me go",
];

pub static MAX_EMPTY_SUBMISSIONS: i64 = 4;

pub static ANSWER_TOKENS: &'static [&'static str] = &[
    "defer", "nah", "no", "nope", "not now", "ok", "okay", "skip", "sure", "yeah", "yep", "yes",
    "yup",
];

pub static BLOCKED_CALLS: &'static [&'static str] = &[
    "__import__",
    "breakpoint",
    "compile",
    "delattr",
    "eval",
    "exec",
    "exit",
    "getattr",
    "globals",
    "help",
    "locals",
    "memoryview",
    "open",
    "quit",
    "setattr",
    "vars",
];

pub static BLOCKED_ATTRIBUTES: &'static [&'static str] = &[
    "__bases__",
    "__builtins__",
    "__class__",
    "__closure__",
    "__code__",
    "__delattr__",
    "__getattribute__",
    "__globals__",
    "__import__",
    "__setattr__",
    "__subclasses__",
];
