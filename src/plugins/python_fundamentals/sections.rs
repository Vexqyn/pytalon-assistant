//! The shared shape of a sub-topic menu (strings, conditionals, lists).
//!
//! Each section offers numbered parts, a full run, a review prompt for parts
//! already seen, and one practice session at the end.

use crate::app::interactive::offer_practice;
use crate::app::reply::print_global_separator;
use crate::assistant::{get_global_menu_choice, get_global_valid_input};
use crate::console;

pub struct Section {
    /// Lesson printed above the menu (the topic's own introduction).
    pub heading: &'static [&'static str],
    /// What the section is, printed after the heading separator.
    pub intro: &'static str,
    pub menu_heading: &'static str,
    pub menu_items: &'static [&'static str],
    pub prompt: &'static str,
    pub low: i64,
    pub high: i64,
    /// Number of "all topics" (a full run), if the section has one.
    pub all_choice: &'static str,
    pub all_done: &'static str,
    pub all_lessons: fn(),
    pub lessons: &'static [(&'static str, fn())],
    pub quit_choice: &'static str,
    pub quit_line: &'static str,
    pub continue_prompt: &'static str,
    pub practice_prompt: &'static str,
    pub practice_topic: &'static str,
    pub practice_success: &'static str,
}

pub fn run(section: &Section) {
    for line in section.heading {
        console::say(line);
    }
    print_global_separator();
    if !section.intro.is_empty() {
        console::say(section.intro);
    }

    let mut topics_learned: Vec<&'static str> = Vec::new();

    loop {
        console::say(section.menu_heading);
        for item in section.menu_items {
            console::say(item);
        }

        let topic_choice = get_global_menu_choice(section.prompt, section.low, section.high);

        if topic_choice == "exit" {
            console::say("\n✅ Returning to main menu...");
            return;
        }

        if topic_choice == section.quit_choice {
            console::say(section.quit_line);
            break;
        }

        if topics_learned.contains(&topic_choice.as_str()) && topic_choice != section.all_choice {
            let review = get_global_valid_input(&format!(
                "\n🔹 You've already learned topic {}. Review it again? (yes/no): ",
                topic_choice
            ));
            if review == "no" {
                continue;
            }
        }

        if topic_choice == section.all_choice {
            (section.all_lessons)();
            print_global_separator();
            console::say(section.all_done);
            print_global_separator();
            break;
        }

        if let Some((id, lesson)) = section
            .lessons
            .iter()
            .find(|(id, _)| *id == topic_choice.as_str())
        {
            lesson();
            if !topics_learned.contains(id) {
                topics_learned.push(id);
            }
        }

        let continue_learning = get_global_valid_input(section.continue_prompt);
        if continue_learning == "exit" {
            console::say(section.quit_line);
            return;
        }
        if continue_learning == "no" {
            console::say(section.quit_line);
            break;
        }
    }

    offer_practice(
        section.practice_prompt,
        section.practice_topic,
        section.practice_success,
    );
}
