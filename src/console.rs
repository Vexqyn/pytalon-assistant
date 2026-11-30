//! One console behind every prompt: Rustyline in a real terminal, plain
//! stdin when output is piped (so scripted runs behave like Python's).

use std::cell::RefCell;
use std::io::{IsTerminal, Write};

use rustyline::completion::{Completer, Pair};
use rustyline::error::ReadlineError;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::history::FileHistory;
use rustyline::validate::Validator;
use rustyline::{Config, Context, Editor, Helper};

/// Why the current session stopped early. Carried through an unwind so that a
/// prompt failing deep inside a lesson ends the session exactly like Python's
/// `EOFError` / `KeyboardInterrupt` do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppExit {
    Interrupted,
    Eof,
    Clean,
}

pub fn exit_session(reason: AppExit) -> ! {
    std::panic::panic_any(reason)
}

/// True when a caught panic payload is one of ours.
pub fn as_app_exit(payload: &(dyn std::any::Any + Send)) -> Option<AppExit> {
    payload.downcast_ref::<AppExit>().copied()
}

const COMMANDS: &[&str] = &[
    "show topics",
    "teach me",
    "what do you remember?",
    "export memory",
    "help",
    "exit",
    "yes",
    "no",
    "not now",
    "skip",
];

struct PytalonHelper {
    suggestions: Vec<String>,
}

impl Helper for PytalonHelper {}
impl Validator for PytalonHelper {}
impl Highlighter for PytalonHelper {}

impl Hinter for PytalonHelper {
    type Hint = String;

    fn hint(&self, line: &str, _pos: usize, _ctx: &Context<'_>) -> Option<String> {
        if line.is_empty() {
            return None;
        }
        let lowered = line.to_lowercase();
        self.suggestions
            .iter()
            .find(|candidate| {
                candidate.to_lowercase().starts_with(&lowered) && candidate.len() > line.len()
            })
            .map(|candidate| candidate[line.len()..].to_string())
    }
}

impl Completer for PytalonHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        let start = line[..pos]
            .rfind(char::is_whitespace)
            .map(|i| i + 1)
            .unwrap_or(0);
        let prefix = line[start..pos].to_lowercase();
        let matches = self
            .suggestions
            .iter()
            .filter(|candidate| candidate.to_lowercase().starts_with(&prefix))
            .map(|candidate| Pair {
                display: candidate.clone(),
                replacement: candidate.clone(),
            })
            .collect();
        Ok((start, matches))
    }
}

struct Console {
    editor: Option<Editor<PytalonHelper, FileHistory>>,
    interactive: bool,
}

impl Console {
    fn new() -> Self {
        let interactive = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
        Console {
            editor: None,
            interactive,
        }
    }
}

thread_local! {
    static CONSOLE: RefCell<Console> = RefCell::new(Console::new());
}

/// Set up history, completions and the quiet exit path. Called once from `main`.
pub fn init() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.payload().downcast_ref::<AppExit>().is_some() {
            return;
        }
        default_hook(info);
    }));

    CONSOLE.with(|console| {
        let mut console = console.borrow_mut();
        if !console.interactive {
            return;
        }
        let config = Config::builder().auto_add_history(true).build();
        let Ok(mut editor) =
            Editor::<PytalonHelper, FileHistory>::with_history(config, FileHistory::new())
        else {
            console.interactive = false;
            return;
        };

        let mut suggestions: Vec<String> = crate::static_database::TOPICS
            .iter()
            .map(|(_, name)| (*name).to_string())
            .collect();
        suggestions.extend(COMMANDS.iter().map(|command| (*command).to_string()));
        editor.set_helper(Some(PytalonHelper { suggestions }));

        let history = crate::memory::store::find_project_root().join(".pytalon_history");
        let _ = editor.load_history(&history);
        console.editor = Some(editor);
    });
}

pub fn save_history() {
    CONSOLE.with(|console| {
        let mut console = console.borrow_mut();
        if let Some(editor) = console.editor.as_mut() {
            let history = crate::memory::store::find_project_root().join(".pytalon_history");
            let _ = editor.save_history(&history);
        }
    });
}

/// True when a person is typing at a terminal (not a piped script).
pub fn is_interactive() -> bool {
    CONSOLE.with(|console| console.borrow().interactive)
}

/// Print one line.
pub fn say(text: &str) {
    println!("{}", text);
}

/// Print without a trailing newline.
pub fn say_inline(text: &str) {
    print!("{}", text);
    let _ = std::io::stdout().flush();
}

pub fn flush() {
    let _ = std::io::stdout().flush();
}

fn read_plain() -> String {
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(0) => exit_session(AppExit::Eof),
        Ok(_) => {}
        Err(_) => exit_session(AppExit::Eof),
    }
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
    line
}

/// Ask one question. `prompt` is printed exactly as given.
pub fn ask(prompt: &str) -> String {
    let interactive = CONSOLE.with(|console| console.borrow().interactive);
    if !interactive {
        say_inline(prompt);
        flush();
        return read_plain();
    }

    // Rustyline's Windows console backend measures the prompt as plain text, so a
    // styled prompt panics there ("content should not be styled directly").
    let display = if cfg!(windows) {
        prompt.to_string()
    } else {
        format!("\x1b[36m{}\x1b[0m", prompt)
    };
    let answer = CONSOLE.with(|console| {
        let mut console = console.borrow_mut();
        let editor = console.editor.as_mut()?;
        Some(editor.readline(&display))
    });

    match answer {
        Some(Ok(line)) => line,
        Some(Err(ReadlineError::Interrupted)) => exit_session(AppExit::Interrupted),
        Some(Err(ReadlineError::Eof)) => exit_session(AppExit::Eof),
        Some(Err(_)) => exit_session(AppExit::Eof),
        None => {
            say_inline(prompt);
            flush();
            read_plain()
        }
    }
}

/// Read one line with no prompt (practice code entry).
pub fn ask_plain() -> String {
    let interactive = CONSOLE.with(|console| console.borrow().interactive);
    if !interactive {
        return read_plain();
    }
    let answer = CONSOLE.with(|console| {
        let mut console = console.borrow_mut();
        let editor = console.editor.as_mut()?;
        Some(editor.readline(""))
    });
    match answer {
        Some(Ok(line)) => line,
        Some(Err(ReadlineError::Interrupted)) => exit_session(AppExit::Interrupted),
        Some(Err(ReadlineError::Eof)) => exit_session(AppExit::Eof),
        Some(Err(_)) => exit_session(AppExit::Eof),
        None => read_plain(),
    }
}
