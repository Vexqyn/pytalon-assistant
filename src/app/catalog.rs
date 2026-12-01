//! The catalog menu: the list of fields the plugins can teach.

use crate::assistant::get_global_menu_choice;
use crate::console;
use crate::static_database::TOPICS;

use super::reply::print_global_separator;

/// Show the full catalog and return the chosen number (as text) or 'exit'.
pub fn show_catalog(prompt: &str) -> String {
    print_global_separator();
    console::say("I can teach you Python basics! Here are the topics:");
    print_global_separator();

    for (number, topic) in TOPICS {
        console::say(&format!("   {}. {}", number, topic));
    }

    let mut numbers: Vec<i64> = TOPICS
        .iter()
        .filter_map(|(number, _)| number.parse::<i64>().ok())
        .collect();
    numbers.sort_unstable();
    let low = *numbers.first().unwrap_or(&1);
    let high = *numbers.last().unwrap_or(&13);

    get_global_menu_choice(
        &format!("\n🔹 {} ({}-{}/exit): ", prompt, low, high),
        low,
        high,
    )
}
