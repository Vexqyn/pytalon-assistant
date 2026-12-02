//! The introduction and the opening conversation. Ported from `intro.py`.

use crate::assistant::behavior;
use crate::assistant::intent::{detect_conversation_intent, render_recovery};
use crate::assistant::text::assistant_reply;
use crate::console;
use crate::memory::context;
use crate::static_database as data;
use crate::static_database::app_identity::{CATEGORY, DESCRIPTION, NAME, VERSION};

use super::catalog::show_catalog;
use super::reply::DEFER_OPENING;

/// Print Pytalon's introduction — only place this text lives.
pub fn print_introduction() {
    // Leave a blank line so the banner is not glued to the shell's own output
    // (for example cargo's "Running `target\debug\pytalon.exe`" line).
    if console::is_interactive() {
        console::say("");
    }
    console::say(&format!(
        "{}, version {}, category: {}. \n{}",
        NAME, VERSION, CATEGORY, DESCRIPTION
    ));
}

fn print_identity_clarification() {
    let message = format!(
        "\n🤖 I'm {}, version {}!\n   {}\n   I can teach you Python basics like:\n   • Variables and data types\n   • Functions and control flow\n   • Strings, lists, and more\n   What would you like to start with?",
        NAME, VERSION, DESCRIPTION
    );
    console::say(&message);
    context::add_message_to_history("Pytalon", &message);
}

fn print_generic_clarification() {
    let message = format!(
        "\n🤖 I'm {}, your Python assistant! I can walk you through basics like variables, functions, and more.\n   What would you like to start with?",
        NAME
    );
    console::say(&message);
    context::add_message_to_history("Pytalon", &message);
}

fn reply_and_remember(message: &str) {
    assistant_reply(message);
    context::add_message_to_history("Pytalon", message);
}

enum Action {
    Continue,
    Break,
    Exit,
}

struct OpeningState {
    retry_count: i64,
    topic_choice: Option<String>,
}

fn handle_yes_no_opening(intent: &crate::assistant::intent::Intent) -> Action {
    match intent.answer.as_deref() {
        Some("yes") => {
            reply_and_remember(
                "\n🤖 Wonderful! What would you like to do? You can:\n   • Tell me a topic (e.g., 'teach me variables')\n   • Ask a question (e.g., 'what is a function?')\n   • Type 'show topics' to see the full list.",
            );
            Action::Continue
        }
        Some("no") => {
            reply_and_remember(
                "\n🤖 No problem! Take your time.\n   • Tell me a topic when you're ready\n   • Or type 'show topics' to browse the list",
            );
            Action::Continue
        }
        Some("exit") => Action::Exit,
        _ => Action::Continue,
    }
}

fn dispatch_intent(
    user_response: &str,
    intent: &crate::assistant::intent::Intent,
    state: &mut OpeningState,
) -> Action {
    // Menu phrases like "show topics" also match help patterns, but the learner
    // wants the catalog, not the generic capability blurb. Break so the loop
    // falls through to `show_catalog`.
    let lowered = user_response.to_lowercase();
    if data::intent_settings::TOPIC_MENU_PHRASES
        .iter()
        .any(|phrase| lowered.contains(phrase))
    {
        return Action::Break;
    }

    match intent.intent.as_str() {
        "memory_request" => {
            crate::memory::store::handle_memory_ask(&user_response.to_lowercase());
            Action::Continue
        }
        "memory_manage" => {
            console::say(
                "\nI only autosave your name and learning progress on this computer. Ask \"what do you remember?\" to see what's saved.",
            );
            Action::Continue
        }
        "farewell" => Action::Exit,
        "greeting" => {
            reply_and_remember(
                "\n🤖 Hey! Great to see you! Ready to learn some Python? Let's dive in!",
            );
            Action::Continue
        }
        "topic_request" => {
            if let Some(topic) = intent.topic.as_deref() {
                if let Some(number) = data::topic_number(topic) {
                    console::say(&format!("\n🎯 Let's jump straight into {}!", topic));
                    state.topic_choice = Some(number.to_string());
                    context::set_state("topic");
                } else {
                    console::say(
                        "\n🤖 I'm not sure about that topic. Here's what I can teach you:",
                    );
                }
            } else {
                console::say("\n🤖 I'm not sure about that topic. Here's what I can teach you:");
            }
            Action::Break
        }
        "confusion" => {
            reply_and_remember("\n🤖 No worries! Let's start from the basics.");
            Action::Break
        }
        "general_question" => {
            context::with(|session| {
                session.first_question = Some(user_response.to_string());
                session.last_question = Some(user_response.to_string());
            });
            reply_and_remember(
                "\n🤖 Good question. I can help with Python basics — type 'show topics' or ask about a specific concept.",
            );
            Action::Continue
        }
        "yes_no" => handle_yes_no_opening(intent),
        "gratitude" => {
            reply_and_remember(
                "\n🤖 You're welcome! What would you like to learn today?\n   • Tell me a topic (e.g., 'teach me variables')\n   • Or type 'show topics' to see the full list.",
            );
            Action::Continue
        }
        "uncertain" => {
            reply_and_remember(
                "\n🤖 No pressure! When you're ready, tell me a topic or type 'show topics'.",
            );
            Action::Continue
        }
        "defer" => {
            reply_and_remember(&format!(
                "{}\n   • Type 'continue', 'ready', or \"let's go\" to resume\n   • Or type 'show topics' to browse again",
                DEFER_OPENING
            ));
            Action::Continue
        }
        "clarification" => {
            let user_lower = user_response.to_lowercase();
            if data::conversation_intents::identity_patterns
                .iter()
                .any(|pattern| user_lower.contains(pattern))
            {
                print_identity_clarification();
            } else {
                print_generic_clarification();
            }
            Action::Continue
        }
        "repeat_request" => {
            if let Some(last) = context::get_pytalon_last_response() {
                console::say("\n🤖 Sure! Here's what I said:");
                console::say(&last);
            } else {
                console::say(
                    "\n🤖 I haven't said anything yet! Ask me something or pick a topic to start!",
                );
            }
            Action::Continue
        }
        "help_request" => {
            console::say("\n🤖 I'm Pytalon — a customizable assistant. I can:");
            console::say("   • Chat with you about anything");
            console::say("   • Remember your progress and profile (type 'what do you remember?')");
            console::say("   • Teach Python as a plugin when you ask (type 'show topics')");
            console::say("   • Adapt to your style as we talk");
            Action::Continue
        }
        "practice_request" => {
            console::say("\n🤖 Pick a topic to practice — type 'show topics' or a topic name.");
            Action::Continue
        }
        "small_talk" => {
            let reply = match intent.answer.as_deref() {
                Some(answer) => answer.to_string(),
                None => intent
                    .recovery
                    .as_ref()
                    .map(render_recovery)
                    .unwrap_or_else(|| "\n🤖 I'm here! What's on your mind?".to_string()),
            };
            reply_and_remember(&reply);
            Action::Continue
        }
        _ => {
            if let Some(recovery) = &intent.recovery {
                if !recovery.text.as_deref().unwrap_or("").is_empty() || !recovery.kind.is_empty() {
                    reply_and_remember(&render_recovery(recovery));
                    return Action::Continue;
                }
            }
            console::say(
                "\n🤖 I'm not sure how to help with that yet. Try a topic name or type 'show topics'.",
            );
            Action::Continue
        }
    }
}

/// Run the conversational opening loop.
pub fn get_initial_topic_choice() -> String {
    context::set_state("greeting");

    let opening_prompt = format!("\n{}", behavior::session_opening_line());
    console::say(&opening_prompt);

    context::set_state("menu");

    let max_retries = 2;
    let mut state = OpeningState {
        retry_count: 0,
        topic_choice: None,
    };

    loop {
        let user_response = console::ask("\n🔹 You: ");
        context::add_message_to_history("user", &user_response);
        context::observe_input(&user_response);
        let user_lower = user_response.to_lowercase();

        if data::conversation_intents::last_response_patterns
            .iter()
            .any(|pattern| user_lower.contains(pattern))
        {
            if let Some(last) = context::get_pytalon_last_response() {
                console::say(&format!("\n📃 My last response was: {}", last));
            } else {
                console::say(
                    "\n🤖 I haven't said anything yet! Ask me something or pick a topic to start!",
                );
            }
            continue;
        }

        if let Some(new_name) = crate::memory::store::try_extract_rename(&user_response) {
            let (_profile, message) = crate::memory::store::rename_learner(&new_name);
            console::say(&format!("\n{}", message));
            console::say("💬 Ask me \"what do you remember?\" anytime to see your profile.");
            state.retry_count = 0;
            continue;
        }

        let profile = behavior::get_style_profile();
        let intent = detect_conversation_intent(&user_response, Some(&profile));

        if intent.intent == "empty" || intent.intent == "unrecognized" {
            state.retry_count += 1;
            if state.retry_count >= max_retries {
                console::say("\n🤖 No worries! Ask me anything, or type 'help' to see options.");
                state.retry_count = 0;
            }
            continue;
        }

        state.retry_count = 0;

        match dispatch_intent(&user_response, &intent, &mut state) {
            Action::Exit => return "exit".to_string(),
            Action::Break => break,
            Action::Continue => {}
        }
    }

    if let Some(choice) = state.topic_choice {
        context::set_state("topic");
        return choice;
    }

    context::set_state("menu");
    let topic_choice = show_catalog("Which topic would you like to start with?");

    if topic_choice == "exit" {
        return "exit".to_string();
    }

    context::set_state("topic");
    topic_choice
}
