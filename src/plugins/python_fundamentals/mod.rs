//! The first plugin: the Python fundamentals curriculum.
//!
//! The plugin owns the 13 topics, their lessons and their practice tasks. The
//! engine only knows "a plugin has topics and can teach one".

mod conditionals;
mod lessons;
mod lessons_extra;
mod lists;
mod sections;
mod strings;

use crate::static_database::practice_specs::{find, PracticeSpec};

use super::{Plugin, Topic};

pub static TOPICS: &[Topic] = &[
    Topic {
        name: "Hello World",
    },
    Topic { name: "Functions" },
    Topic { name: "Variables" },
    Topic {
        name: "Relational operators",
    },
    Topic {
        name: "Assignment operators",
    },
    Topic {
        name: "Logical operators",
    },
    Topic {
        name: "Type conversion",
    },
    Topic {
        name: "Input function",
    },
    Topic {
        name: "Comments in Python",
    },
    Topic {
        name: "Strings in Python",
    },
    Topic {
        name: "Data types in Python",
    },
    Topic {
        name: "Conditional statements",
    },
    Topic {
        name: "Lists in Python",
    },
];

pub struct PythonFundamentals;

impl Plugin for PythonFundamentals {
    fn topics(&self) -> &'static [Topic] {
        TOPICS
    }

    fn teach(&self, topic: &str) {
        match topic {
            "Hello World" => lessons::hello_world(),
            "Functions" => lessons::functions(),
            "Variables" => lessons::variables(),
            "Relational operators" => lessons::relational_operators(),
            "Assignment operators" => lessons::assignment_operators(),
            "Logical operators" => lessons::logical_operators(),
            "Type conversion" => lessons_extra::type_conversion(),
            "Input function" => lessons_extra::input_function(),
            "Comments in Python" => lessons_extra::comments(),
            "Strings in Python" => strings::teach(),
            "Data types in Python" => lessons_extra::data_types(),
            "Conditional statements" => conditionals::teach(),
            "Lists in Python" => lists::teach(),
            _ => {}
        }
    }

    fn practice(&self, topic: &str) -> Option<&'static PracticeSpec> {
        find(topic)
    }
}
