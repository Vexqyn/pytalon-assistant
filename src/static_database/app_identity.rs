//! Static data ported from `static_database/app_identity.py`.
//!
//! Contents match the Python 2.3.01 database exactly. The sets are ported whole,
//! including ones the engine does not read yet, so the data stays comparable to
//! the reference the Rust port was verified against.
#![allow(clippy::all, dead_code)]

pub static NAME: &'static str = "Pytalon";

pub static VERSION: &'static str = "2.3.01";

pub static CATEGORY: &'static str = "Native Rust Development Phase";

pub static DESCRIPTION: &'static str = "I'm a fully customizable, plugin-powered Python terminal assistant built to adapt to you.\n\n   - Extend, configure, and shape it your way. Dependency-free & rule-based. \n   - Transparent, and local-first & Non-AI, no cloud, no black boxes & Apache-2.0-licensed. \n   - Learn Python through hands-on practice tailored to your pace and learning style as plugin.";

pub static TOPICS: &'static [(&'static str, &'static str)] = &[
    ("1", "Hello World"),
    ("2", "Functions"),
    ("3", "Variables"),
    ("4", "Relational operators"),
    ("5", "Assignment operators"),
    ("6", "Logical operators"),
    ("7", "Type conversion"),
    ("8", "Input function"),
    ("9", "Comments in Python"),
    ("10", "Strings in Python"),
    ("11", "Data types in Python"),
    ("12", "Conditional statements"),
    ("13", "Lists in Python"),
];
