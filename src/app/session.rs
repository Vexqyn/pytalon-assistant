//! The application flow: main menu → teach → farewell. Ported from
//! `learning.py`.

use crate::assistant::behavior::softened_prompt;
use crate::assistant::get_global_valid_input;
use crate::console;
use crate::memory::context;
use crate::memory::store;
use crate::plugins;
use crate::static_database as data;

use super::catalog::show_catalog;
use super::reply::{announce_switch, print_global_separator, DEFER_OPENING};

/// Map yes/no/defer/exit/topic answers for the teach prompt.
fn handle_topic_switch(answer: &str, current_choice: &str) -> (String, Option<String>) {
    if answer == "exit" {
        return ("exit".to_string(), None);
    }

    if answer == "no" {
        let current = data::topic_name(current_choice).unwrap_or("");
        console::say(&format!("\n🔹 Okay, skipping {}.", current));
        context::set_state("menu");
        let next_choice = show_catalog("Which topic would you like instead?");
        if next_choice == "exit" {
            return ("exit".to_string(), None);
        }
        return ("skip".to_string(), Some(next_choice));
    }

    if answer == "defer" {
        console::say(DEFER_OPENING);
        console::say("   • Type 'continue', 'ready', or \"let's go\" to resume this topic");
        console::say("   • Or type 'show topics' to browse other topics");
        store::remember_defer();
        return ("defer".to_string(), Some(current_choice.to_string()));
    }

    if let Some(number) = data::topic_number(answer) {
        announce_switch(answer);
        context::set_pending_topic(None);
        return ("continue".to_string(), Some(number.to_string()));
    }

    ("continue".to_string(), Some(current_choice.to_string()))
}

/// Map answers after a lesson: switch / menu / exit / defer.
fn handle_learn_more_answer(answer: &str, current_choice: &str) -> (String, Option<String>) {
    if answer == "exit" {
        return ("exit".to_string(), None);
    }
    if answer == "no" {
        return ("exit".to_string(), None);
    }
    if answer == "defer" {
        console::say(DEFER_OPENING);
        console::say("   • Type 'continue', 'ready', or \"let's go\" to resume");
        console::say("   • Or type 'show topics' to browse topics");
        store::remember_defer();
        return ("defer".to_string(), Some(current_choice.to_string()));
    }
    if let Some(number) = data::topic_number(answer) {
        announce_switch(answer);
        context::set_pending_topic(None);
        return ("switch".to_string(), Some(number.to_string()));
    }
    ("menu".to_string(), Some(current_choice.to_string()))
}

/// Main session loop: ask → teach → continue/exit.
pub fn run_session_loop(mut topic_choice: String) {
    loop {
        let selected_topic = data::topic_name(&topic_choice).unwrap_or("").to_string();
        console::say(&format!(
            "\n🎯 Excellent choice! You selected: {}",
            selected_topic
        ));

        let prompt_text = softened_prompt(&format!(
            "\n🔹 Would you like me to teach you about {}? (yes/no/not now/exit): ",
            selected_topic
        ));
        let learn_topic = get_global_valid_input(&prompt_text);

        let (action, next_choice) = handle_topic_switch(&learn_topic, &topic_choice);
        if action == "exit" {
            return;
        }
        if let Some(choice) = next_choice {
            topic_choice = choice;
        }
        if action == "skip" || action == "defer" {
            continue;
        }

        let selected_topic = data::topic_name(&topic_choice).unwrap_or("").to_string();
        console::say(&format!("\n📖 Teaching {}...", selected_topic));
        context::set_state("topic");
        context::mark_topic_taught(&selected_topic);
        store::remember_topic_taught(&selected_topic);

        plugins::host().teach(&selected_topic);

        if let Some(pending) = context::get_pending_topic() {
            context::set_pending_topic(None);
            if let Some(number) = data::topic_number(&pending) {
                announce_switch(&pending);
                topic_choice = number.to_string();
                continue;
            }
        }

        context::set_state("menu");
        print_global_separator();
        let learn_more = get_global_valid_input(
            "\n🔹 Would you like to learn another topic? (yes/no/not now/exit): ",
        );

        let (action, next_choice) = handle_learn_more_answer(&learn_more, &topic_choice);
        if let Some(choice) = next_choice {
            topic_choice = choice;
        }
        match action.as_str() {
            "exit" => return,
            "defer" => continue,
            "switch" => continue,
            _ => {}
        }

        let choice = show_catalog("Which topic would you like to learn next?");
        if choice == "exit" {
            return;
        }
        topic_choice = choice;
    }
}

/// Celebrate the session and show a short goodbye memory line.
pub fn print_farewell_message() {
    context::set_state("done");
    print_global_separator();

    if store::has_new_practice_this_session() {
        console::say("Nice work practicing this session! 🐍 Keep it up.");
    } else {
        console::say("Thanks for stopping by! You can come back anytime. 🐍");
    }
    print_global_separator();

    save_and_say_goodbye("done");
}

/// Persist the session and print the goodbye memory line.
fn save_and_say_goodbye(last_state: &str) {
    store::remember_session_end(
        context::get_learned_topics(),
        last_state,
        Some(context::get_behavior_delta()),
    );
    context::mark_behavior_persisted();
    let goodbye = store::format_memory_summary("goodbye");
    if !goodbye.is_empty() {
        console::say(&goodbye);
    }
}

/// The whole session: intro → memory welcome → teaching loop → goodbye.
pub fn run() {
    super::intro::print_introduction();

    if let Err(error) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        store::ensure_learner_profile();
        let welcome = store::build_welcome_summary();
        if !welcome.is_empty() {
            console::say(&welcome);
        }
        store::seed_context_from_memory();
    })) {
        let message = error
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_else(|| "unknown error".to_string());
        console::say(&format!(
            "\n( I could not load saved memory this time: {} )",
            message
        ));
    }

    let topic_choice = super::intro::get_initial_topic_choice();

    if topic_choice == "exit" {
        save_and_say_goodbye("exit");
        console::exit_session(console::AppExit::Clean);
    }

    run_session_loop(topic_choice);
    print_farewell_message();
}

/// What `main` prints when the session was interrupted or ended early.
pub fn interrupted_farewell() {
    console::say(
        "\n👋 Sorry, the program got interrupted or ended, it's not your fault restart again the assistant, Goodbye!",
    );
    save_and_say_goodbye("interrupted");
}
