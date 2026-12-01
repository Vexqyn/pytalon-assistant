//! Input validation: ask, read a line, return a clean decision.
//! Ported from `pytalon_body/response_validators.py`.

use std::collections::HashSet;
use std::sync::LazyLock;

use crate::console;
use crate::static_database as data;
use crate::static_database::conversation_patterns::DEFER_PATTERNS;
use crate::static_database::response_followups::*;
use crate::static_database::response_phrases::*;
use crate::static_database::validator_sets::*;
use crate::static_database::validator_settings::*;

use super::text::{extract_keywords, smart_validators};

/// Intents already answered inside the recovery layer.
const CONVERSATION_ONLY_INTENTS: &[&str] = &[
    "small_talk",
    "clarify",
    "emoji",
    "greeting",
    "gratitude",
    "farewell",
    "general_question",
    "confusion",
    "uncertain",
    "defer",
    "clarification",
    "repeat_request",
    "practice_request",
];

/// Lowercase and strip punctuation so two answers can be compared directly.
pub fn canon_phrase(phrase: &str) -> String {
    super::text::words_only(phrase)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn normalize_answer(text: &str) -> String {
    canon_phrase(text)
}

fn build_set(phrases: &[&str]) -> Vec<String> {
    phrases.iter().map(|phrase| canon_phrase(phrase)).collect()
}

static YES_LIST: LazyLock<Vec<String>> = LazyLock::new(|| build_set(YES_RESPONSES));
static NO_LIST: LazyLock<Vec<String>> = LazyLock::new(|| build_set(NO_RESPONSES));
static EXIT_LIST: LazyLock<Vec<String>> = LazyLock::new(|| build_set(EXIT_RESPONSES));
static DEFER_LIST: LazyLock<Vec<String>> = LazyLock::new(|| build_set(DEFER_PATTERNS));
static YES_EXAMPLES_LIST: LazyLock<Vec<String>> =
    LazyLock::new(|| build_set(YES_EXAMPLES_RESPONSES));
static NO_EXAMPLES_LIST: LazyLock<Vec<String>> = LazyLock::new(|| build_set(NO_EXAMPLES_RESPONSES));

pub static YES_SET: LazyLock<HashSet<String>> =
    LazyLock::new(|| YES_LIST.iter().cloned().collect());
pub static NO_SET: LazyLock<HashSet<String>> = LazyLock::new(|| NO_LIST.iter().cloned().collect());
pub static EXIT_SET: LazyLock<HashSet<String>> =
    LazyLock::new(|| EXIT_LIST.iter().cloned().collect());
pub static DEFER_SET: LazyLock<HashSet<String>> =
    LazyLock::new(|| DEFER_LIST.iter().cloned().collect());
static YES_EXAMPLES_SET: LazyLock<HashSet<String>> =
    LazyLock::new(|| YES_EXAMPLES_LIST.iter().cloned().collect());
static NO_EXAMPLES_SET: LazyLock<HashSet<String>> =
    LazyLock::new(|| NO_EXAMPLES_LIST.iter().cloned().collect());

static YES_CONTAIN_PHRASES: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    let mut phrases: Vec<&'static str> = YES_SET
        .iter()
        .filter(|phrase| phrase.contains(' '))
        .map(|phrase| {
            // Recover the original spelling from the raw list, not the canonical form.
            YES_RESPONSES
                .iter()
                .find(|raw| canon_phrase(raw) == *phrase)
                .copied()
                .unwrap_or("")
        })
        .filter(|phrase| !phrase.is_empty())
        .collect();
    phrases.sort_by_key(|phrase| std::cmp::Reverse(phrase.chars().count()));
    phrases
});

fn set_contains(set: &HashSet<String>, text: &str) -> bool {
    set.contains(text)
}

pub fn user_said_no(input_text: &str) -> bool {
    let words: Vec<&str> = input_text.split_whitespace().collect();
    if data::topic_matching::NEGATION_WORDS
        .iter()
        .any(|negation| !negation.contains(' ') && words.contains(negation))
    {
        return true;
    }
    data::topic_matching::NEGATION_WORDS
        .iter()
        .any(|negation| negation.contains(' ') && input_text.contains(negation))
}

fn skip_phrase_wins(input_text: &str) -> bool {
    _SKIP_PHRASES
        .iter()
        .any(|phrase| input_text.contains(phrase))
}

fn names_other_topic(text: &str) -> bool {
    let lowered = text.to_lowercase();
    crate::static_database::TOPICS
        .iter()
        .any(|(_, name)| lowered.contains(&name.to_lowercase()))
}

fn contains_affirmative_phrase(normalized: &str) -> bool {
    if normalized.is_empty() {
        return false;
    }
    let padded = format!(" {} ", normalized);
    for phrase in YES_CONTAIN_PHRASES.iter() {
        let marker = format!(" {} ", phrase);
        if !padded.contains(&marker) {
            continue;
        }
        let without_marker = padded.replacen(&marker, " ", 1);
        let leftover: Vec<&str> = without_marker.split_whitespace().collect();
        if leftover.is_empty() {
            return true;
        }
        if leftover.iter().all(|word| _CASUAL_FILLERS.contains(word)) {
            return true;
        }
    }
    false
}

fn teach_request_means_yes(normalized: &str) -> bool {
    if normalized.is_empty() {
        return false;
    }
    if user_said_no(normalized) || skip_phrase_wins(normalized) {
        return false;
    }
    if names_other_topic(normalized) {
        return false;
    }

    let mut text = normalized;
    for prefix in _TEACH_PREFIXES {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest.trim();
            break;
        }
    }

    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() >= 2 && words[0] == "teach" && words[1] == "me" {
        let rest = words[2..].join(" ");
        if _TEACH_OK_REST.contains(&rest.as_str()) {
            return true;
        }
        if words[2..].iter().all(|word| {
            _CASUAL_FILLERS.contains(word)
                || _TEACH_OK_REST.contains(word)
                || *word == "about"
                || *word == "the"
        }) {
            return true;
        }
    }

    if let Some(position) = text.find("teach me") {
        let after = text[position + "teach me".len()..].trim();
        if after.is_empty() || _TEACH_OK_REST.contains(&after) {
            return true;
        }
        if after
            .split_whitespace()
            .all(|word| _CASUAL_FILLERS.contains(&word) || _TEACH_OK_REST.contains(&word))
        {
            return true;
        }
    }

    false
}

fn is_exit_command(normalized: &str) -> bool {
    if normalized.is_empty() {
        return false;
    }
    if set_contains(&EXIT_SET, normalized) {
        return true;
    }
    if ["e", "exit", "quit", "bye", "leave", "goodbye"].contains(&normalized) {
        return true;
    }

    let words: Vec<&str> = normalized.split_whitespace().collect();
    let first = words[0];
    if !_EXIT_FIRST_WORDS.contains(&first) {
        return false;
    }
    if words.len() == 1 {
        return true;
    }
    words[1..]
        .iter()
        .all(|word| _CASUAL_FILLERS.contains(word) || _EXIT_FIRST_WORDS.contains(word))
}

fn looks_like_simple_answer(input_text: &str) -> bool {
    let cleaned = normalize_answer(input_text);
    if cleaned.is_empty() {
        return true;
    }
    if set_contains(&YES_SET, &cleaned)
        || set_contains(&NO_SET, &cleaned)
        || set_contains(&EXIT_SET, &cleaned)
        || set_contains(&DEFER_SET, &cleaned)
    {
        return true;
    }
    if contains_affirmative_phrase(&cleaned) {
        return true;
    }
    if teach_request_means_yes(&cleaned) {
        return true;
    }
    if is_exit_command(&cleaned) {
        return true;
    }

    let words: Vec<&str> = cleaned.split_whitespace().collect();
    if words.len() > 6 {
        return false;
    }
    for word in words {
        if SIMPLE_TOKENS.contains(&word) {
            return true;
        }
        if word.starts_with("yes") || word.starts_with("yep") || word.starts_with("yeah") {
            return true;
        }
        if word.starts_with("no") && word.chars().count() <= 6 {
            return true;
        }
        if word.starts_with("cours") {
            return true;
        }
    }
    false
}

pub fn is_mixed_yes_no(input_text: &str) -> bool {
    let has_uncertain = _UNCERTAIN_TOKENS
        .iter()
        .any(|token| input_text.contains(token));
    let words: Vec<&str> = input_text.split_whitespace().collect();
    let explicit_yes = ["yes", "yeah", "yep", "yup", "sure", "ok", "okay", "y"]
        .iter()
        .any(|word| words.contains(word));
    let explicit_no = ["no", "nope", "nah", "naw", "n"]
        .iter()
        .any(|word| words.contains(word));

    if explicit_no && !explicit_yes {
        return false;
    }
    if has_uncertain && explicit_yes && explicit_no {
        return true;
    }
    if explicit_yes && explicit_no {
        return true;
    }
    false
}

fn print_mixed_clarify() {
    console::say("\n🤔 I want to get this right — I heard both yes and no.");
    console::say("   • Type 'yes' to continue with this topic");
    console::say("   • Type 'no' or 'skip' to move on");
    console::say("   • Type 'not now' if you want to pause");
}

fn wants_memory_report(text: &str) -> bool {
    let lowered = text.to_lowercase();
    ["remember", "memory", "recall", "saved", "profile", "stats"]
        .iter()
        .any(|word| lowered.contains(word))
}

fn best_similarity(user_text: &str, phrases: &[String]) -> f64 {
    let user_keywords = extract_keywords(user_text);
    let mut best: f64 = 0.0;
    for phrase in phrases {
        let score = smart_validators(user_text, phrase, &user_keywords, &extract_keywords(phrase));
        if score > best {
            best = score;
        }
    }
    best
}

fn observe_answer(answer: &str) {
    if matches!(answer, "yes" | "no" | "defer" | "exit") {
        crate::memory::context::note_event(&format!("answer_{}", answer));
    }
}

/// If the detected intent is a memory request, answer it and report that we did.
fn answered_memory_request(intent: &str, text: &str) -> bool {
    if intent == "memory_request" {
        crate::memory::store::handle_memory_ask(text);
        return true;
    }
    false
}

/// What to do after input that looks like a side request, not a plain answer.
enum SideStep {
    /// Ask the current prompt again.
    Retry,
    /// The learner asked to switch to this topic instead.
    Switch(String),
    /// Not a side request — fall through to the yes/no scoring.
    None,
}

/// Handle a side request (memory, rename, or topic switch) that arrived
/// instead of a plain yes/no answer.
fn handle_side_request(normalized: &str, raw_input: &str) -> SideStep {
    if looks_like_simple_answer(normalized) && !wants_memory_report(raw_input) {
        return SideStep::None;
    }

    let requested = super::intent::detect_conversation_intent(raw_input, None);

    if answered_memory_request(&requested.intent, raw_input) {
        return SideStep::Retry;
    }
    if let Some(new_name) = crate::memory::store::try_extract_rename(raw_input) {
        let (_profile, message) = crate::memory::store::rename_learner(&new_name);
        console::say(&format!("\n{}", message));
        return SideStep::Retry;
    }
    if requested.intent == "memory_manage" {
        console::say(
            "\nI only autosave name and progress on this computer. Say \"what do you remember?\" to view them.",
        );
        return SideStep::Retry;
    }
    if requested.intent == "topic_request" {
        if let Some(topic) = requested.topic.clone() {
            let switch_raw = console::ask(&format!(
                "\n No problem! Want to switch to {} instead? (yes/no): ",
                topic
            ))
            .trim()
            .to_lowercase();
            let switch_norm = normalize_answer(&switch_raw);
            if set_contains(&YES_SET, &switch_norm) || contains_affirmative_phrase(&switch_norm) {
                crate::memory::context::set_pending_topic(Some(&topic));
                return SideStep::Switch(topic);
            }
            return SideStep::Retry;
        }
    }
    if CONVERSATION_ONLY_INTENTS.contains(&requested.intent.as_str()) {
        return SideStep::Retry;
    }
    SideStep::None
}

/// Handle a non-numeric menu answer that is really a request (memory, help, or
/// small talk). Returns true when the loop should ask again.
fn handle_menu_request(choice: &str) -> bool {
    let intent = super::intent::detect_conversation_intent(choice, None);

    if answered_memory_request(&intent.intent, choice) {
        return true;
    }
    if intent.intent == "memory_manage" {
        console::say(
            "\nI only autosave name and progress on this computer. Say \"what do you remember?\" to view them.",
        );
        return true;
    }
    if intent.intent == "help_request" {
        console::say("\n🤖 Sure! Type a topic number below, or 'exit' to leave.");
        return true;
    }
    if CONVERSATION_ONLY_INTENTS.contains(&intent.intent.as_str()) {
        return true;
    }
    false
}

/// Read a line and resolve it to yes / no / exit, or a topic switch.
fn valid_input(prompt: &str) -> String {
    loop {
        let raw_input = console::ask(prompt).trim().to_lowercase();
        crate::memory::context::observe_input(&raw_input);

        let normalized = normalize_answer(&raw_input);

        if set_contains(&YES_SET, &normalized) {
            return "yes".to_string();
        }
        if set_contains(&NO_SET, &normalized) {
            return "no".to_string();
        }
        if set_contains(&EXIT_SET, &normalized) {
            return "exit".to_string();
        }
        if set_contains(&DEFER_SET, &normalized) {
            return "defer".to_string();
        }

        let exit_words: Vec<&str> = normalized.split_whitespace().collect();
        if !exit_words.is_empty()
            && _EXIT_FIRST_WORDS.contains(&exit_words[0])
            && exit_words.len() > 1
            && !exit_words[1..]
                .iter()
                .all(|word| _CASUAL_FILLERS.contains(word) || _EXIT_FIRST_WORDS.contains(word))
        {
            console::say("\n🤔 I heard stop/end/leave — I do not want to guess.");
            console::say("   • Type 'exit' to leave");
            console::say("   • Type 'yes' to continue this topic");
            console::say("   • Or rephrase what you meant (for example about print)");
            continue;
        }

        if is_exit_command(&normalized) {
            return "exit".to_string();
        }
        if skip_phrase_wins(&normalized) {
            return "no".to_string();
        }
        if !user_said_no(&normalized) && contains_affirmative_phrase(&normalized) {
            return "yes".to_string();
        }
        if teach_request_means_yes(&normalized) {
            return "yes".to_string();
        }

        match handle_side_request(&normalized, &raw_input) {
            SideStep::Retry => continue,
            SideStep::Switch(topic) => return topic,
            SideStep::None => {}
        }

        let compare_text = if normalized.is_empty() {
            raw_input.clone()
        } else {
            normalized.clone()
        };
        let best_yes = best_similarity(&compare_text, &YES_LIST);
        let best_no = best_similarity(&compare_text, &NO_LIST);
        let best_exit = best_similarity(&compare_text, &EXIT_LIST);
        let best_defer = best_similarity(&compare_text, &DEFER_LIST);

        let threshold = MATCH_THRESHOLD;
        let user_negated = user_said_no(&compare_text);

        if is_mixed_yes_no(&compare_text) {
            print_mixed_clarify();
            continue;
        }

        let compare_words: Vec<&str> = compare_text.split_whitespace().collect();
        let explicit_yes_word = compare_words.iter().any(|word| YES_WORDS.contains(word));
        if compare_words
            .iter()
            .any(|word| DECLINE_WORDS.contains(word))
            && !explicit_yes_word
        {
            return "no".to_string();
        }

        if best_defer >= threshold
            && best_defer > best_yes
            && best_defer > best_no
            && best_defer > best_exit
        {
            return "defer".to_string();
        }

        if best_yes >= threshold && best_no >= threshold && best_yes == best_no {
            return if user_negated {
                "no".to_string()
            } else {
                "yes".to_string()
            };
        }
        if best_yes >= threshold && best_yes > best_no && best_yes > best_exit {
            return if user_negated {
                "no".to_string()
            } else {
                "yes".to_string()
            };
        }
        if best_no >= threshold && best_no > best_exit && best_no > best_yes {
            return "no".to_string();
        }
        if best_exit >= threshold && best_exit > best_yes && best_exit > best_no {
            return "exit".to_string();
        }

        console::say("\n🤔 No worries — I want to get this right. Please answer with 'yes', 'no', or 'exit'.");
    }
}

/// Ask for a yes / no / defer / exit answer and validate it.
pub fn get_global_valid_input(prompt: &str) -> String {
    let answer = valid_input(prompt);
    observe_answer(&answer);
    answer
}

/// Read a catalog number within `min_val..=max_val`, retrying on anything else.
fn menu_choice(prompt: &str, min_val: i64, max_val: i64) -> String {
    loop {
        let choice = console::ask(prompt).trim().to_lowercase();
        crate::memory::context::observe_input(&choice);

        let choice_norm = normalize_answer(&choice);

        if ["exit", "e", "quit", "bye", "leave"].contains(&choice.as_str())
            || is_exit_command(&choice_norm)
        {
            return "exit".to_string();
        }

        if choice_norm.contains("topic")
            && ["show", "list", "open", "view", "menu"]
                .iter()
                .any(|word| choice_norm.contains(word))
        {
            console::say("\n🤖 Sure! Pick a topic number below, or type 'exit' to leave.");
            continue;
        }

        let is_digits = !choice.is_empty() && choice.chars().all(|ch| ch.is_ascii_digit());
        if !choice.is_empty()
            && !is_digits
            && (!looks_like_simple_answer(&choice) || wants_memory_report(&choice))
            && handle_menu_request(&choice)
        {
            continue;
        }

        if choice.is_empty() {
            console::say(&format!(
                "📝 Just type a number from {} to {} to pick a topic, or 'exit' to leave!",
                min_val, max_val
            ));
            continue;
        }

        if is_digits {
            if let Ok(number) = choice.parse::<i64>() {
                if number >= min_val && number <= max_val {
                    return choice;
                }
            }
        }

        console::say(&format!(
            "📝 That's not a topic number! Pick {}-{}, or type 'exit'.",
            min_val, max_val
        ));
    }
}

pub fn get_global_menu_choice(prompt: &str, min_val: i64, max_val: i64) -> String {
    let answer = menu_choice(prompt, min_val, max_val);
    observe_answer(&answer);
    answer
}

/// Read a yes / no answer for the examples phase, retrying on anything else.
fn examples_valid_input(prompt: &str) -> String {
    loop {
        let raw_input = console::ask(prompt).trim().to_lowercase();
        crate::memory::context::observe_input(&raw_input);

        let normalized = normalize_answer(&raw_input);

        if set_contains(&YES_EXAMPLES_SET, &normalized) {
            return "yes".to_string();
        }
        if set_contains(&NO_EXAMPLES_SET, &normalized) {
            return "no".to_string();
        }
        if skip_phrase_wins(&normalized) {
            return "no".to_string();
        }

        if !raw_input.is_empty() {
            let mem_intent = super::intent::detect_conversation_intent(&raw_input, None);
            if answered_memory_request(&mem_intent.intent, &raw_input) {
                continue;
            }
        }

        let compare_text = if normalized.is_empty() {
            raw_input.clone()
        } else {
            normalized.clone()
        };
        let best_yes = best_similarity(&compare_text, &YES_EXAMPLES_LIST);
        let best_no = best_similarity(&compare_text, &NO_EXAMPLES_LIST);
        let threshold = EXAMPLES_MATCH_THRESHOLD;
        let user_negated = user_said_no(&compare_text);

        if is_mixed_yes_no(&compare_text) {
            print_mixed_clarify();
            continue;
        }

        if best_yes >= threshold && best_yes > best_no {
            return if user_negated {
                "no".to_string()
            } else {
                "yes".to_string()
            };
        }
        if best_yes >= threshold && best_no >= threshold && best_yes == best_no && !user_negated {
            return "yes".to_string();
        }
        if best_no >= threshold && (user_negated || best_no > best_yes) {
            return "no".to_string();
        }

        console::say(
            "\n🤔 No worries — I want to get this right. Please answer with 'yes' or 'no'.",
        );
    }
}

pub fn get_global_examples_valid_input(prompt: &str) -> String {
    let answer = examples_valid_input(prompt);
    observe_answer(&answer);
    answer
}
