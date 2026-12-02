//! Static data ported from `static_database/small_talk.py`.
//!
//! Contents match the Python 2.3.01 database exactly. The sets are ported whole,
//! including ones the engine does not read yet, so the data stays comparable to
//! the reference the Rust port was verified against.
#![allow(clippy::all, dead_code)]

pub static SLANG_WORDS: &'static [&'static str] = &[
    "ahoy", "bet", "brah", "bro", "bruh", "deadass", "dude", "dunno", "fam", "fr", "frfr",
    "frfrfr", "gang", "gyat", "haha", "hahaha", "hehe", "highkey", "idk", "ikr", "kinda", "lmao",
    "locked", "lol", "loll", "lowkey", "man", "mate", "nah", "nahh", "nay", "ngl", "ngmi", "omg",
    "ong", "ouch", "ouchie", "periodt", "rly", "rn", "rofl", "sheesh", "sigma", "skibidi", "slaps",
    "slay", "sorta", "tbh", "vibe", "vibes", "whatever", "wtf", "wth", "yasss", "yeet",
];

pub static SMALL_TALK_REACTIONS: &'static [(
    &'static str,
    &'static [(&'static str, Option<&'static str>)],
)] = &[
    (
        "greeting",
        &[
            ("Hey $name! 😄", Some("What's up?")),
            ("Yo! 😄", Some("What's going on?")),
            ("Hey hey! 😄", Some("How's it going?")),
        ],
    ),
    (
        "casual",
        &[
            ("haha what's up? 😄", None),
            (
                "Sounds like you're over it right now 😅",
                Some("want to just chat, or is something bugging you?"),
            ),
            ("bet 😄", Some("so what are we talking about?")),
            ("lolll 😂", None),
            ("ok but fr 😄", Some("so what are we on about?")),
        ],
    ),
    (
        "laughter",
        &[
            ("💀 okay what happened? tell me", None),
            ("haha! 😄", Some("what was the joke?")),
            ("big laugh 😂", None),
        ],
    ),
    (
        "sadness",
        &[
            ("I hear you — that's a tough one. 💙", None),
            ("sending you a hug 🤍", None),
            ("oof, that got heavy 😢", None),
        ],
    ),
    (
        "excitement",
        &[
            ("no way! 😮 that's exciting", Some("tell me more!")),
            ("oh nice! 😄", None),
        ],
    ),
    (
        "question",
        &[
            (
                "oh good question 🤔",
                Some("what exactly are you wondering?"),
            ),
            ("great question 😄", None),
        ],
    ),
    (
        "approval",
        &[("no cap! 😎", None), ("bet 😄", None), ("fr fr 😄", None)],
    ),
    (
        "gratitude",
        &[("anytime, $name! 💙", None), ("of course! 😄", None)],
    ),
    (
        "anger",
        &[
            (
                "I can tell that's frustrating 😠",
                Some("want to talk about it?"),
            ),
            ("oof, that's annoying 😤", None),
        ],
    ),
    (
        "confusion",
        &[
            (
                "no worries, it can be confusing 🤨",
                Some("want me to explain it another way?"),
            ),
            ("hmm 🤔", None),
        ],
    ),
    (
        "curiosity",
        &[
            ("oh I like that 🤔", Some("tell me more?")),
            ("interesting! 😄", None),
        ],
    ),
    (
        "shock",
        &[("whoa 😮", Some("wait, what?")), ("no way 😮", None)],
    ),
    (
        "confidence",
        &[("love the confidence 💪", None), ("that's huge 😄", None)],
    ),
    (
        "exhaustion",
        &[
            ("sounds exhausting 😮‍💨", Some("take a breath?")),
            ("that's rough 😔", None),
        ],
    ),
    ("love", &[("aww 😍", None), ("that's sweet 💖", None)]),
];

pub static SMALL_TALK_FOLLOWUPS: &'static [&'static str] = &[
    "So, what's on your mind?",
    "Anyway — what are we learning today?",
    "How's your day going?",
    "What's the latest with you?",
];

pub static GIBBERISH_REPLIES: &'static [&'static str] = &[
    "Ha, did you fall asleep on your keyboard? 😄 What were you going to say?",
    "lolll, I lost the thread 😂 Say that again?",
    "hmm, my brain just buffered 🤔 Try putting that another way?",
    "ok but what even means that 😅",
];

pub static EMOJI_REPLES: &'static [(
    &'static str,
    &'static [(&'static str, Option<&'static str>)],
)] = &[
    (
        "amusement",
        &[
            ("💀 okay what happened? tell me", None),
            ("lolll 😂", Some("What was the joke?")),
            ("haha! 😄", None),
        ],
    ),
    (
        "happiness",
        &[("Glad that made you happy! 😊", None), ("Yay! 😄", None)],
    ),
    (
        "sadness",
        &[
            ("I hear you — that's a tough one. 💙", None),
            ("sending you a hug 🤍", None),
            ("that really got to you 😢", None),
        ],
    ),
    (
        "anger",
        &[
            ("I can tell that's frustrating. I'm here to help.", None),
            ("oof, that's annoying 😤", None),
        ],
    ),
    (
        "confusion",
        &[
            ("That's confusing, I get it. Want me to explain?", None),
            ("hmm, we can untangle that 🤨", None),
        ],
    ),
    (
        "approval",
        &[
            ("Nice! Glad that worked for you. ✨", None),
            ("bet! 😄", None),
        ],
    ),
    (
        "gratitude",
        &[("You're welcome! 💙", None), ("anytime! 😄", None)],
    ),
    ("love", &[("That's sweet! 💖", None), ("aww 😍", None)]),
    (
        "sarcasm",
        &[
            ("I see what you did there. 😄", None),
            ("fair point 😄", None),
        ],
    ),
    ("mockery", &[("Fair point! 😄", None), ("haha ok 😄", None)]),
    (
        "awkwardness",
        &[
            ("Awkward moment, huh? We've all been there.", None),
            ("lol we all have 😄", None),
        ],
    ),
    (
        "exhaustion",
        &[
            ("Sounds exhausting. Take a breath! 💙", None),
            ("go easy on yourself 😔", None),
        ],
    ),
    (
        "curiosity",
        &[
            ("Curious about that? Ask away! 😄", None),
            ("ooh good one 🤔", None),
        ],
    ),
    (
        "shock",
        &[("Wow, that's a surprise! 😮", None), ("no way 😮", None)],
    ),
    (
        "confidence",
        &[
            ("Love the confidence! 💪", None),
            ("that's awesome 😄", None),
        ],
    ),
    (
        "excitement",
        &[("That's exciting! 🎉", None), ("no way! 😮", None)],
    ),
];

pub static STRETCH_PATTERN: &'static str = "(.)\\1{2,}";

pub static COMMON_WORDS: &'static [&'static str] = &[
    "the", "be", "to", "of", "and", "a", "in", "that", "have", "i", "it", "for", "not", "on",
    "with", "he", "as", "you", "do", "at", "this", "but", "his", "by", "from", "they", "we", "say",
    "her", "she", "or", "an", "will", "my", "one", "all", "would", "there", "their", "what", "so",
    "up", "out", "if", "about", "who", "get", "which", "go", "me", "when", "make", "can", "like",
    "time", "no", "just", "him", "know", "take", "people", "into", "year", "your", "good", "some",
    "could", "them", "see", "other", "than", "then", "now", "look", "only", "come", "its", "over",
    "think", "also", "back", "after", "use", "two", "how", "our", "work", "first", "well", "way",
    "even", "new", "want", "because", "any", "these", "give", "day", "most", "us", "is", "are",
    "was", "were", "been", "being", "have", "has", "had", "does", "did", "doing", "done", "am",
    "art", "area", "thing", "things",
];

// --- Compositional small-talk pools -------------------------------------
// Replies for the small-talk kinds below are assembled from slots rather than
// picked whole: a status that answers the message, an occasional personal
// touch, and a question handed back. Sharing pools across turns is what keeps
// the same kind from repeating the same sentence.

/// Small-talk kinds and the phrases that mark them. The first kind whose
/// phrase appears in the message wins, so the order is deliberate.
pub static SMALL_TALK_KINDS: &'static [(&'static str, &'static [&'static str])] = &[
    (
        "miss_me",
        &[
            "long time no see",
            "miss me",
            "missed me",
            "where have you been",
            "where you been",
            "its been a while",
            "it's been a while",
        ],
    ),
    (
        "what_are_you_doing",
        &[
            "what are you up to",
            "what you up to",
            "what are you doing",
            "whatcha doing",
            "watcha doing",
            "are you busy",
            "what's on your mind",
            "whats on your mind",
        ],
    ),
    (
        "anything_new",
        &[
            "anything new",
            "any news",
            "what's new with you",
            "whats new with you",
            "what is new with you",
            "what's new",
            "whats new",
        ],
    ),
    (
        "how_are_you",
        &[
            "how are you",
            "how're you",
            "how you been",
            "how have you been",
            "how are things",
            "how's it going",
            "hows it going",
            "how is it going",
            "how's life",
            "hows life",
            "how is life",
            "how's your day",
            "hows your day",
            "how is your day",
        ],
    ),
    (
        "you_ok",
        &[
            "you good",
            "you okay",
            "you alright",
            "are you okay",
            "are you alright",
            "are you good",
        ],
    ),
    (
        "whats_up",
        &[
            "what's up",
            "whats up",
            "wassup",
            "what's good",
            "whats good",
        ],
    ),
];

/// Per kind: the statuses that answer it, and the questions handed back.
pub static SMALL_TALK_SLOTS: &'static [(
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
)] = &[
    (
        "anything_new",
        &[
            "Not much on my end",
            "Same old, same old here",
            "Pretty quiet over here",
            "Nothing new on my side",
            "Honestly, not much is new with me",
        ],
        &[
            "What about you — anything new?",
            "What's new with you?",
            "Anything going on with you?",
            "How about your side?",
        ],
    ),
    (
        "how_are_you",
        &[
            "I'm doing great",
            "I'm good, thanks for asking",
            "Doing well",
            "All good on my end",
            "Pretty good today",
        ],
        &[
            "How about you?",
            "How's your day going?",
            "How are you doing?",
            "What about you?",
        ],
    ),
    (
        "you_ok",
        &[
            "Yeah, I'm good",
            "All good here",
            "Yep, I'm fine",
            "I'm alright, thanks",
        ],
        &["What about you?", "You doing okay?", "How about you?"],
    ),
    (
        "whats_up",
        &[
            "Not a lot, honestly",
            "Just hanging out, ready to help",
            "Same as always — here for you",
            "Not much, just chilling",
        ],
        &[
            "What's up with you?",
            "What are you up to?",
            "So what's going on?",
        ],
    ),
    (
        "what_are_you_doing",
        &[
            "Just hanging out, waiting for a good question",
            "Nothing much — I'm all yours",
            "Not busy at all",
            "Just here, ready to teach some Python",
        ],
        &[
            "What are you up to?",
            "What's on your mind?",
            "So what do you want to dig into?",
        ],
    ),
    (
        "miss_me",
        &[
            "Aww, good to see you again",
            "Hey, it's been a while!",
            "Missed you too",
            "Welcome back",
        ],
        &[
            "So what have you been up to?",
            "What brings you back?",
            "What are we getting into today?",
        ],
    ),
    (
        "question",
        &[
            "Good question",
            "Ooh, good one",
            "Hmm, let me think",
            "Nice question",
        ],
        &[
            "What exactly are you wondering about?",
            "What would you like to know?",
            "What are the details?",
        ],
    ),
];

/// A short personal note about Pytalon, sprinkled in now and then.
pub static SM_TOUCH: &'static [&'static str] = &[
    "Still just a bunch of if/else in a trench coat",
    "Still running on pure logic, no AI under the hood",
    "Still here, ready when you are",
    "Your local Python buddy, as always",
];

/// Emoji used to echo a feeling the learner brought with them.
pub static SM_MOOD_EMOJI: &'static [(&'static str, &'static str)] = &[
    ("happiness", "😄"),
    ("casual", "😄"),
    ("laughter", "😂"),
    ("sadness", "💙"),
    ("anger", "😤"),
    ("confusion", "🤔"),
    ("approval", "😎"),
    ("gratitude", "💙"),
    ("love", "💖"),
    ("excitement", "😮"),
    ("curiosity", "🤔"),
    ("shock", "😮"),
    ("confidence", "💪"),
    ("exhaustion", "😮‍💨"),
    ("question", "🤔"),
    ("sarcasm", "😄"),
    ("mockery", "😄"),
    ("awkwardness", "😅"),
];
