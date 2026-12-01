//! Shared text helpers: the custom matcher, keyword extraction and the
//! small-talk builder. Ported from `utils.py` and the helpers it uses.

use std::cell::RefCell;
use std::collections::VecDeque;

use crate::static_database as data;
use crate::static_database::small_talk::{
    COMMON_WORDS, GIBBERISH_REPLIES, SLANG_WORDS, SMALL_TALK_REACTIONS,
};
use crate::static_database::validator_settings::MIN_OVERLAP;

use super::matching;

thread_local! {
    static REPLY_HISTORY: RefCell<VecDeque<String>> = const { RefCell::new(VecDeque::new()) };
    static REPLY_COUNTER: RefCell<u64> = const { RefCell::new(0) };
}

const EMOTION_MOODS: &[(&str, &str)] = &[
    ("amusement", "laughter"),
    ("happiness", "casual"),
    ("sadness", "sadness"),
    ("anger", "anger"),
    ("confusion", "confusion"),
    ("approval", "approval"),
    ("gratitude", "gratitude"),
    ("love", "love"),
    ("sarcasm", "confusion"),
    ("mockery", "laughter"),
    ("awkwardness", "confusion"),
    ("exhaustion", "exhaustion"),
    ("curiosity", "curiosity"),
    ("shock", "shock"),
    ("confidence", "confidence"),
    ("excitement", "excitement"),
];

const INDIFFERENCE_WORDS: &[&str] = &[
    "whatever", "meh", "idk", "dunno", "kinda", "sorta", "nahh", "nah",
];

const LAUGHTER_WORDS: &[&str] = &[
    "lol", "haha", "hehe", "lmao", "rofl", "hahaha", "loll", "ahoy", "ohh", "lolz",
];

fn reply_history_push(reply: &str) {
    REPLY_HISTORY.with(|history| {
        let mut history = history.borrow_mut();
        if history.len() >= 8 {
            history.pop_front();
        }
        history.push_back(reply.to_string());
    });
}

fn reply_in_history(reply: &str) -> bool {
    REPLY_HISTORY.with(|history| history.borrow().iter().any(|entry| entry == reply))
}

/// `print` one assistant reply in the standard format: new line, 🤖, text.
pub fn assistant_reply(text: &str) {
    let mut clean = text.trim().to_string();
    if let Some(rest) = clean.strip_prefix('🤖') {
        clean = rest.trim().to_string();
    }
    crate::console::say(&format!("\n🤖 {}", clean));
    crate::console::flush();
}

/// Pick a reply variant by content + rotating salt, skipping repeats.
pub fn pick_reply_variant(variants: &[&str], text: &str, salt: u32) -> String {
    let counter = REPLY_COUNTER.with(|value| {
        let mut value = value.borrow_mut();
        *value += 1;
        *value
    });
    let key = format!("{}|{}|{}", text, salt, counter);
    let mut index = (crc32(key.as_bytes()) as usize) % variants.len();
    let mut reply = variants[index].to_string();
    if reply_in_history(&reply) {
        index = (index + 1) % variants.len();
        reply = variants[index].to_string();
    }
    reply_history_push(&reply);
    reply
}

pub fn crc32(bytes: &[u8]) -> u32 {
    let mut hasher = crc32fast::Hasher::new();
    hasher.update(bytes);
    hasher.finalize()
}

/// Fill `$name` / `$topic` placeholders with safe-substitute semantics.
pub fn fill_reply_template(template: &str, name: &str, topic: &str, topic_hint: &str) -> String {
    let mut out = String::with_capacity(template.len());
    let chars: Vec<char> = template.chars().collect();
    let mut index = 0;

    while index < chars.len() {
        let ch = chars[index];
        if ch != '$' {
            out.push(ch);
            index += 1;
            continue;
        }

        // `$$` is an escaped dollar sign.
        if index + 1 < chars.len() && chars[index + 1] == '$' {
            out.push('$');
            index += 2;
            continue;
        }

        let braced = index + 1 < chars.len() && chars[index + 1] == '{';
        let name_start = if braced { index + 2 } else { index + 1 };
        let mut end = name_start;
        while end < chars.len() && (chars[end].is_ascii_alphanumeric() || chars[end] == '_') {
            end += 1;
        }
        let identifier: String = chars[name_start..end].iter().collect();
        let closed = if braced {
            end < chars.len() && chars[end] == '}'
        } else {
            true
        };

        let replacement = match identifier.as_str() {
            "name" => Some(name),
            "topic" => Some(topic),
            "topic_hint" => Some(topic_hint),
            _ => None,
        };

        match (replacement, closed, identifier.is_empty()) {
            (Some(value), true, false) => {
                out.push_str(value);
                index = if braced { end + 1 } else { end };
            }
            // Unknown placeholder: keep it exactly as written.
            _ => {
                out.push(ch);
                index += 1;
            }
        }
    }

    out
}

/// Shrink stretched words ("loooool" -> "lol").
pub fn shrink_stretched(text: &str) -> String {
    let lowered = text.trim().to_lowercase();
    let mut out = String::with_capacity(lowered.len());
    let chars: Vec<char> = lowered.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        let mut run = 1;
        while index + run < chars.len() && chars[index + run] == ch {
            run += 1;
        }
        if run >= 3 {
            out.push(ch);
            out.push(ch);
        } else {
            for _ in 0..run {
                out.push(ch);
            }
        }
        index += run;
    }
    out
}

fn ascii_word_chars() -> fn(char) -> bool {
    |ch: char| ch.is_ascii_lowercase() || ch == '\''
}

/// Split text into runs of word characters, keeping the order.
pub(crate) fn split_words<F: Fn(char) -> bool>(text: &str, allowed: F) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if allowed(ch) {
            current.push(ch);
        } else if !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

/// The entry with the highest count. Keeps the first entry on a tie, matching
/// the way the original loops picked a winner.
pub(crate) fn most_common<T: Clone>(counts: &[(T, i64)]) -> Option<T> {
    let mut entries = counts.iter();
    let (mut best, mut best_count) = (*entries.next()?).clone();
    for (value, count) in entries {
        if *count > best_count {
            best = value.clone();
            best_count = *count;
        }
    }
    Some(best)
}

/// Lowercase text and turn every non-word character into a space. Keeps
/// letters, digits, whitespace and the apostrophe.
pub(crate) fn words_only(text: &str) -> String {
    let lowered = text.trim().to_lowercase();
    let mut cleaned = String::with_capacity(lowered.len());
    for ch in lowered.chars() {
        if ch.is_alphanumeric() || ch.is_whitespace() || ch == '\'' {
            cleaned.push(ch);
        } else {
            cleaned.push(' ');
        }
    }
    cleaned
}

/// True when typed words are not near any known word (real gibberish).
pub fn is_gibberish(text: &str) -> bool {
    let shrunk = shrink_stretched(text);
    let is_word_char = ascii_word_chars();
    let words: Vec<String> = split_words(&shrunk, is_word_char)
        .into_iter()
        .filter(|word| word.chars().count() > 2)
        .collect();
    if words.is_empty() {
        return true;
    }
    for word in &words {
        let matches = matching::get_close_matches(word, COMMON_WORDS, 1, 0.6);
        if !matches.is_empty() {
            return false;
        }
    }
    true
}

fn small_talk_pairs(mood: &str) -> &'static [(&'static str, Option<&'static str>)] {
    if let Some(pairs) = data::lookup(SMALL_TALK_REACTIONS, mood) {
        if !pairs.is_empty() {
            return pairs;
        }
    }
    &[("I'm listening, $name. 😄", Some("what's on your mind?"))]
}

fn join_pair(pair: (&str, Option<&str>)) -> String {
    match pair.1 {
        Some(followup) if !followup.is_empty() => format!("{} {}", pair.0, followup),
        _ => pair.0.to_string(),
    }
}

fn small_talk_reply(mood: &str, text: &str) -> String {
    let pairs = small_talk_pairs(mood);
    let key = format!("{}|{}", mood, shrink_stretched(text));
    let mut index = (crc32(key.as_bytes()) as usize) % pairs.len();
    let mut reply = join_pair(pairs[index]);

    if reply_in_history(&reply) {
        index = (index + 1) % pairs.len();
        reply = join_pair(pairs[index]);
    }

    reply_history_push(&reply);
    reply
}

fn tokens_of(text: &str) -> Vec<String> {
    shrink_stretched(text)
        .split_whitespace()
        .map(|word| {
            word.trim_matches(|ch: char| "!?.,'\"".contains(ch))
                .to_string()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

/// Build one natural small-talk reply from static parts.
pub fn build_small_talk_reply(text: &str, name: &str) -> String {
    REPLY_COUNTER.with(|value| *value.borrow_mut() += 1);

    let original = text;
    let tokens = tokens_of(original);

    let emotion = super::behavior::read_emoji_emotion(original);
    let mut mood: Option<&str> = None;

    if let Some(emotion) = &emotion {
        mood = Some(
            data::lookup(EMOTION_MOODS, emotion.as_str())
                .copied()
                .unwrap_or("casual"),
        );
    } else if tokens
        .iter()
        .any(|token| SLANG_WORDS.contains(&token.as_str()))
    {
        mood = Some("casual");
    } else if original.trim().ends_with('?') {
        mood = Some("question");
    }

    let mut mood = mood.unwrap_or("");
    if mood.is_empty() || data::lookup(SMALL_TALK_REACTIONS, mood).is_none() {
        mood = if is_gibberish(original) {
            "gibberish"
        } else {
            "casual"
        };
    }

    if mood == "gibberish" {
        let keyboard_reply = GIBBERISH_REPLIES
            .iter()
            .find(|reply| reply.to_lowercase().contains("keyboard"))
            .copied()
            .unwrap_or(GIBBERISH_REPLIES[0]);
        let _ignored = pick_reply_variant(GIBBERISH_REPLIES, original, 7);
        return fill_reply_template(keyboard_reply, name, "", "");
    }

    if mood == "casual" {
        if tokens
            .iter()
            .any(|token| INDIFFERENCE_WORDS.contains(&token.as_str()))
        {
            for pair in small_talk_pairs("casual") {
                if pair.0.to_lowercase().contains("over it") {
                    return fill_reply_template(&join_pair(*pair), name, "", "");
                }
            }
        }
        if tokens
            .iter()
            .any(|token| LAUGHTER_WORDS.contains(&token.as_str()))
            && tokens.len() <= 3
        {
            for pair in small_talk_pairs("casual") {
                if pair.0.to_lowercase().contains("what's up") {
                    return fill_reply_template(&join_pair(*pair), name, "", "");
                }
            }
        }
    }

    let reply = small_talk_reply(mood, original);

    if mood == "laughter" {
        for pair in small_talk_pairs("laughter") {
            if pair.0.to_lowercase().contains("okay what happened") {
                return fill_reply_template(&join_pair(*pair), name, "", "");
            }
        }
    }

    fill_reply_template(&reply, name, "", "")
}

fn single_negations() -> Vec<&'static str> {
    data::topic_matching::NEGATION_WORDS
        .iter()
        .copied()
        .filter(|word| !word.contains(' '))
        .collect()
}

fn multi_negations() -> Vec<&'static str> {
    data::topic_matching::NEGATION_WORDS
        .iter()
        .copied()
        .filter(|word| word.contains(' '))
        .collect()
}

pub fn text_has_negation(text: &str) -> bool {
    let lowered = text.to_lowercase();
    let words: Vec<&str> = lowered.split_whitespace().collect();
    let singles = single_negations();
    if words.iter().any(|word| singles.contains(word)) {
        return true;
    }
    multi_negations()
        .iter()
        .any(|phrase| lowered.contains(phrase))
}

fn apply_negation_cap(score: f64, user_text: &str, reference_text: &str) -> f64 {
    if text_has_negation(reference_text) && !text_has_negation(user_text) {
        return score.min(0.5);
    }
    score
}

fn normalise_spaces(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Compare two strings and return a similarity score between 0 and 1.
pub fn smart_detection(s1: &str, s2: &str) -> f64 {
    if s1.is_empty() || s2.is_empty() {
        return 0.0;
    }
    let s1 = s1.trim().to_lowercase();
    let s2 = s2.trim().to_lowercase();

    let s1_padded = format!(" {} ", normalise_spaces(&s1));
    let s2_padded = format!(" {} ", normalise_spaces(&s2));

    if s2_padded.contains(&s1_padded) || s1_padded.contains(&s2_padded) {
        return 1.0;
    }

    let words1: Vec<&str> = s1.split_whitespace().collect();
    let words2: Vec<&str> = s2.split_whitespace().collect();

    if !words2.is_empty() && words2.iter().all(|word| words1.contains(word)) {
        return 1.0;
    }
    if !words1.is_empty() && words1.iter().all(|word| words2.contains(word)) {
        return 1.0;
    }

    let mut best = matching::ratio(&s1, &s2);

    for word in &words1 {
        let score = matching::ratio(word, &s2);
        if score > best {
            best = score;
        }
    }
    for word in &words2 {
        let score = matching::ratio(word, &s1);
        if score > best {
            best = score;
        }
    }

    if s2.contains(' ') {
        let reversed: String = words2.iter().rev().copied().collect::<Vec<_>>().join(" ");
        let score = matching::ratio(&s1, &reversed);
        if score > best {
            best = score;
        }
    }

    best
}

/// Validate the user's input against lesson content.
pub fn smart_validators(s1: &str, s2: &str, w1: &str, w2: &str) -> f64 {
    let s1 = s1.trim().to_lowercase();
    let s2 = s2.trim().to_lowercase();
    let w1 = w1.trim().to_lowercase();
    let w2 = w2.trim().to_lowercase();

    let keep = |text: &str| -> Vec<String> {
        extract_keywords(text)
            .split_whitespace()
            .filter(|word| !data::conversation_intents::COMMON_SHORT_WORDS.contains(word))
            .map(|word| word.to_string())
            .collect()
    };

    let s1_clean = keep(&s1);
    let s2_clean = keep(&s2);
    let w1_words: Vec<String> = w1
        .split_whitespace()
        .filter(|word| !data::conversation_intents::COMMON_SHORT_WORDS.contains(word))
        .map(|word| word.to_string())
        .collect();
    let w2_words: Vec<String> = w2
        .split_whitespace()
        .filter(|word| !data::conversation_intents::COMMON_SHORT_WORDS.contains(word))
        .map(|word| word.to_string())
        .collect();

    let overlap =
        |a: &[String], b: &[String]| -> usize { a.iter().filter(|word| b.contains(word)).count() };

    let min_overlap = MIN_OVERLAP as usize;
    let overlap1 = overlap(&s1_clean, &s2_clean);
    let overlap2 = overlap(&w1_words, &w2_words);
    let overlap3 = overlap(&s1_clean, &w2_words);
    let overlap4 = overlap(&w1_words, &s2_clean);

    if (overlap1 >= min_overlap || overlap2 >= min_overlap)
        && (overlap3 >= min_overlap || overlap4 >= min_overlap)
    {
        return apply_negation_cap(1.0, &s1, &s2);
    }
    if (overlap1 >= 1 || overlap2 >= 1) && (overlap3 >= 1 || overlap4 >= 1) {
        return apply_negation_cap(0.5, &s1, &s2);
    }

    let mut best = matching::ratio(&s1, &s2);

    for word in s1.split_whitespace() {
        best = best.max(matching::ratio(word, &s2));
    }
    for word in s2.split_whitespace() {
        best = best.max(matching::ratio(word, &s1));
    }
    for word in w1.split_whitespace() {
        best = best.max(matching::ratio(word, &w2));
    }
    for word in w2.split_whitespace() {
        best = best.max(matching::ratio(word, &w1));
    }

    if s2.contains(' ') {
        let reversed = s2.split_whitespace().rev().collect::<Vec<_>>().join(" ");
        best = best.max(matching::ratio(&s1, &reversed));
    }
    if w2.contains(' ') {
        let reversed = w2.split_whitespace().rev().collect::<Vec<_>>().join(" ");
        best = best.max(matching::ratio(&s1, &reversed));
    }

    apply_negation_cap(best, &s1, &s2)
}

/// Extract the words that carry meaning, dropping filler words.
pub fn extract_keywords(text: &str) -> String {
    let cleaned = words_only(text);
    let words: Vec<&str> = cleaned
        .split_whitespace()
        .filter(|word| !data::topic_matching::FILLER_WORDS.contains(word))
        .collect();
    if words.is_empty() {
        cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
    } else {
        words.join(" ")
    }
}

/// Remove command-style prefixes from user input (/lists, !functions, ...).
pub fn remove_command_prefix(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= 1 {
        return text.to_string();
    }
    let first = chars[0];
    if !data::topic_core::COMMAND_PREFIXES.contains(&first.to_string().as_str()) {
        return text.to_string();
    }
    let rest: String = chars[1..].iter().collect();
    let trimmed = rest.trim_start_matches(' ');
    trimmed.to_string()
}

/// Python's `round(value, digits)` (banker's rounding).
pub fn py_round(value: f64, digits: u32) -> f64 {
    let factor = 10f64.powi(digits as i32);
    let scaled = value * factor;
    let floor = scaled.floor();
    let diff = scaled - floor;
    let rounded = if (diff - 0.5).abs() < f64::EPSILON {
        if (floor as i64) % 2 == 0 {
            floor
        } else {
            floor + 1.0
        }
    } else {
        scaled.round()
    };
    rounded / factor
}
