# Pytalon → Native Rust: the full roadmap (Pytalon 2.3.1)

This is the plan that was approved before the port started. It is the working
document for the rewrite; each phase below has an exit check, and the checks are
what decide whether a phase is done.

## Identity (unchanged)

Pytalon is the assistant engine. Teaching is one plugin that runs on top of it.
The Rust version keeps that split exactly:

- **Core engine** — conversation, intents, behaviour adaptation, memory, menus.
- **Plugin host** — holds plugins and routes topics, lessons and practice to them.
- **`python_fundamentals` plugin** — the 13-topic Python curriculum, unchanged in
  purpose and content.
- **Sandbox** — runs learner code with RustPython.
- **Console** — one Rustyline editor behind every prompt.

The engine knows nothing about Python. A second plugin (any field) is one file
plus one line in the registry.

## What the port reproduces exactly

- 13 topics, 30 lesson functions, all sub-menus (strings / conditionals / lists),
  the "already learned, review it?" prompts, and the "teach everything" paths.
- Every user-visible string: prompts, separators, emoji, menus, pass/fail lines,
  recovery lines, memory reports.
- 19 static data sets (phrases, patterns, keywords, thresholds, practice specs,
  emoji tables) with identical contents.
- Memory: same folder `Pytalon_Memory/`, same JSON field names and order, same
  atomic writes, same reports; an existing `learner_profile.json` keeps working.
- Intent scoring order and tie-breaking (Python dict insertion order).
- Practice rules: block imports / `eval` / `open` / dunder attributes /
  `while True`, supply canned `input()`, capture stdout, probe
  `greet("Ali")` for the Functions task, 200,000-step runaway guard, four empty
  submissions before skipping.
- Ctrl-C / Ctrl-D produce today's "interrupted" farewell and memory save.

## Module map (old → new)

| Python | Rust |
| --- | --- |
| `learning.py` | `src/app/teaching.rs`, `src/main.rs` |
| `intro.py` | `src/app/intro.rs` |
| `utils.py` | `src/app/reply.rs`, `src/app/menu.rs`, `src/app/practice.rs`, `src/assistant/text.rs`, `src/assistant/matching.rs` |
| `validators.py` | `src/assistant/mod.rs` re-exports |
| `pytalon_body/response_validators.py` | `src/assistant/validators.rs` |
| `pytalon_body/intent_engine.py` | `src/assistant/intent.rs` |
| `pytalon_body/behavior_learner.py` | `src/assistant/behavior.rs` |
| `Pytalon_Memory/conversation_context.py` | `src/memory/context.rs` |
| `Pytalon_Memory/memory_store.py` | `src/memory/store.rs` |
| `Pytalon_Memory/pytalon memory.py` | `src/memory/journal.rs` |
| `static_database/*.py` | `src/static_database/*.rs` |
| `topics_basic.py`, `topics_intermediate.py` | `src/plugins/python_fundamentals/*` |

## Plugin system

```rust
pub trait Plugin {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn topics(&self) -> &'static [Topic];            // number, title, keywords
    fn teach(&self, topic: &str, ctx: &mut Session);
    fn practice(&self, topic: &str) -> Option<&'static PracticeSpec>;
}
```

`PluginHost` owns `Vec<Box<dyn Plugin>>`. The core builds the menu and routes
teaching and practice through the host. Adding a field = one new module plus one
line in `PluginHost::default()`. No dynamic loading, no trait objects leaked into
plugin code.

## Static Database Folder

One Rust module per old data file, holding the same strings, keywords,
thresholds and counts as compile-time constants. Generated mechanically from the
Python data by `tools/gen_static_data.py`, then proven equal with a data dump on
both sides. No runtime data file to lose or corrupt, and data stays separate from
logic exactly as it is now.

## Python execution

`rustpython` 0.6 with `default-features = false` and
`features = ["freeze-stdlib", "stdlib", "stdio"]`. The frozen standard library is
baked into the binary, which is what allows all `.py` files to be deleted
afterwards. Safety checks are reimplemented on RustPython's AST; `sys.stdout` is
swapped for a buffer; the canned `input` is injected as a native function; the
step guard uses `sys.settrace`, which RustPython really implements (line events).

## Terminal

One shared `rustyline` 19 editor: persistent history in `.pytalon_history`,
completion for topic names and commands, inline hints, full editing keys,
multi-line practice entry, Ctrl-C / Ctrl-D mapped to the existing farewell path.
Colour is on in a real terminal and off automatically when output is piped, so
the parity runs stay byte-exact.

## Dependencies

| Crate | Why |
| --- | --- |
| `rustpython` | native Python interpreter for practice code |
| `rustyline` | line editing, history, completion |
| `serde_json` (`preserve_order`) | memory JSON files with Python's key order |
| `chrono` | the same local timestamps |
| `regex` | the few patterns that are real regexes |
| `crc32fast` | same reply-variant picking as `zlib.crc32` |
| `indexmap` | keeps the exact ordering Python dicts give intent scoring |

## Phases

0. **Safety net.** Record baseline transcripts from the Python version for ~40
   scripted sessions. Nothing is deleted before these exist.
1. **Skeleton.** Cargo project in the project root; builds; intro prints the same.
2. **Static data.** Generated modules plus a dump command on both sides; JSON
   diff is empty.
3. **Text brain.** Hand-ported SequenceMatcher (same scores as Python), input
   normalisation, intent engine, behaviour learner. Thousands of phrases agree.
4. **Memory.** Profile, progress, defer, session end, snapshots, journal,
   reports. Same files, same words.
5. **App flow.** Intro chat, topic menu, teaching loop, farewell, interrupt.
6. **Plugin host + curriculum.** All 13 topics and 30 lessons, verbatim.
7. **Sandbox + practice.** Safety checks, canned input, output capture, function
   probe, step limit, every message.
8. **Rustyline polish.** History, completion, hints, multi-line, interrupts,
   colour rules.
9. **Parity run.** Replay every recorded session; fix every difference.
10. **Cleanup.** Delete `.py`, `__pycache__`, `build.log`, stale `target/`;
    update README / CONTRIBUTING and the Python-only CI scans; keep data,
    license and folder names.

## How "identical" is proven

- **Session replay**: same stdin, compare stdout byte-for-byte, normalising only
  CRLF, timestamps and terminal echo.
- **Unit comparison**: scoring and matching over generated phrase corpora on both
  sides (`rust-anything record` / `diff` / `gate` while the Python original
  still exists as the reference).
- **Data equality**: every static structure dumped to JSON on both sides.

## Risks (disclosed, not hidden)

1. RustPython is explicitly not production-ready; proven early in phase 7 before
   any bulk work depends on it.
2. If `freeze-stdlib` fails on this toolchain, the alternative needs a Python
   `Lib/` folder at runtime, which breaks the "no Python files" rule. In that
   case the work stops and the user is asked, rather than silently keeping
   Python around.
3. Windows newline translation and terminal echo differ from Python; normalised
   in tests, invisible to users.
4. Large binary and slow first build (RustPython + frozen stdlib).
5. Rustyline does not support mintty or PowerShell ISE; emoji depends on font.
6. Minor Unicode classification differences (`isalpha` / `isalnum`) may remain on
   rare characters.
7. Scope: ~5–6k lines of Rust, mostly text, delivered phase by phase.

## Boundaries

No changes to saved memory data, no git push, no folders outside the project, no
feature additions, no stubs, no README rewrite beyond what the port makes false.
