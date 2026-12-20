<div align="center">
  <img src="https://github.com/user-attachments/assets/33dbbdea-f22b-418d-9640-ee57a74e88d1" alt="Pytalon Transparent Logo" width="250" style="margin-bottom: -10px;"/>
</div>

> A functional, customizable assistant engine, built in pure Rust.
> The assistant is the core. Teaching is just one plugin.

---

<p align="center">
  <a href="https://github.com/Vexqyn/pytalon-assistant"><img src="https://img.shields.io/badge/Pytalon-2.3.01-brightgreen?style=for-the-badge" alt="Pytalon 2.3.01"></a>
  <img src="https://img.shields.io/badge/Rust-Pure%20Native%20Rust-orange?style=for-the-badge" alt="Pure Native Rust">
  <img src="https://img.shields.io/badge/Runtime-single%20binary-success?style=for-the-badge" alt="Single native binary">
  <img src="https://img.shields.io/badge/Interface-console-lightgrey?style=for-the-badge" alt="Console interface">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-blue?style=for-the-badge" alt="Apache License 2.0"></a>
</p>

---

> ## ⚠️ IMPORTANT ANNOUNCEMENT — PLEASE READ
>
> **Pytalon is now being rewritten and ported from Python to the Pure Native Rust System Programming Language.**
>
> - This repository ships **Pytalon 2.3.01** — the **development build** of the native Rust port. It is an active work in progress and **not** a final stable release. Expect rough edges and moving parts.
> - The complete, finished Python implementation is still available if you want the stable experience.
> - **Download the Python release — Pytalon 2.3, Major Flagship — here:**
>
>   👉 [**github.com/Vexqyn/pytalon-assistant/releases/tag/v2.3-Major-Flagship**](https://github.com/Vexqyn/pytalon-assistant/releases/tag/v2.3-Major-Flagship)

<img width="1920" height="1080" alt="Pytalon Native Rust Dev Phase 2 3 01" src="https://github.com/user-attachments/assets/ca5dc634-64e8-445c-bfac-ea51df307123" />

---

> ## 📢 LICENSE UPDATE — MIT → APACHE 2.0
>
> Pytalon Assistant has moved from the **MIT License** to the **Apache License, Version 2.0**.
>
> This change was made for two reasons:
>
> 1. **To protect Pytalon and its copyrights properly.** The Apache 2.0 license includes an explicit patent grant and clearer terms for redistribution, giving Pytalon stronger legal protection than MIT offered.
>
> 2. **To ensure proper credit.** The Apache 2.0 license requires modified files to carry prominent change notices and retains all attribution notices. This makes it harder for anyone to bury or hide the original creator and founder of Pytalon Assistant — **M. Qasim Farooqi (Acubura)**.
>
> The full license text is available in the [LICENSE](LICENSE) file.
>
>Behind the scenes, I am cooking up a massive plan. I am pushing Pytalon to reach the absolute level of AI—as a fully functional, customizable, non-AI assistant built like a plugin. 
>
>It’s a huge engineering challenge, and hopefully, we’ll see a development version drop in this month or next early month of 2027.
>
>The future is open. The future is Pytalon. 🦀✨

<img width="1920" height="1080" alt="Pytalon Assistant Apache 2 0 License" src="https://github.com/user-attachments/assets/8e459dbd-2e3a-47eb-a10b-e2907b0feec3" />

---

# Pytalon, Pytalon, Pytalon… 🫠

**Ahhh! You’re back again?** 🤗

There’s a lot happening behind the scenes, and I’m taking my time with it—building **slowly, patiently, and with my whole heart** 🛠️💛

> I want to make Pytalon something meaningful, not just rush it out the door.

I hope **2027** is the year Pytalon truly finds its identity and shows you what it’s becoming ✨

**See you soon!** 🦀

---

---

## 📚 Table of contents

- [✨ What is Pytalon?](#-what-is-pytalon)
- [🧩 The idea in one glance](#-the-idea-in-one-glance)
- [🔧 Where you can take it](#-where-you-can-take-it)
- [🌟 Features](#-features)
- [📦 Dependencies](#-dependencies)
- [🐍 Current plugin: Python teaching](#-current-plugin-python-teaching)
- [🚀 Quick start](#-quick-start)
- [💬 See it in action](#-see-it-in-action)
- [🧭 How the current application works](#-how-the-current-application-works)
- [🏗️ Architecture](#️-architecture)
- [📂 Project structure](#-project-structure)
- [🧩 Build your own plugin](#-build-your-own-plugin)
- [⚙️ Configuration and data](#️-configuration-and-data)
- [🔐 Local data and privacy](#-local-data-and-privacy)
- [🛠️ Project status](#️-project-status)
- [🤝 Contributing](#-contributing)
- [📜 License](#-license)
- [⭐ Support Pytalon](#-support-pytalon)
- [🎉 Pytalon Assistant Success Announcement](#-pytalon-assistant-success-announcement)

---

## ✨ What is Pytalon?

**Pytalon is not a tutor. Teaching part is just a Plugin.**

Pytalon is a fully functional, customizable assistant engine built around a modular, plugin-based architecture. The core engine itself is a functional assistant, and Python teaching is simply the first plugin. It is an optional plugin, you can extend Pytalon into any field you want.

The entire system is being written in **Pure Native Rust** and compiles to a single native binary. It runs on its own custom, lightweight matching engine — the same scoring rules as the Python original, reimplemented without a similarity-matching library. Everything — from the core engine to the modular plugins — is plain Rust, making the whole system endlessly customizable.

The engine reacts to what you type using explicit rules, curated language patterns, and compile-time data tables. There is no model, no cloud call, and no black box: every response traces back to a rule you can read and change.

### 🔑 Why people use it

- 🧠 **Understands natural requests** through a scored intent engine — greetings, questions, topic requests, pauses, clarifications, and more.
- 🐍 **Teaches Python** as the first plugin, with 13 fundamentals and hands-on practice.
- 💻 **Improves the console** with real line editing, history, and tab-completion.
- 💾 **Remembers you** with a local profile, progress, and session journal.
- 🔌 **Extends anywhere** — swap the teaching plugin, or write your own field entirely.

---

## 🧩 The idea in one glance

| Pytalon | In this project |
| --- | --- |
| **Core** | A customizable assistant engine |
| **Current plugin** | Python teaching, built on that engine |
| **Building blocks** | Conversation rules, configurable knowledge, behavior handling, and memory |
| **For engineers** | A native Rust foundation to shape into your own assistant project |

---

## 🔧 Where you can take it

Pytalon can be modified and adapted to any field you want:

- **Make it an LLM.** Do the LLM engineering, and it becomes an LLM model, in the same family as DeepSeek, Claude, ChatGPT, GLM, and others.
- **Put an AI model inside it.** Plug one in and Pytalon works with it.
- **Turn it into a Plugin House.** Pytalon uses all the plugins, MCP, tools, and connectors, and executes them too.
- **Make it a harness.** It becomes that as well.

In short: **the engine is the product, and the domain is yours to choose.** 🛠️

---

## 🌟 Features

Pytalon 2.3.01 comes with a deliberately focused feature set — an assistant engine, a clean console, an embedded Python runtime for practice, and a plugin host.

| Feature | What it does |
| --- | --- |
| 🖥️ **Better console experience (RustyLine)** | A real interactive line editor instead of a bare prompt: arrow-key history, cursor movement, hints, and tab-completion |
| 🐍 **In-app Python code execution (RustPython)** | Runs practice code on an embedded Python interpreter written in pure Rust — no system Python required |
| 🧠 **Rule-based conversation** | Detects configured intents such as greetings, requests, pauses, and clarifications |
| 🧰 **Custom response engine** | Uses curated language patterns, configurable rules, and native matching |
| 🔎 **Typo tolerance** | A lightweight lexical-similarity pass lets intent detection still match when a word is mistyped |
| 💬 **Compositional small talk** | Assembles small-talk replies from parts — a status, an occasional personal touch, and a question back — instead of picking one canned line, so replies stay varied across turns |
| 🗂️ **Configurable knowledge** | Keeps phrases, patterns, behavior settings, and application data in data modules under `src/static_database/` |
| 💾 **Local memory** | Saves selected profile and progress data on your computer |
| 🎛️ **Behavior adaptation** | Uses derived counters to adjust some openings and prompts |
| 🧪 **Interactive practice runner** | Runs submitted code in the embedded Python runtime, captures output, supplies canned input, and applies a line-step limit |
| 🧱 **Modular structure** | Separates the app flow, assistant body, configuration data, memory, and plugins |
| 📦 **No external runtime** | Ships as one native binary; the embedded Python runtime is compiled in |

### ⌨️ The console experience — powered by RustyLine

Pytalon uses **RustyLine**, a pure-Rust readline replacement, for everything you type at the prompt. That means:

- **Command history** you can scroll with the arrow keys, persisted to a history file between sessions.
- **Line editing** with cursor movement, home/end, and word jumps — just like a shell.
- **Inline hints** that preview a matching command as you type.
- **Tab-completion** for prompts and options.
- A consistent experience on Windows, macOS, and Linux from the same codebase, with a plain-stdin fallback when output is piped or scripted.

The Python original relied on a plain `input()` prompt; the Rust build replaces it with a proper line editor, which is why the console feels noticeably better to use.

### 🐍 Python code execution — powered by RustPython

The teaching plugin lets you write and run Python right inside Pytalon. That execution is handled by **RustPython**, a complete Python interpreter implemented in Rust:

- It is **compiled into the Pytalon binary**, so no system Python install is needed.
- Submitted code is **parsed and executed natively** by the embedded interpreter.
- Output is captured, canned input can be supplied, and a **line-step limit** guards against runaway loops.
- Standard library support is frozen into the build, so the runtime is self-contained.
- The interpreter is pinned to a specific release so parsing and behavior stay stable across builds.

### 💬 Small talk that stays fresh

"how are you", "what's up", or "what are you up to" don't return the same line every time. Pytalon first works out *what kind* of small talk you sent, then **assembles a reply from parts**:

- a **status** chosen for that kind of question,
- an **occasional personal touch** that only appears on some turns, and
- a **question back** that keeps the conversation going.

The choice is keyed to an incrementing turn counter with a short repeat-avoidance window, so the same phrase never yields the same reply twice in a row. The result is a conversation that varies and feels composed rather than memorized.

### 🔎 Typo tolerance

Intent detection reads through small misspellings. A lightweight lexical-similarity pass compares what you typed against the known phrases, so `helllo`, `funktions`, or `varible` still land on the right intent instead of falling through to a generic reply.

---

## 📦 Dependencies

Pytalon keeps its dependency list deliberately small — a few well-chosen crates do the heavy lifting near the top of the stack, and everything else is the engine itself.

| Crate | Version | Role |
| --- | --- | --- |
| **`rustpython`** | `0.6` | The embedded, pure-Rust Python runtime that powers in-app code execution |
| **`rustyline`** | `19` | Readline-style console: history, hints, line editing, and tab-completion |
| **`serde_json`** | `1` | Reading and writing the local JSON memory and profile files |
| **`chrono`** | `0.4` | Timestamps for sessions and progress records |
| **`regex`** | `1` | Pattern matching inside the rule-based intent engine |
| **`crc32fast`** | `1` | Fast checksums for memory/journal integrity |
| **`indexmap`** | `2` | Order-preserving intent scoring, so rule order stays deterministic |
| **`scirs2-text`** | `0.6.5` | Pure-native-Rust lexical similarity — adds typo tolerance to intent detection, with no ML runtime or FFI |

> The RustPython AST crates and `malachite-bigint` are version-pinned in `Cargo.toml` to keep the embedded interpreter and its integer backend compatible. The release profile is tuned for size (`opt-level = 2`, `strip = true`).

---

## 🐍 Current plugin: Python teaching

The current app shows Pytalon in action through a conversational Python-learning experience. It greets you, responds to supported requests, guides the session, offers code practice, and gives you local progress summaries.

The 13 fundamentals it covers:

| # | Topic | # | Topic |
| --- | --- | --- | --- |
| 1 | Hello World | 8 | Input function |
| 2 | Functions | 9 | Comments in Python |
| 3 | Variables | 10 | Strings in Python |
| 4 | Relational operators | 11 | Data types in Python |
| 5 | Assignment operators | 12 | Conditional statements |
| 6 | Logical operators | 13 | Lists in Python |
| 7 | Type conversion | | |

Teaching is **one plugin built with Pytalon**, not its whole identity. The lesson content lives in its own module, so you can explore it, swap it, or replace it entirely.

---

## 🚀 Quick start

Getting Pytalon running is a clone, a build, and a run. No environment setup, no `pip install`, no virtualenv.

### ✅ Requirements

- **Git** — to clone the repository
- **Rust 1.100.1 or newer** (includes `cargo`) — check with `cargo --version`
- A terminal or command prompt (Windows PowerShell, macOS Terminal, or a Linux shell)
- Nothing else. **Python does not need to be installed** — the runtime used by code practice is compiled into Pytalon.

If you don't have Rust yet, install it with [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, download and run `rustup-init.exe` from [rustup.rs](https://rustup.rs/) instead.

### 📥 1. Clone Pytalon

```bash
git clone https://github.com/Vexqyn/pytalon-assistant.git
cd pytalon-assistant
```

### 🔨 2. Build and run

```bash
# Development build (faster to compile, ideal while exploring)
cargo build
./target/debug/pytalon

# Optimised release build (recommended for real use)
cargo build --release
./target/release/pytalon
```

On Windows, run `target\debug\pytalon.exe` or `target\release\pytalon.exe`.

> The **first** build takes a while because the embedded Python runtime is compiled from source. Later builds are incremental and fast.

### 📦 3. Install it on your PATH (optional)

To call `pytalon` from anywhere, install the release binary into Cargo's binary directory:

```bash
cargo install --path . --release
```

Then just run:

```bash
pytalon
```

### 🖥️ Platform notes

| Platform | Run command |
| --- | --- |
| **Windows** | `target\release\pytalon.exe` |
| **macOS / Linux** | `./target/release/pytalon` |

### 🔄 Update to the latest code

```bash
git pull
cargo build --release
```

That's it. 🦀

---

## 💬 See it in action

Start a session and talk to Pytalon in plain language:

```text
Pytalon, version 2.3.01

You: hi
Pytalon: Hey! Great to see you! Ready to learn some Python? Let's dive in!

You: (Type any response & Pytalon will talk to you)
```

The exact replies depend on the session path and your locally saved profile.

### 🗣️ Things to try

| Say or enter | What happens |
| --- | --- |
| `teach me variables` | Asks for a supported topic directly |
| `show topics` | Opens the topic menu |
| `not now` | Pauses at the current prompt |
| `what did you say?` | Recalls Pytalon's last response from this session |
| `what do you remember?` | Shows your locally saved profile and progress summary |
| `exit` | Ends the session |

---

## 🧭 How the current application works

```text
┌───────────────────────────────────────────────────────────────┐
│                    PYTALON SESSION FLOW                       │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  START                                                        │
│    │                                                          │
│    ├── Load local profile and progress                        │
│    ├── Open a conversation                                    │
│    ├── Detect a request using configured rules                │
│    ├── Route into the current teaching plugin                 │
│    ├── Offer an explanation, examples, or code practice       │
│    ├── Save selected progress locally                         │
│    └── Close with a session summary                           │
│                                                               │
│  Assistant engine → configurable behavior → plugin            │
└───────────────────────────────────────────────────────────────┘
```

---

## 🏗️ Architecture

Pytalon keeps its parts separate so each one can be understood and customized on its own.

| Part | Role |
| --- | --- |
| 🖥️ **Application** | Starts the session and coordinates the current experience |
| 🧠 **Assistant body** | Validates responses, detects intents, and derives behavior signals |
| ⚙️ **Configuration** | Exposes phrases, patterns, response data, and behavior thresholds |
| 💾 **Memory** | Tracks session context and saves selected profile and progress data |
| 🧩 **Plugin host** | Registers plugins and routes teaching and practice through them |
| 📚 **Plugin content** | Provides the current Python teaching experience |

---

## 📂 Project structure

```text
.
├── Cargo.toml                   # Package manifest and pinned dependencies
├── src/
│   ├── main.rs                  # Entry point, session loop, clean shutdown
│   ├── console.rs               # Terminal I/O: prompts, colours, history (RustyLine)
│   ├── sandbox.rs               # Practice runner: embedded Python (RustPython) and safety checks
│   ├── app/
│   │   ├── mod.rs               # Session wiring
│   │   ├── intro.rs             # Opening conversation and topic selection
│   │   ├── session.rs           # Session loop and plugin dispatch
│   │   ├── interactive.rs       # Interactive task flow and scoring
│   │   ├── catalog.rs           # Catalog menu of teachable fields
│   │   └── reply.rs             # Reply formatting helpers
│   ├── assistant/
│   │   ├── validators.rs        # Response and prompt validation
│   │   ├── intent.rs            # Rule-based intent detection
│   │   ├── behavior.rs          # Derived behavior signals and adaptation
│   │   ├── matching.rs          # SequenceMatcher-equivalent text similarity
│   │   └── text.rs              # Normalisation helpers
│   ├── memory/
│   │   ├── context.rs           # In-session context
│   │   ├── store.rs             # Local profile and progress storage
│   │   └── journal.rs           # Session journal
│   ├── static_database/         # Phrases, patterns, thresholds, and topic data
│   └── plugins/
│       ├── mod.rs               # Plugin trait and registry
│       └── python_fundamentals/ # The Python teaching plugin, 13 topics
└── Pytalon_Memory/              # Runtime data folder (store/ is gitignored)
```

---

## 🧩 Build your own plugin

The engine never mentions Python. A plugin brings a field, and adding one is two steps: implement the `Plugin` trait, then register it in the host.

```rust
use crate::plugins::{Plugin, Topic};
use crate::static_database::task_specs::PracticeSpec;

pub struct MyField;

impl Plugin for MyField {
    fn topics(&self) -> &'static [Topic] {
        &[Topic { name: "Getting Started" }]
    }

    fn teach(&self, topic: &str) {
        // Own the whole lesson flow for this topic.
    }

    fn practice(&self, topic: &str) -> Option<&'static PracticeSpec> {
        // Return the practice task for this topic, or None.
        None
    }
}
```

Then add it to the registry:

```rust
impl PluginHost {
    pub fn new() -> Self {
        PluginHost {
            plugins: vec![
                Box::new(python_fundamentals::PythonFundamentals),
                Box::new(my_field::MyField), // your new field
            ],
        }
    }
}
```

The host routes each topic to the plugin that declares it, using `topics()` → `teach()` / `practice()`.

---

## ⚙️ Configuration and data

Almost everything Pytalon "knows" lives as plain data under `src/static_database/`, separate from the logic:

| Module area | What it holds |
| --- | --- |
| Phrase and pattern tables | Greetings, help, topic requests, memory, and recovery phrasing |
| Intent settings | Confidence thresholds and priority ordering for the intent engine |
| Behavior settings | Counters and thresholds that shape adaptive prompts |
| Topic catalog | The teachable topics and their matching keywords |
| Task specs | Practice tasks, their steps, and canned inputs |

Change a phrase or threshold there and rebuild — no logic edits required.

---

## 🔐 Local data and privacy

Pytalon makes **no network calls**. Selected profile and progress data are stored as local JSON under `Pytalon_Memory/store/`, and Git ignores that folder.

The session context also keeps in-memory conversation history for the current run. Session history and the saved profile/progress files are separate, so check the source and your local files to see exactly what is held during a session and what is written to disk. To see what is saved at any time, just ask Pytalon: **"what do you remember?"**

---

## 🛠️ Project status

Pytalon 2.3.01 is the current version line: the **native Rust rewrite** of the assistant engine, plugin host, memory store, and Python-teaching plugin. It is a development build of the Python-to-Rust port — the code is being ported and verified against the Python 2.3.01 reference.

- ✅ Builds with `cargo build --release`
- ✅ Checked with `cargo check` (warnings treated as failures in CI)
- 🚧 The onboarding/plugin surface is still evolving

---

## 🤝 Contributing

Want to help shape Pytalon? Contributions, issue reports, and clear feedback are all welcome! 🌱

- Read the [Contribution Guide](CONTRIBUTING.md) before opening a pull request.
- Follow the [Code of Conduct](CODE_OF_CONDUCT.md).
- For security concerns, follow the [Security Policy](SECURITY.md).
- For larger changes, open an issue first so we can talk through the direction.

Pytalon keeps its dependency list deliberately small. If you propose a new crate, please explain why in your issue or pull request.

---

## 📜 License

Pytalon is released under the [Apache License 2.0](LICENSE). Please read the license file for its full terms.

---

## ⭐ Support Pytalon

If Pytalon interests you, visit the [repository](https://github.com/Vexqyn/pytalon-assistant), explore the source, and share your feedback. Every thoughtful report helps the project grow. 💚

---

## 🎉 Pytalon Assistant Success Announcement

The original announcement celebrated Pytalon's community activity and shared these reported clone figures:

- 📈 **07/31–08/13:** 157 clones / 37 unique
- 📈 **08/13–08/26:** 477 clones / 60 unique
- 📈 **09/10–09/23:** 628 clones / 126 unique
- 📈 **09/15–09/28:** 661 clones / 129 unique

Pytalon 2.3.01 reached a reported peak of **543 clones in one day**, with reported totals of **1,923 clones** and **352 unique clones**.

Thank you to everyone who cloned, ran, and explored Pytalon. This is just the beginning! 😄

<p align="center">
  <img src="https://github.com/user-attachments/assets/97ae3cae-36b9-4dad-bf12-735f0e22a28d" alt="Pytalon Assistant success announcement and community clone statistics" width="100%">
</p>
