//! Shared output helpers.

use crate::console;

/// A visual break between teaching sections.
pub fn print_global_separator() {
    console::say(&format!("\n{}", "=".repeat(50)));
    console::flush();
}

/// Announce that the learner is switching to another topic.
pub fn announce_switch(topic: &str) {
    console::say(&format!("\n🎯 Switching to {}!", topic));
}

/// The opening line of the "paused" message, shared by the three defer paths.
pub const DEFER_OPENING: &str =
    "\n🤖 No problem! Take your time — I'll be here when you're ready.";
