//! The interactive practice engine. Ported from `utils.py`.

use std::cell::RefCell;

use crate::assistant::get_global_valid_input;
use crate::console;
use crate::memory::context;
use crate::sandbox::PracticeEngine;
use crate::static_database::practice_runtime::*;
use crate::static_database::practice_specs::OutputSpec;

use super::reply::print_global_separator;

const STEP_LIMIT: u64 = 200_000;

struct PracticeExit;

thread_local! {
    static ENGINE: RefCell<Option<PracticeEngine>> = const { RefCell::new(None) };
}

fn with_sandbox<R>(f: impl FnOnce(&PracticeEngine) -> R) -> Option<R> {
    ENGINE.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            *slot = PracticeEngine::start();
        }
        slot.as_ref().map(f)
    })
}

fn normalize_line(line: &str) -> String {
    line.trim()
        .to_lowercase()
        .trim_end_matches(|ch: char| "!?.".contains(ch))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn classify_line(line: &str) -> Option<&'static str> {
    let key = normalize_line(line);
    if EXIT_TOKENS.contains(&key.as_str()) {
        return Some("exit");
    }
    if CODE_END_TOKENS.contains(&key.as_str()) {
        return Some("done");
    }
    if EXIT_PHRASES.iter().any(|phrase| key.contains(phrase)) {
        return Some("exit");
    }
    if ["exit()", "quit()", "sys.exit()", "exit ()", "quit ()"].contains(&key.as_str()) {
        return Some("exit");
    }
    None
}

fn is_stray_answer(lines: &[String], line: &str) -> bool {
    if !lines.is_empty() {
        return false;
    }
    let key = normalize_line(line);
    if ANSWER_TOKENS.contains(&key.as_str()) {
        console::say(&format!(
            "🤖 I ignored '{}' — that looked like an answer, not code.",
            line.trim()
        ));
        return true;
    }
    false
}

fn read_practice_code() -> Result<Vec<String>, PracticeExit> {
    let mut lines: Vec<String> = Vec::new();
    loop {
        let line = console::ask_plain();
        match classify_line(&line) {
            Some("exit") => return Err(PracticeExit),
            Some("done") => return Ok(lines),
            _ => {}
        }
        if is_stray_answer(&lines, &line) {
            continue;
        }
        lines.push(line);
    }
}

fn persist_behavior() {
    let delta = context::get_behavior_delta();
    crate::memory::store::remember_behavior_snapshot(&delta);
    context::mark_behavior_persisted();
}

/// Run one interactive practice session for a topic.
pub fn run_practice_session(topic_name: &str) -> bool {
    let Some(spec) = crate::plugins::host().practice(topic_name) else {
        return false;
    };

    print_global_separator();
    console::say(&format!("🧪 INTERACTIVE PRACTICE: {}", topic_name));
    print_global_separator();

    console::say("\n📋 TASK:");
    console::say(spec.instructions);

    console::say("\n💡 EXAMPLE SOLUTION:");
    console::say(spec.example);

    console::say(&format!("\n🔑 Hints: {}", spec.hints.join(", ")));

    context::note_event("practice_start");

    let mut empty_streak: i64 = 0;
    let mut stray_round = 0;

    loop {
        console::say(
            "\n📝 ENTER YOUR PYTHON CODE (type 'DONE' on a new line when finished; say 'skip' or 'exit' to leave):",
        );
        print_global_separator();

        let lines = match read_practice_code() {
            Ok(lines) => lines,
            Err(PracticeExit) => {
                console::say("\n👋 No problem — leaving practice. You can come back anytime!");
                crate::memory::store::remember_practice(topic_name, false);
                persist_behavior();
                return false;
            }
        };

        if lines.is_empty() {
            empty_streak += 1;
            if empty_streak >= MAX_EMPTY_SUBMISSIONS {
                print_global_separator();
                console::say("✅ No worries — skipping practice. You can always come back later!");
                print_global_separator();
                crate::memory::store::remember_practice(topic_name, false);
                persist_behavior();
                return false;
            }
            print_global_separator();
            console::say(&format!(
                "📝 Type some Python code, or say 'skip' to move on ({}/{}).",
                empty_streak, MAX_EMPTY_SUBMISSIONS
            ));
            print_global_separator();
            continue;
        }

        empty_streak = 0;
        let code = lines.join("\n");
        stray_round += 1;
        if stray_round > 50 {
            return false;
        }

        let probe = match &spec.output {
            OutputSpec::FunctionReturn { name, inputs } => Some((*name, *inputs)),
            OutputSpec::AnyStdout => None,
        };

        let inputs: Vec<String> = crate::static_database::practice_data::PRACTICE_INPUT_RESPONSES
            .iter()
            .map(|value| (*value).to_string())
            .collect();

        let Some(result) = with_sandbox(|sandbox| sandbox.run(&code, &inputs, probe, STEP_LIMIT))
        else {
            print_global_separator();
            console::say("🤔 The Python engine could not start just now. Have another go!");
            print_global_separator();
            continue;
        };

        if result.status == "syntax" {
            print_global_separator();
            console::say(&format!(
                "🤔 That has a syntax problem ({}). Have another go!",
                result.msg
            ));
            print_global_separator();
            continue;
        }

        if result.status == "unsafe" {
            print_global_separator();
            console::say(&format!("🛡️ {}. Try a safer version!", result.msg));
            print_global_separator();
            continue;
        }

        if result.status != "ok" {
            print_global_separator();
            console::say(&format!("❌ Not quite. {}", result.msg));
            print_global_separator();
            console::say("🔄 Try again, or say 'skip' to move on.");
            console::say("");
            continue;
        }

        // Decide whether the run produced real observable output.
        let mut passed = false;
        let mut detail = String::new();
        if let Some(probe_value) = &result.probe {
            passed = true;
            detail = format!("returned {}", probe_value);
        }
        if !result.stdout.trim().is_empty() {
            passed = true;
            detail = result.stdout.clone();
        }

        if !passed {
            print_global_separator();
            console::say("❌ Not quite. the code ran but produced no observable output");
            print_global_separator();
            console::say("🔄 Try again, or say 'skip' to move on.");
            console::say("");
            continue;
        }

        print_global_separator();
        console::say("✅ Nice — it runs safely and shows real output!");
        if !detail.is_empty() {
            console::say(&format!("\n📤 YOUR OUTPUT:\n{}", detail));
        }
        print_global_separator();

        context::note_event("practice_pass");

        crate::memory::store::remember_practice(topic_name, true);
        crate::memory::store::remember_topic_completed(topic_name);
        let recap = crate::memory::store::build_topic_saved_summary(topic_name);
        if !recap.is_empty() {
            console::say(&recap);
        }

        persist_behavior();
        return true;
    }
}

/// Ask whether the learner wants to practice (used by simple lessons).
pub fn offer_practice(prompt: &str, topic_name: &str, success_line: &str) {
    let answer = get_global_valid_input(prompt);
    if answer == "yes" {
        context::set_state("practice");
        let ok = run_practice_session(topic_name);
        context::set_state("topic");
        if ok {
            console::say(success_line);
        }
    } else if answer == "no" || answer == "exit" {
        console::say("\n✅ No worries — skipping practice. You can always come back later!");
    }
}
