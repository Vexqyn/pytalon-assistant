//! Shared text helpers: the custom matcher, keyword extraction and the
//! small-talk builder. Ported from `utils.py` and the helpers it uses.

use std::cell::RefCell;
use std::collections::VecDeque;

use crate::static_database as data;
use crate::static_database::small_talk::{
    COMMON_WORDS, GIBBERISH_REPLIES, SLANG_WORDS, SMALL_TALK_KINDS, SMALL_TALK_REACTIONS,
    SMALL_TALK_SLOTS, SM_MOOD_EMOJI, SM_TOUCH,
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
    // Key the reply on the message's core meaning: a leading filler word ("so",
    // "well", "hey", ...) is dropped, so a casual opener like
    // "so, anything new from you?" reacts to the same entry as
    // "anything new from you?".
    let key = format!("{}|{}", mood, small_talk_core(text));
    let mut index = (crc32(key.as_bytes()) as usize) % pairs.len();
    let mut reply = join_pair(pairs[index]);

    if reply_in_history(&reply) {
        index = (index + 1) % pairs.len();
        reply = join_pair(pairs[index]);
    }

    reply_history_push(&reply);
    reply
}

/// The message as the small-talk engine keys on it: lowercased and shrunk, with
/// any leading filler words stripped so an opener does not change the reply.
fn small_talk_core(text: &str) -> String {
    let shrunk = shrink_stretched(text);
    let words: Vec<&str> = shrunk.split_whitespace().collect();
    let start = words
        .iter()
        .position(|word| !data::topic_matching::FILLER_WORDS.contains(&clean_token(word)))
        .unwrap_or(0);
    words[start..].join(" ")
}

/// Trim stray punctuation from a token's ends so a typo like `hello/` is read
/// the same as `hello`. Inner apostrophes are kept (`don't`).
pub(crate) fn clean_token(word: &str) -> &str {
    word.trim_matches(|ch: char| !ch.is_alphanumeric() && ch != '\'')
}

fn tokens_of(text: &str) -> Vec<String> {
    shrink_stretched(text)
        .split_whitespace()
        .map(clean_token)
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

fn next_turn() -> u64 {
    REPLY_COUNTER.with(|value| {
        let mut value = value.borrow_mut();
        *value += 1;
        *value
    })
}

/// The message as the kind detector reads it: lowercased, un-stretched and
/// stripped of stray punctuation.
fn small_talk_norm(text: &str) -> String {
    tokens_of(text).join(" ")
}

/// The small-talk kind a message is asking about, if it matches a known one.
fn detect_small_talk_kind(norm: &str) -> Option<&'static str> {
    SMALL_TALK_KINDS
        .iter()
        .find(|(_, phrases)| phrases.iter().any(|phrase| norm.contains(phrase)))
        .map(|(kind, _)| *kind)
}

/// The mood to react with, read from an emoji, slang, or a trailing question.
fn mood_for(text: &str, tokens: &[String], emotion: Option<&str>) -> &'static str {
    if let Some(emotion) = emotion {
        return data::lookup(EMOTION_MOODS, emotion)
            .copied()
            .unwrap_or("casual");
    }
    if tokens
        .iter()
        .any(|token| SLANG_WORDS.contains(&token.as_str()))
    {
        return "casual";
    }
    if text.trim().ends_with('?') {
        return "question";
    }
    ""
}

/// The emoji that echoes a mood back to the learner.
fn mood_emoji(mood: &str) -> &'static str {
    data::lookup(SM_MOOD_EMOJI, mood).copied().unwrap_or("😄")
}

fn slots_for(kind: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    SMALL_TALK_SLOTS
        .iter()
        .find(|(name, _, _)| *name == kind)
        .map(|(_, states, asks)| (*states, *asks))
}

/// Pick one fragment, keyed by slot and turn so repeated turns stay varied.
fn pick<'a>(pool: &'a [&'a str], key: &str, salt: u64) -> &'a str {
    let index = (crc32(format!("{key}|{salt}").as_bytes()) as usize) % pool.len();
    pool[index]
}

/// Assemble one reply from slots: a status that answers the message, an
/// occasional personal touch, and a question handed back.
fn assemble_reply(states: &[&str], asks: &[&str], kind: &str, salt: u64, emoji: &str) -> String {
    let mut sentences = vec![pick(states, &format!("{kind}|status"), salt).to_string()];
    if salt.is_multiple_of(3) {
        sentences.push(pick(SM_TOUCH, &format!("{kind}|touch"), salt).to_string());
    }
    let mut reply = sentences.join(". ");
    if !asks.is_empty() {
        reply.push_str(". ");
        reply.push_str(pick(asks, &format!("{kind}|ask"), salt));
    }
    if !emoji.is_empty() {
        reply.push(' ');
        reply.push_str(emoji);
    }
    reply
}

/// Answer a recognised small-talk kind by composing fragments, recombining
/// until the result has not just been said.
fn compose_reply(kind: &str, turn: u64, name: &str, emoji: &str) -> String {
    let Some((states, asks)) = slots_for(kind) else {
        return fill_reply_template(
            "I'm listening, $name. 😄 what's on your mind?",
            name,
            "",
            "",
        );
    };

    let mut filled = String::new();
    for salt in (turn..).take(8) {
        let draft = assemble_reply(states, asks, kind, salt, emoji);
        filled = fill_reply_template(&draft, name, "", "");
        if !reply_in_history(&filled) {
            break;
        }
    }
    reply_history_push(&filled);
    filled
}

/// React to a message whose kind we don't recognise: emoji, slang, laughter,
/// gibberish, or a bare question that isn't one of the known small-talk ones.
fn build_reaction_reply(text: &str, tokens: &[String], name: &str) -> String {
    let emotion = super::behavior::read_emoji_emotion(text);
    let mut mood = mood_for(text, tokens, emotion.as_deref());
    if mood.is_empty() || data::lookup(SMALL_TALK_REACTIONS, mood).is_none() {
        mood = if is_gibberish(text) {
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

    let reply = small_talk_reply(mood, text);

    if mood == "laughter" {
        for pair in small_talk_pairs("laughter") {
            if pair.0.to_lowercase().contains("okay what happened") {
                return fill_reply_template(&join_pair(*pair), name, "", "");
            }
        }
    }

    fill_reply_template(&reply, name, "", "")
}

/// Build one natural small-talk reply.
///
/// A message that asks a real small-talk question — "how are you", "anything
/// new", "what's up" — is answered from fragments (a status, sometimes a
/// personal note, and a question back) so it reads as a reply rather than one
/// canned line. Anything else falls back to reacting to its tone.
pub fn build_small_talk_reply(text: &str, name: &str) -> String {
    let turn = next_turn();
    let tokens = tokens_of(text);
    let norm = small_talk_norm(text);
    let emotion = super::behavior::read_emoji_emotion(text);
    let mood = mood_for(text, &tokens, emotion.as_deref());
    let emoji = if emotion.is_some() {
        mood_emoji(if mood.is_empty() { "casual" } else { mood })
    } else {
        ""
    };

    if let Some(kind) = detect_small_talk_kind(&norm) {
        return compose_reply(kind, turn, name, emoji);
    }
    if mood == "question" {
        return compose_reply("question", turn, name, emoji);
    }
    build_reaction_reply(text, &tokens, name)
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

    // difflib's ratio misses small typos on short strings; scirs2-text's pure
    // edit-distance similarity catches them, so take the better of the two.
    let mut best = matching::ratio(&s1, &s2).max(
        scirs2_text::text_similarity::edit_distance_similarity(&s1, &s2),
    );

    for word in &words1 {
        let score = matching::ratio(word, &s2).max(
            scirs2_text::text_similarity::edit_distance_similarity(word, &s2),
        );
        if score > best {
            best = score;
        }
    }
    for word in &words2 {
        let score = matching::ratio(word, &s1).max(
            scirs2_text::text_similarity::edit_distance_similarity(word, &s1),
        );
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_talk_core_ignores_a_leading_filler() {
        // A casual opener like "so," must not change which reply is chosen.
        assert_eq!(
            small_talk_core("so, anything new from you?"),
            small_talk_core("anything new from you?")
        );
    }

    #[test]
    fn openers_do_not_hide_the_small_talk_kind() {
        // A leading filler must not stop the message being read as "anything new".
        assert_eq!(
            detect_small_talk_kind(&small_talk_norm("so, anything new from you?")),
            Some("anything_new")
        );
        assert_eq!(
            detect_small_talk_kind(&small_talk_norm("well, anything new from you?")),
            Some("anything_new")
        );
    }

    #[test]
    fn small_talk_questions_get_a_composed_answer() {
        // "anything new from you?" is answered with a sentence, not dropped into
        // the terse canned "question" reaction.
        let reply = build_small_talk_reply("anything new from you?", "there");
        assert!(
            reply.contains('.'),
            "expected a composed reply, got {reply:?}"
        );
        assert!(
            !reply.to_lowercase().contains("good question"),
            "should not fall into the question bucket: {reply:?}"
        );
    }

    #[test]
    fn small_talk_answers_are_composed_from_the_pool() {
        // The answer asks a question back, drawn from the kind's own pool.
        let reply = build_small_talk_reply("anything new from you?", "there");
        let (_, asks) = slots_for("anything_new").expect("anything_new slots");
        assert!(
            asks.iter().any(|ask| reply.contains(ask)),
            "expected a question from the pool back, got {reply:?}"
        );
    }

    #[test]
    fn small_talk_stays_varied_across_turns() {
        let replies: std::collections::HashSet<String> = (0..6)
            .map(|_| build_small_talk_reply("how are you?", "there"))
            .collect();
        assert!(replies.len() > 1, "expected variety, got {replies:?}");
    }
}
