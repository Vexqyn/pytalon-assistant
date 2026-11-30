//! Shared output helpers.

use crate::console;

/// A visual break between teaching sections.
pub fn print_global_separator() {
    console::say(&format!("\n{}", "=".repeat(50)));
    console::flush();
}
