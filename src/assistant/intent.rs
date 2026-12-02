//! Conversation intent detection: what did the learner mean?
//! Ported from `pytalon_body/intent_engine.py`.

use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;

use crate::static_database as data;
use crate::static_database::conversation_intents::*;
use crate::static_database::conversation_patterns::*;
use crate::static_database::intent_settings::*;
use crate::static_database::memory_patterns::*;
use crate::static_database::response_phrases::RECOVERY_MESSAGES;
use crate::static_database::small_talk::EMOJI_REPLES;
use crate::static_database::topic_catalog::*;
use crate::static_database::topic_matching::*;
use crate::static_database::validator_settings::{NO_WORDS, YES_WORDS};

use super::behavior::Traits;
use super::text::{
    assistant_reply, build_small_talk_reply, clean_token, is_gibberish, remove_command_prefix,
    smart_detection,
};
use super::validators::{
    is_mixed_yes_no, normalize_answer, user_said_no, DEFER_SET, EXIT_SET, NO_SET, YES_SET,
};

#[derive(Default, Clone)]
pub struct Recovery {
    pub kind: String,
    pub intent: String,
    pub message_key: String,
    pub text: Option<String>,
    pub topic: Option<String>,
}

#[derive(Default, Clone)]
pub struct Intent {
    pub intent: String,
    pub answer: Option<String>,
    pub topic: Option<String>,
    pub recovery: Option<Recovery>,
}

#[derive(Clone)]
struct Score {
    confidence: f64,
    topic: Option<String>,
    answer: Option<String>,
}

static BEGINNER_REGEXES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    BEGINNER_PATTERNS
        .iter()
        .filter_map(|pattern| Regex::new(pattern).ok())
        .collect()
});

static QUESTION_REGEXES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    QUESTION_PATTERNS
        .iter()
        .filter_map(|pattern| Regex::new(pattern).ok())
        .collect()
});

fn split_patterns(patterns: &'static [&'static str]) -> (Vec<&'static str>, Vec<&'static str>) {
    let mut phrases = Vec::new();
    let mut tokens = Vec::new();
    for pattern in patterns {
        if pattern.contains(' ') {
            phrases.push(*pattern);
        } else {
            tokens.push(*pattern);
        }
    }
    (phrases, tokens)
}

fn match_patterns(text: &str, phrases: &[&str], tokens: &[&str]) -> bool {
    let words: Vec<String> = text
        .split_whitespace()
        .map(clean_token)
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect();
    if tokens
        .iter()
        .any(|token| words.iter().any(|word| word == token))
    {
        return true;
    }
    phrases.iter().any(|phrase| text.contains(phrase))
}

fn topic_keyword_score(
    keyword: &str,
    user_text: &str,
    user_text_lower: &str,
    user_tokens: &[&str],
    allow_similarity: bool,
) -> f64 {
    let kw_lower = keyword.to_lowercase();
    if kw_lower.contains(' ') {
        return if user_text_lower.contains(&kw_lower) {
            1.0
        } else {
            0.0
        };
    }
    if kw_lower.chars().count() < 3 {
        return 0.0;
    }
    if user_tokens.contains(&kw_lower.as_str()) {
        return 1.0;
    }
    if kw_lower.chars().count() < 5 {
        return 0.0;
    }
    if !allow_similarity {
        return 0.0;
    }
    smart_detection(user_text, &kw_lower)
}

fn block_common_single(score: f64, topic: &str, user_text_clean: &str, kw_lower: &str) -> f64 {
    let mut score = score;
    if COMMON_SINGLE_WORDS.contains(&user_text_clean)
        && user_text_clean.split_whitespace().count() == 1
        && topic.to_lowercase() != user_text_clean
    {
        let topic_keywords: Vec<String> = data::lookup(TOPIC_KEYWORDS, topic)
            .map(|keywords| {
                keywords
                    .iter()
                    .map(|keyword| keyword.to_lowercase())
                    .collect()
            })
            .unwrap_or_default();
        if !topic_keywords
            .iter()
            .any(|keyword| keyword == user_text_clean)
        {
            score = 0.0;
        }
    }

    let user_text_lower = user_text_clean.to_lowercase();
    if user_text_lower
        .split_whitespace()
        .any(|word| word == "python")
        && user_text_clean.split_whitespace().count() == 1
        && !kw_lower.is_empty()
    {
        let kw_words: Vec<&str> = kw_lower.split_whitespace().collect();
        if kw_words.len() > 1 && kw_words[0] == "python" {
            return 0.0;
        }
    }
    score
}

/// Find the best topic match for a phrase.
fn check_topic_request(user_text: &str) -> (f64, Option<String>) {
    // Normalise stray punctuation on every word so a typo like "hello/" reads
    // the same as "hello" (otherwise a greeting slips into topic matching).
    let user_text_clean = user_text
        .split_whitespace()
        .map(clean_token)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let user_text_lower = user_text.to_lowercase();

    if PROTECTED_TOPIC_WORDS.contains(&user_text_clean.to_lowercase().as_str()) {
        return (0.0, None);
    }

    for (topic, _) in TOPIC_KEYWORDS {
        if user_text_clean.to_lowercase() == topic.to_lowercase() {
            return (1.0, Some((*topic).to_string()));
        }
    }

    // Similarity matching is only trusted when the sentence actually reads
    // like a request for a lesson. Otherwise a casual remark can match a topic
    // keyword by accident (e.g. "anything new from you?" ~ "branching").
    let looks_like_topic_ask = user_text_clean.split_whitespace().count() <= 3
        || TOPIC_REQUEST_PATTERNS
            .iter()
            .any(|pattern| user_text_lower.contains(pattern))
        || TEACH_REQUEST_MARKERS
            .iter()
            .any(|marker| user_text_lower.contains(marker));

    let user_tokens: Vec<&str> = user_text_lower.split_whitespace().collect();
    let mut candidates: Vec<(f64, usize, &str)> = Vec::new();

    for (topic, keywords) in TOPIC_KEYWORDS {
        let topic_lower = topic.to_lowercase();
        let topic_name_score = if looks_like_topic_ask {
            smart_detection(user_text, &topic_lower)
        } else if user_text_lower.contains(&topic_lower) {
            1.0
        } else {
            0.0
        };
        let mut score = block_common_single(topic_name_score, topic, &user_text_clean, "");

        for keyword in *keywords {
            let kw_lower = keyword.to_lowercase();
            if PROTECTED_TOPIC_WORDS.contains(&kw_lower.as_str()) {
                continue;
            }
            let kw_score = block_common_single(
                topic_keyword_score(
                    keyword,
                    user_text,
                    &user_text_lower,
                    &user_tokens,
                    looks_like_topic_ask,
                ),
                topic,
                &user_text_clean,
                &kw_lower,
            );
            if kw_score > score {
                score = kw_score;
            }
        }

        if score > 0.0 {
            candidates.push((score, topic.chars().count(), topic));
        }
    }

    candidates.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| b.2.cmp(a.2))
    });

    for (score, _length, topic) in candidates {
        if topic.to_lowercase().contains("python") {
            let keywords = data::lookup(TOPIC_KEYWORDS, topic).copied().unwrap_or(&[]);
            let has_other = keywords
                .iter()
                .any(|keyword| *keyword != "python" && user_text.contains(keyword));
            if !has_other {
                continue;
            }
        }
        if score >= TOPIC_MATCH_THRESHOLD {
            return (score, Some(topic.to_string()));
        }
    }

    (0.0, None)
}

/// Pull the topic phrase out of sentences like "teach me variables".
fn extract_topic_phrase(user_input_lower: &str, user_input_clean: &str) -> String {
    let mut topic_phrase = user_input_clean.to_string();
    for pattern in TOPIC_REQUEST_PATTERNS {
        if let Some(position) = user_input_lower.find(pattern) {
            let start = position + pattern.len();
            topic_phrase = user_input_lower[start..]
                .trim()
                .trim_end_matches(|ch: char| "?.!".contains(ch))
                .to_string();
            topic_phrase = remove_command_prefix(&topic_phrase);
            break;
        }
    }
    topic_phrase
}

fn learner_name() -> String {
    let profile = crate::memory::store::load_profile();
    profile
        .get("display_name")
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .or_else(|| profile.get("name").and_then(|value| value.as_str()))
        .unwrap_or("there")
        .to_string()
}

fn emoji_reply(emotion: &str) -> String {
    let replies =
        data::lookup(EMOJI_REPLES, emotion).or_else(|| data::lookup(EMOJI_REPLES, "amusement"));
    let Some(replies) = replies else {
        return "Hmm, I hear you. 💙".to_string();
    };
    let Some(pair) = replies.first() else {
        return "Hmm, I hear you. 💙".to_string();
    };
    match pair.1 {
        Some(followup) if !followup.is_empty() => format!("{} {}", pair.0, followup),
        _ => pair.0.to_string(),
    }
}

/// Recover from unclear input in graded steps. Never prints, never mocks.
pub fn handle_unrecognized_input(user_input: &str) -> Recovery {
    if user_input.is_empty() {
        return Recovery {
            kind: "empty".into(),
            intent: "empty".into(),
            message_key: "empty".into(),
            text: Some(
                data::lookup(RECOVERY_MESSAGES, "empty")
                    .unwrap_or(&"")
                    .to_string(),
            ),
            topic: None,
        };
    }

    if user_input.chars().count() > 10000 {
        return Recovery {
            kind: "too_long".into(),
            intent: "too_long".into(),
            message_key: "too_long".into(),
            text: Some(
                data::lookup(RECOVERY_MESSAGES, "too_long")
                    .unwrap_or(&"")
                    .to_string(),
            ),
            topic: None,
        };
    }

    let normalized = normalize_answer(user_input);
    let text = if normalized.is_empty() {
        user_input.to_lowercase().trim().to_string()
    } else {
        normalized
    };

    if YES_SET.contains(&text)
        || NO_SET.contains(&text)
        || EXIT_SET.contains(&text)
        || DEFER_SET.contains(&text)
    {
        return Recovery {
            kind: "answer".into(),
            intent: "answer".into(),
            message_key: "answer".into(),
            text: Some(
                data::lookup(RECOVERY_MESSAGES, "answer")
                    .unwrap_or(&"")
                    .to_string(),
            ),
            topic: None,
        };
    }

    if let Some(emotion) = super::behavior::read_emoji_emotion(user_input) {
        return Recovery {
            kind: "emoji".into(),
            intent: "emoji".into(),
            message_key: "emoji".into(),
            text: Some(emoji_reply(&emotion)),
            topic: None,
        };
    }

    let (greeting_phrases, greeting_tokens) = split_patterns(GREETING_PATTERNS);
    let (gratitude_phrases, gratitude_tokens) = split_patterns(GRATITUDE_PATTERNS);
    let (farewell_phrases, farewell_tokens) = split_patterns(FAREWELL_PATTERNS);
    let (help_phrases, help_tokens) = split_patterns(HELP_PATTERNS);
    let (generic_phrases, generic_tokens) = split_patterns(generic_python_patterns);

    if match_patterns(&text, &greeting_phrases, &greeting_tokens) {
        let name = learner_name();
        return Recovery {
            kind: "greeting".into(),
            intent: "greeting".into(),
            message_key: "greeting".into(),
            text: Some(format!(
                "Hey {}! Ask me anything, or type 'help' for options.",
                name
            )),
            topic: None,
        };
    }
    if match_patterns(&text, &gratitude_phrases, &gratitude_tokens) {
        return Recovery {
            kind: "gratitude".into(),
            intent: "gratitude".into(),
            message_key: "gratitude".into(),
            text: Some(
                data::lookup(RECOVERY_MESSAGES, "gratitude")
                    .unwrap_or(&"")
                    .to_string(),
            ),
            topic: None,
        };
    }
    if match_patterns(&text, &farewell_phrases, &farewell_tokens) {
        return Recovery {
            kind: "farewell".into(),
            intent: "farewell".into(),
            message_key: "farewell".into(),
            text: Some(
                data::lookup(RECOVERY_MESSAGES, "farewell")
                    .unwrap_or(&"")
                    .to_string(),
            ),
            topic: None,
        };
    }
    if match_patterns(&text, &help_phrases, &help_tokens)
        || match_patterns(&text, &generic_phrases, &generic_tokens)
    {
        let name = learner_name();
        return Recovery {
            kind: "help".into(),
            intent: "help_request".into(),
            message_key: "help".into(),
            text: Some(format!(
                "I'm Pytalon, {} — a customizable assistant. I can:\n   • Chat with you about anything\n   • Remember your progress and profile (type 'what do you remember?')\n   • Teach Python as a plugin when you ask (type 'show topics')\n   • Adapt to your style as we talk",
                name
            )),
            topic: None,
        };
    }

    let (_score, topic) = check_topic_request(&text);
    if let Some(topic) = topic {
        return Recovery {
            kind: "near_topic".into(),
            intent: "near_topic".into(),
            message_key: "near_topic".into(),
            text: None,
            topic: Some(topic),
        };
    }

    let small_talk = build_small_talk_reply(user_input, &learner_name());
    let kind = if is_gibberish(user_input) {
        "clarify"
    } else {
        "small_talk"
    };
    Recovery {
        kind: kind.into(),
        intent: kind.into(),
        message_key: kind.into(),
        text: Some(small_talk),
        topic: None,
    }
}

pub fn handle_empty_input(user_input: &str) -> Recovery {
    if user_input.is_empty() {
        return Recovery {
            kind: "empty".into(),
            intent: "empty".into(),
            message_key: "empty".into(),
            text: Some(
                data::lookup(RECOVERY_MESSAGES, "empty")
                    .unwrap_or(&"")
                    .to_string(),
            ),
            topic: None,
        };
    }
    Recovery {
        kind: "thanks".into(),
        intent: "thanks".into(),
        message_key: "thanks".into(),
        text: Some(
            data::lookup(RECOVERY_MESSAGES, "thanks")
                .unwrap_or(&"")
                .to_string(),
        ),
        topic: None,
    }
}

pub fn render_recovery(result: &Recovery) -> String {
    if let Some(text) = &result.text {
        if !text.is_empty() {
            return text.clone();
        }
    }
    let key = if result.message_key.is_empty() {
        "steady_fallback"
    } else {
        result.message_key.as_str()
    };
    let mut text = data::lookup(RECOVERY_MESSAGES, key)
        .or_else(|| data::lookup(RECOVERY_MESSAGES, "steady_fallback"))
        .unwrap_or(&"")
        .to_string();
    if let Some(topic) = &result.topic {
        text = text
            .replace("{topic}", topic)
            .replace("{topic_lower}", &topic.to_lowercase());
    }
    text
}

fn keyword_in_input(keyword: &str, user_input_lower: &str, input_tokens: &[&str]) -> bool {
    let kw_lower = keyword.to_lowercase();
    if PROTECTED_TOPIC_WORDS.contains(&kw_lower.as_str()) {
        return false;
    }
    if kw_lower.contains(' ') {
        return user_input_lower.contains(&kw_lower);
    }
    if kw_lower.chars().count() < 3 {
        return false;
    }
    input_tokens.contains(&kw_lower.as_str())
}

/// Keep the highest confidence seen for an intent, first writer wins ties.
fn record(
    scores: &mut IndexMap<String, Score>,
    intent: &str,
    confidence: f64,
    topic: Option<String>,
    answer: Option<String>,
) {
    let better = scores
        .get(intent)
        .map(|existing| confidence > existing.confidence)
        .unwrap_or(true);
    if better {
        scores.insert(
            intent.to_string(),
            Score {
                confidence,
                topic,
                answer,
            },
        );
    }
}

/// Topic requests: smart phrase detection first, then a keyword fallback.
fn score_topic_request(
    scores: &mut IndexMap<String, Score>,
    user_input_lower: &str,
    user_input_clean: &str,
) {
    let topic_phrase = extract_topic_phrase(user_input_lower, user_input_clean);
    let (topic_score, matched_topic) = check_topic_request(&topic_phrase);
    if let Some(topic) = matched_topic {
        record(scores, "topic_request", topic_score, Some(topic), None);
    }

    let input_tokens: Vec<&str> = user_input_lower.split_whitespace().collect();
    let seems_topic = TOPIC_REQUEST_PATTERNS
        .iter()
        .any(|pattern| user_input_lower.contains(pattern))
        || TOPIC_KEYWORDS.iter().any(|(_, keywords)| {
            keywords
                .iter()
                .any(|keyword| keyword_in_input(keyword, user_input_lower, &input_tokens))
        });
    if seems_topic {
        record(scores, "topic_request", CONF_TOPIC_KEYWORD, None, None);
    }
}

/// Beginner phrasing that is really a request for help. Returns whether it fired.
fn score_beginner_help(scores: &mut IndexMap<String, Score>, user_input_lower: &str) -> bool {
    let fired = BEGINNER_REGEXES
        .iter()
        .any(|regex| regex.is_match(user_input_lower));
    if fired {
        record(scores, "help_request", CONF_HELP, None, None);
    }
    fired
}

/// Social openers: greeting, farewell, gratitude and confusion.
fn score_social_openers(scores: &mut IndexMap<String, Score>, user_input_lower: &str) {
    let greeting_hit = GREETING_PATTERNS
        .iter()
        .any(|pattern| pattern.contains(' ') && user_input_lower.contains(pattern))
        || user_input_lower
            .split_whitespace()
            .any(|token| GREETING_PATTERNS.contains(&clean_token(token)));
    if greeting_hit {
        record(scores, "greeting", CONF_GREETING, None, None);
    }

    if FAREWELL_PATTERNS
        .iter()
        .any(|pattern| user_input_lower.contains(pattern))
    {
        record(scores, "farewell", CONF_FAREWELL, None, None);
    }
    if NATURAL_EXIT_PHRASES
        .iter()
        .any(|phrase| user_input_lower.contains(phrase))
    {
        record(scores, "farewell", CONF_FAREWELL, None, None);
    }

    let gratitude_tokens: Vec<String> = user_input_lower
        .split_whitespace()
        .map(clean_token)
        .filter(|token| !token.is_empty())
        .map(str::to_string)
        .collect();
    if GRATITUDE_PATTERNS.iter().any(|pattern| {
        if pattern.contains(' ') {
            user_input_lower.contains(pattern)
        } else {
            gratitude_tokens.iter().any(|token| token == pattern)
        }
    }) {
        record(scores, "gratitude", CONF_GRATITUDE, None, None);
    }

    if CONFUSION_PATTERNS
        .iter()
        .any(|pattern| user_input_lower.contains(pattern))
    {
        record(scores, "confusion", CONF_CONFUSION, None, None);
    }
}

/// An explicit practice request.
fn score_practice_request(scores: &mut IndexMap<String, Score>, user_input_lower: &str) {
    if PRACTICE_REQUEST_PATTERNS
        .iter()
        .any(|pattern| user_input_lower.contains(pattern))
    {
        record(scores, "practice_request", CONF_PRACTICE, None, None);
    }
}

/// Help patterns and generic Python asks. Returns whether help patterns fired.
fn score_help_requests(scores: &mut IndexMap<String, Score>, user_input_lower: &str) -> bool {
    let help_from_patterns = HELP_PATTERNS
        .iter()
        .any(|pattern| user_input_lower.contains(pattern));
    if help_from_patterns {
        record(scores, "help_request", CONF_HELP, None, None);
    }
    if generic_python_patterns
        .iter()
        .any(|pattern| user_input_lower.contains(pattern))
    {
        record(scores, "help_request", CONF_GENERIC_PYTHON, None, None);
    }
    help_from_patterns
}

/// Yes / no / exit answers, first exact, then at the word level.
fn score_yes_no(scores: &mut IndexMap<String, Score>, normalized: &str) {
    if YES_SET.contains(normalized) {
        record(scores, "yes_no", CONF_YES_NO, None, Some("yes".into()));
    }
    if NO_SET.contains(normalized) {
        record(scores, "yes_no", CONF_YES_NO, None, Some("no".into()));
    }
    if EXIT_SET.contains(normalized) {
        record(scores, "yes_no", CONF_YES_NO, None, Some("exit".into()));
    }

    let normalized_tokens: Vec<&str> = normalized.split_whitespace().collect();
    let yes_hits = normalized_tokens
        .iter()
        .any(|token| YES_WORDS.contains(token));
    let no_hits = normalized_tokens
        .iter()
        .any(|token| NO_WORDS.contains(token));
    if no_hits && !yes_hits {
        record(
            scores,
            "yes_no",
            CONF_YES_NO - 0.05,
            None,
            Some("no".into()),
        );
    } else if yes_hits && !no_hits && !user_said_no(normalized) && !is_mixed_yes_no(normalized) {
        record(
            scores,
            "yes_no",
            CONF_YES_NO - 0.05,
            None,
            Some("yes".into()),
        );
    }
}

/// Direct questions are general questions.
fn score_question(scores: &mut IndexMap<String, Score>, user_input_lower: &str) {
    if QUESTION_REGEXES
        .iter()
        .any(|regex| regex.is_match(user_input_lower))
    {
        record(
            scores,
            "general_question",
            CONF_GENERAL_QUESTION,
            None,
            None,
        );
    }
}

/// Uncertain, defer, repeat and clarification hints.
fn score_recovery_intents(scores: &mut IndexMap<String, Score>, user_input_lower: &str) {
    if UNCERTAIN_RESPONSES
        .iter()
        .any(|phrase| user_input_lower.contains(phrase))
    {
        record(scores, "uncertain", CONF_UNCERTAIN, None, None);
    }
    if DEFER_PATTERNS
        .iter()
        .any(|phrase| user_input_lower.contains(phrase))
    {
        record(scores, "defer", CONF_DEFER, None, None);
    }
    if REPEAT_REQUEST_PATTERNS
        .iter()
        .any(|phrase| user_input_lower.contains(phrase))
    {
        record(scores, "repeat_request", CONF_REPEAT, None, None);
    }
    if CLARIFICATION_PATTERNS
        .iter()
        .any(|phrase| user_input_lower.contains(phrase))
    {
        record(scores, "clarification", CONF_CLARIFICATION, None, None);
    }
}

/// Memory requests, with short-word and "about me" fallbacks.
fn score_memory(scores: &mut IndexMap<String, Score>, user_input_lower: &str) {
    if MEMORY_CLARIFICATION_PATTERNS
        .iter()
        .any(|phrase| user_input_lower.contains(phrase))
    {
        record(scores, "memory_manage", CONF_MEMORY, None, None);
    }

    let memory_request_hit = MEMORY_REQUEST_PATTERNS
        .iter()
        .any(|phrase| user_input_lower.contains(phrase))
        || MEMORY_SUMMARY_PATTERNS
            .iter()
            .any(|phrase| user_input_lower.contains(phrase))
        || MEMORY_ABOUT_ME_PHRASES
            .iter()
            .any(|phrase| user_input_lower.contains(phrase));

    if memory_request_hit {
        record(scores, "memory_request", CONF_MEMORY, None, None);
    } else if user_input_lower
        .split_whitespace()
        .any(|word| MEMORY_SHORT_WORDS.contains(&word))
    {
        if !TOPIC_MENU_PHRASES
            .iter()
            .any(|phrase| user_input_lower.contains(phrase))
        {
            record(scores, "memory_request", CONF_MEMORY_SHORT, None, None);
        }
    } else {
        let scrubbed = user_input_lower.replace([',', '!'], " ");
        let tokens: Vec<&str> = scrubbed.split_whitespace().collect();
        let about_hit = tokens
            .iter()
            .any(|token| MEMORY_ABOUT_ME_TOKENS.contains(token))
            || user_input_lower.contains("myself");
        let ask_hit = tokens.iter().any(|token| MEMORY_ASK_WORDS.contains(token))
            || user_input_lower.contains("about");
        let about_me =
            user_input_lower.contains("about me") || user_input_lower.contains("about myself");
        if (about_hit && ask_hit) || about_me {
            record(scores, "memory_request", CONF_MEMORY, None, None);
        }
    }
}

/// Casual chit-chat with Pytalon itself, not a request for a lesson.
fn score_small_talk(scores: &mut IndexMap<String, Score>, user_input_lower: &str) {
    let teach_marker = TEACH_REQUEST_MARKERS
        .iter()
        .any(|marker| user_input_lower.contains(marker));
    let plain_chat = SMALL_TALK_PATTERNS
        .iter()
        .any(|pattern| user_input_lower.contains(pattern));
    if teach_marker || !plain_chat {
        return;
    }
    let reply = build_small_talk_reply(user_input_lower, &learner_name());
    record(scores, "small_talk", CONF_SMALL_TALK, None, Some(reply));
}

/// Let a stronger real intent win over a bare topic or social opener.
fn prefer_intents(scores: &mut IndexMap<String, Score>, user_input_lower: &str) {
    // Prefer a real request over a social opener.
    let social_fired: Vec<String> = SOCIAL_INTENTS
        .iter()
        .filter(|intent| scores.contains_key(**intent))
        .map(|intent| (*intent).to_string())
        .collect();
    let substantive_fired: Vec<String> = SUBSTANTIVE_INTENTS
        .iter()
        .filter(|intent| scores.contains_key(**intent))
        .map(|intent| (*intent).to_string())
        .collect();
    if !social_fired.is_empty() && !substantive_fired.is_empty() {
        for social in &social_fired {
            let social_confidence = scores[social].confidence;
            if substantive_fired
                .iter()
                .any(|sub| scores[sub].confidence >= social_confidence)
            {
                scores.shift_remove(social);
            }
        }
    }

    // Prefer conversation intents over a bare topic request.
    if scores.contains_key("topic_request") {
        let topic_confidence = scores["topic_request"].confidence;
        let conversation_fired: Vec<String> = CONVERSATION_INTENTS
            .iter()
            .filter(|intent| scores.contains_key(**intent))
            .map(|intent| (*intent).to_string())
            .collect();
        if !conversation_fired.is_empty()
            && conversation_fired
                .iter()
                .any(|intent| scores[intent].confidence >= topic_confidence)
        {
            scores.shift_remove("topic_request");
        }
    }

    // Prefer high-priority intents over an unnamed topic request.
    if scores.contains_key("topic_request")
        && HIGH_PRIORITY_INTENTS
            .iter()
            .any(|intent| scores.contains_key(*intent))
        && scores["topic_request"].topic.is_none()
    {
        scores.shift_remove("topic_request");
    }

    // Direct curiosity questions are general questions, never lesson requests.
    if scores.contains_key("general_question") && scores.contains_key("topic_request") {
        let asks_lesson = TEACH_REQUEST_MARKERS
            .iter()
            .any(|marker| user_input_lower.contains(marker));
        if !asks_lesson && scores["general_question"].confidence > 0.0 {
            scores.shift_remove("topic_request");
        }
    }
}

/// Analyse input and return the best-matching intent.
pub fn detect_conversation_intent(user_input: &str, profile: Option<&Traits>) -> Intent {
    let _ = profile;

    let user_input_lower = user_input.trim().to_lowercase();
    let normalized = normalize_answer(&user_input_lower);

    if user_input_lower.is_empty() {
        let reply = handle_empty_input(user_input);
        assistant_reply(reply.text.as_deref().unwrap_or(""));
        return Intent {
            intent: "empty".into(),
            ..Default::default()
        };
    }

    if user_input_lower.chars().count() > 10000 {
        let recovery = handle_unrecognized_input(user_input);
        assistant_reply(&render_recovery(&recovery));
        return Intent {
            intent: recovery.intent.clone(),
            recovery: Some(recovery),
            ..Default::default()
        };
    }

    if YES_SET.contains(&normalized) {
        return Intent {
            intent: "yes_no".into(),
            answer: Some("yes".into()),
            ..Default::default()
        };
    }
    if NO_SET.contains(&normalized) {
        return Intent {
            intent: "yes_no".into(),
            answer: Some("no".into()),
            ..Default::default()
        };
    }
    if EXIT_SET.contains(&normalized) {
        return Intent {
            intent: "yes_no".into(),
            answer: Some("exit".into()),
            ..Default::default()
        };
    }
    if DEFER_SET.contains(&normalized) {
        return Intent {
            intent: "defer".into(),
            ..Default::default()
        };
    }

    let user_input_clean = remove_command_prefix(&user_input_lower);
    let mut scores: IndexMap<String, Score> = IndexMap::new();

    score_topic_request(&mut scores, &user_input_lower, &user_input_clean);
    let help_from_beginner = score_beginner_help(&mut scores, &user_input_lower);
    score_social_openers(&mut scores, &user_input_lower);
    score_practice_request(&mut scores, &user_input_lower);
    let help_from_patterns = score_help_requests(&mut scores, &user_input_lower);
    score_yes_no(&mut scores, &normalized);
    score_question(&mut scores, &user_input_lower);
    score_recovery_intents(&mut scores, &user_input_lower);
    score_memory(&mut scores, &user_input_lower);
    score_small_talk(&mut scores, &user_input_lower);

    // Boost help when several help signals fire together.
    if help_from_beginner && help_from_patterns {
        if let Some(help) = scores.get_mut("help_request") {
            help.confidence = CONF_HELP_BOOST;
        }
    }

    prefer_intents(&mut scores, &user_input_lower);

    let named_topic = scores
        .get("topic_request")
        .and_then(|score| score.topic.clone());

    if scores.contains_key("memory_manage") && named_topic.is_none() {
        return Intent {
            intent: "memory_manage".into(),
            ..Default::default()
        };
    }
    if scores.contains_key("memory_request") && named_topic.is_none() {
        return Intent {
            intent: "memory_request".into(),
            ..Default::default()
        };
    }

    if !scores.is_empty() {
        let mut best_intent = scores.keys().next().cloned().unwrap_or_default();
        let mut best_confidence = scores[&best_intent].confidence;
        for (intent, score) in scores.iter() {
            if score.confidence > best_confidence {
                best_intent = intent.clone();
                best_confidence = score.confidence;
            }
        }
        let score = scores[&best_intent].clone();
        return Intent {
            intent: best_intent,
            answer: score.answer,
            topic: score.topic,
            recovery: None,
        };
    }

    let recovery = handle_unrecognized_input(user_input);
    if recovery.intent == "unrecognized" || recovery.intent.is_empty() {
        assistant_reply(&render_recovery(&recovery));
        return Intent {
            intent: "unrecognized".into(),
            recovery: Some(recovery),
            ..Default::default()
        };
    }
    Intent {
        intent: recovery.intent.clone(),
        recovery: Some(recovery),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn casual_remark_is_not_a_topic_request() {
        let (score, topic) = check_topic_request("anything new from you?");
        assert!(
            topic.is_none(),
            "unexpected topic {topic:?} (score {score})"
        );
    }

    #[test]
    fn a_real_lesson_ask_still_matches_a_topic() {
        let (_score, topic) = check_topic_request("conditional statements");
        assert!(topic.is_some());
    }

    #[test]
    fn casual_chat_routes_to_small_talk() {
        let intent = detect_conversation_intent("anything new from you?", None);
        assert_eq!(intent.intent, "small_talk");
    }

    #[test]
    fn stray_slash_reads_like_a_typo_not_a_topic() {
        // `hello/` must be read the same as `hello` (greeting), not slip into
        // the "Hello World" lesson topic.
        let (score, topic) = check_topic_request("hello/");
        assert!(
            topic.is_none(),
            "unexpected topic {topic:?} (score {score})"
        );
        let intent = detect_conversation_intent("hello/", None);
        assert_eq!(intent.intent, "greeting");
    }

    #[test]
    fn trailing_slash_small_talk_matches_the_clean_form() {
        // A stray slash after a finished statement should not change routing.
        let intent = detect_conversation_intent("anything new from you/", None);
        assert_eq!(intent.intent, "small_talk");
    }
}
