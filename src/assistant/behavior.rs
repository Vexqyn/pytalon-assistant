//! Behaviour learning: Pytalon adapts to *how* the learner writes, never to
//! what they said. Ported from `pytalon_body/behavior_learner.py`.

use serde_json::{Map, Value};

use crate::static_database as data;
use crate::static_database::behavior_settings as settings;
use crate::static_database::emoji_database::{
    EMOJI_EMOTION, GENERATION_MARKERS, GENERATION_STYLE_EMOJI,
};

pub struct Signals {
    pub chars: i64,
    pub caps: bool,
    pub emoji: bool,
    pub question: bool,
    pub casual: bool,
    pub generation: Option<String>,
}

pub struct Traits {
    pub voice: String,
    pub likes_offers: bool,
    pub gentle_pacing: bool,
    pub revisited_topics: Vec<(String, i64)>,
    pub generation: Option<String>,
}

fn gen_z_emoji() -> Vec<&'static str> {
    EMOJI_EMOTION
        .iter()
        .map(|(emoji, _)| *emoji)
        .filter(|emoji| *emoji != "😂")
        .collect()
}

const MILLENNIAL_EMOJI: &[&str] = &["😂", "🤣", "😜", "😅", "😍", "🙌", "💕"];
const BOOMER_EMOJI: &[&str] = &["👍", "❤️", "😊", "😮", "🎉", "👋"];

fn guess_generation(text: &str) -> Option<String> {
    let mut scores: Vec<(String, i64)> = Vec::new();
    let gen_z = gen_z_emoji();

    let bump = |scores: &mut Vec<(String, i64)>, key: &str, amount: i64| {
        if let Some(entry) = scores.iter_mut().find(|(name, _)| name == key) {
            entry.1 += amount;
        } else {
            scores.push((key.to_string(), amount));
        }
    };

    for ch in text.chars() {
        let emoji = ch.to_string();
        if gen_z.contains(&emoji.as_str()) {
            bump(&mut scores, "gen_z", 1);
        } else if MILLENNIAL_EMOJI.contains(&emoji.as_str()) {
            bump(&mut scores, "millennial", 1);
        } else if BOOMER_EMOJI.contains(&emoji.as_str()) {
            bump(&mut scores, "boomer", 1);
        }
    }

    let lowered = text.to_lowercase();
    let words: Vec<String> = extract_ascii_words(&lowered);
    for (generation, markers) in GENERATION_MARKERS {
        if words.iter().any(|word| markers.contains(&word.as_str())) {
            bump(&mut scores, generation, 1);
        }
    }

    if scores.is_empty() {
        return None;
    }
    let mut best = scores[0].clone();
    for entry in &scores[1..] {
        if entry.1 > best.1 {
            best = entry.clone();
        }
    }
    Some(best.0)
}

fn extract_ascii_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_ascii_lowercase() || ch == '\'' {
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

/// The dominant emotion of the emojis in a message, or None.
pub fn read_emoji_emotion(text: &str) -> Option<String> {
    let mut counts: Vec<(String, i64)> = Vec::new();
    for ch in text.chars() {
        let emoji = ch.to_string();
        if let Some(emotion) = data::lookup(EMOJI_EMOTION, &emoji) {
            if let Some(entry) = counts.iter_mut().find(|(name, _)| name == emotion) {
                entry.1 += 1;
            } else {
                counts.push(((*emotion).to_string(), 1));
            }
        }
    }
    if counts.is_empty() {
        return None;
    }
    let mut best = counts[0].clone();
    for entry in &counts[1..] {
        if entry.1 > best.1 {
            best = entry.clone();
        }
    }
    Some(best.0)
}

/// One representative emoji for a generation (millennial when unknown).
fn style_emoji(generation: Option<&str>) -> &'static str {
    data::lookup(GENERATION_STYLE_EMOJI, generation.unwrap_or("millennial"))
        .copied()
        .unwrap_or("😄")
}

/// The greeting wave: no default generation, so an unknown style gets 😄.
fn wave_emoji(generation: Option<&str>) -> &'static str {
    generation
        .and_then(|name| data::lookup(GENERATION_STYLE_EMOJI, name).copied())
        .unwrap_or("😄")
}

/// Derive style signals from one learner message.
pub fn observe_text(text: &str) -> Signals {
    let lowered = text.to_lowercase();
    let words = extract_ascii_words(&lowered);
    let casual = words
        .iter()
        .any(|word| settings::BEHAVIOR_CASUAL_MARKERS.contains(&word.as_str()));

    let has_emoji = text.chars().any(|ch| {
        let code = ch as u32 as i64;
        settings::BEHAVIOR_EMOJI_RANGES
            .iter()
            .any(|(low, high)| code >= *low && code <= *high)
    });

    let caps = !text.is_empty()
        && text.to_uppercase() == text
        && text.chars().any(|ch| ch.is_alphabetic());

    Signals {
        chars: text.chars().count() as i64,
        caps,
        emoji: has_emoji,
        question: text.trim_end().ends_with('?'),
        casual,
        generation: guess_generation(text),
    }
}

fn counter(behavior: &Map<String, Value>, key: &str) -> i64 {
    behavior
        .get(key)
        .and_then(|value| value.as_i64())
        .or_else(|| {
            behavior
                .get(key)
                .and_then(|value| value.as_f64())
                .map(|value| value as i64)
        })
        .unwrap_or(0)
}

fn ratio(part: i64, total: i64) -> f64 {
    if total == 0 {
        0.0
    } else {
        part as f64 / total as f64
    }
}

/// Turn derived counters into learned traits.
pub fn evaluate(behavior: &Map<String, Value>, defer_count: i64) -> Traits {
    let messages = counter(behavior, "messages_total");
    let casual_ratio = ratio(counter(behavior, "casual_messages"), messages);
    let emoji_ratio = ratio(counter(behavior, "emoji_messages"), messages);

    let casual_enough = casual_ratio >= settings::BEHAVIOR_CASUAL_RATIO_THRESHOLD
        || emoji_ratio >= settings::BEHAVIOR_EMOJI_RATIO_THRESHOLD;

    let voice = if messages >= settings::BEHAVIOR_MIN_MESSAGES_FOR_VOICE && casual_enough {
        "casual"
    } else {
        "steady"
    };

    let yes = counter(behavior, "answer_yes");
    let no = counter(behavior, "answer_no");
    let total_answers = yes + no;

    let likes_offers = total_answers >= settings::BEHAVIOR_MIN_ANSWERS_FOR_OFFERS
        && yes >= no
        && ratio(yes, total_answers) >= settings::BEHAVIOR_LIKES_OFFERS_RATIO;

    let gentle_pacing = defer_count >= settings::BEHAVIOR_GENTLE_PACING_DEFERS
        || (total_answers >= settings::BEHAVIOR_GENTLE_MIN_ANSWERS && no > yes);

    let mut revisits: Vec<(String, i64)> = Vec::new();
    if let Some(Value::Object(map)) = behavior.get("topic_revisits") {
        for (topic, count) in map {
            let count = count.as_i64().unwrap_or(0);
            if count >= settings::BEHAVIOR_REVISIT_THRESHOLD {
                revisits.push((topic.clone(), count));
            }
        }
    }

    Traits {
        voice: voice.to_string(),
        likes_offers,
        gentle_pacing,
        revisited_topics: revisits,
        generation: None,
    }
}

pub fn detect_generation(behavior: &Map<String, Value>) -> Option<String> {
    let mut counts: Vec<(String, i64)> = Vec::new();
    for (key, value) in behavior {
        if let Some(rest) = key.strip_prefix("generation_") {
            counts.push((rest.to_string(), count_or_zero(value)));
        }
    }
    if counts.is_empty() || counts.iter().map(|(_, value)| *value).sum::<i64>() == 0 {
        return None;
    }
    let mut best = counts[0].clone();
    for entry in &counts[1..] {
        if entry.1 > best.1 {
            best = entry.clone();
        }
    }
    Some(best.0)
}

fn count_or_zero(value: &Value) -> i64 {
    value.as_i64().unwrap_or(0)
}

/// Merge lifetime memory with this session's live counters.
pub fn get_style_profile() -> Traits {
    let mut behavior = Map::new();
    let mut defer_count = 0;

    if let Ok(data) = crate::memory::store::load_long_term() {
        if let Some(Value::Object(stored)) = data.get("behavior") {
            behavior = stored.clone();
        }
        if let Some(Value::Object(prefs)) = data.get("preferences") {
            defer_count = prefs
                .get("defer_count")
                .and_then(|value| value.as_i64())
                .unwrap_or(0);
        }
    }

    let live = crate::memory::context::behavior_snapshot();
    for key in settings::BEHAVIOR_COUNTER_KEYS {
        if let Some(value) = live.get(*key) {
            let live_value = count_or_zero(value);
            let stored = counter(&behavior, key);
            behavior.insert((*key).to_string(), Value::from(stored + live_value));
        }
    }

    let live_messages = live.get("messages_total").map(count_or_zero).unwrap_or(0);
    let mut traits = if live_messages >= settings::BEHAVIOR_MIN_MESSAGES_FOR_VOICE {
        evaluate(&live, defer_count)
    } else {
        evaluate(&behavior, defer_count)
    };

    traits.generation = detect_generation(&behavior);
    traits
}

pub fn describe_behavior_lines(behavior: &Map<String, Value>) -> Vec<String> {
    let traits = evaluate(behavior, 0);
    let mut lines = Vec::new();

    let generation = detect_generation(behavior);
    let emoji = style_emoji(generation.as_deref());

    if traits.voice == "casual" {
        lines.push(format!(
            "   • Your style: casual {} — I'll match that vibe.",
            emoji
        ));
    } else {
        lines.push(format!(
            "   • Your style: steady and focused {} — I'll keep it clean.",
            emoji
        ));
    }

    if traits.likes_offers {
        lines.push(
            "   • You usually accept offers — I'll keep suggesting examples and practice."
                .to_string(),
        );
    }

    if !traits.revisited_topics.is_empty() {
        let mut tops = traits.revisited_topics.clone();
        tops.sort_by_key(|entry| std::cmp::Reverse(entry.1));
        let joined = tops
            .iter()
            .take(3)
            .map(|(topic, count)| format!("{} ({}×)", topic, count))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("   • Topics you revisited: {}", joined));
    }

    if let Some(generation) = detect_generation(behavior) {
        lines.push(format!(
            "   • Your emoji style: {} — I'll match it.",
            generation
        ));
    }

    lines
}

pub fn session_opening_line() -> String {
    let traits = get_style_profile();
    let generation = traits.generation.clone();
    let wave = wave_emoji(generation.as_deref());

    let is_young = matches!(generation.as_deref(), Some("gen_z") | Some("gen_alpha"));
    if traits.voice == "casual" || is_young {
        return format!(
            "Yo yo! {} What's on your mind? Type 'help' to see what I can do.",
            wave
        );
    }
    if traits.gentle_pacing {
        return format!(
            "Hi there! {} What's on your mind? No rush at all — type 'help' for options.",
            wave
        );
    }
    format!(
        "Hi there! {} What's on your mind? Type 'help' for options.",
        wave
    )
}

pub fn softened_prompt(text: &str) -> String {
    if let Ok(data) = crate::memory::store::load_long_term() {
        let defer_count = data
            .get("preferences")
            .and_then(|prefs| prefs.get("defer_count"))
            .and_then(|value| value.as_i64())
            .unwrap_or(0);
        if defer_count >= settings::BEHAVIOR_GENTLE_PACING_DEFERS {
            return text.replace(
                "Would you like me to teach you about",
                "No pressure at all — feel like learning about",
            );
        }
    }
    text.to_string()
}
