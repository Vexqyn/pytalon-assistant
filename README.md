<div align="center">
  <img src="https://github.com/user-attachments/assets/33dbbdea-f22b-418d-9640-ee57a74e88d1" alt="Pytalon Transparent Logo" width="250" style="margin-bottom: -10px;"/>
</div>

>A functional, customizable assistant engine, built in pure Rust.
>The assistant is the core. Teaching is just one plugin.

---

<p align="center">
  <a href="https://github.com/Vexqyn/pytalon-assistant"><img src="https://img.shields.io/badge/Pytalon-2.3.01-brightgreen?style=for-the-badge" alt="Pytalon 2.3.01"></a>
  <img src="https://img.shields.io/badge/Rust-native%20Rust-orange?style=for-the-badge" alt="Native Rust">
  <img src="https://img.shields.io/badge/Runtime-single%20binary-success?style=for-the-badge" alt="Single native binary">
  <img src="https://img.shields.io/badge/Interface-console-lightgrey?style=for-the-badge" alt="Console interface">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-yellow?style=for-the-badge" alt="MIT License"></a>
</p>

<p align="center">
  <a href="#-quick-start">🚀 Quick start</a> ·
  <a href="#-what-is-pytalon">✨ What is Pytalon?</a> ·
  <a href="#-how-the-current-application-works">🧭 How it works</a> ·
  <a href="CONTRIBUTING.md">🤝 Contributing</a>
</p>

---

### 🚨 IMPORTANT UPDATES 🚨

# 🚀 A NEW ERA BEGINS: PYTALON IS GOING NATIVE RUST!

Today, I'm announcing a major decision regarding the future of **Pytalon**.

After careful consideration, I've finally decided to rewrite Pytalon entirely in **Rust — a powerful systems programming language.**

This isn't simply a code migration. It's a fundamental change in how Pytalon will be built.

### 🦀 Why Rust?

The decision to move to Rust represents a commitment to:

- ⚡ Native performance and efficiency.
- 🛡️ Memory safety and reliability.
- 🔧 Better control over system-level operations.
- 🧵 Modern concurrency and scalability.
- 📦 Native compilation and deployment.
- 🔌 Rust-native dependencies and libraries to power Pytalon's capabilities.
- 🔒 A more secure development foundation.
- 🐛 Better bug detection through Rust's compiler, type system, and testing ecosystem.

### What's next?

Pytalon is entering a new development chapter.

The goal is to build a stronger, more efficient, and more capable foundation using Rust.

We envision Pytalon as a **fully functional, non-AI personal assistant**, offering powerful capabilities comparable to modern AI assistants through native functionality, automation, and customizable plugins.

We also aim to introduce a flexible plugin architecture that allows users to customize and extend Pytalon according to their needs without depending on artificial intelligence.

This is a significant undertaking, and the journey won't happen overnight.

### 📦 The First Native Rust Build: Pytalon 2.3.01

**Pytalon 2.3.01 is the current development version of Pytalon**, developed entirely in native Rust, and it is what this repository now ships. It is a development-phase build, not a stable release.

The final Python implementation stays in the repository history as the reference the Rust port was verified against, byte for byte.

It introduces the foundation for the new Rust architecture and establishes the groundwork for the future capabilities we envision for Pytalon.

This build represents the first major milestone in our transition from Python to Rust.

**Pytalon 2.3.01 — Native Rust Development Phase.** 🦀

But every great project has a moment when its future changes direction.

**This is that moment for Pytalon.**

### The future is native. The future is Rust. 🦀

Stay tuned. More announcements are coming.

— Acubura  
Creator of Pytalon & Vexqyn GitHub Organization.

<img width="1920" height="1080" alt="Pytalon Development Massive Announcement" src="https://github.com/user-attachments/assets/41d01809-800c-4328-b29e-2600fecc179f" />

---

## ✨ What is Pytalon?

**Pytalon is not a tutor. Teaching part is just a Plugin**

Pytalon is a fully functional, customizable assistant engine built around a modular, plugin-based architecture. The core engine itself is a functional assistant, and Python teaching is simply the first plugin. It is an optional plugin, you can extend Pytalon into any field you want.

The entire system is written in Rust and compiles to a single native binary. It runs on its own custom, lightweight matching engine — the same scoring rules as the Python original, reimplemented without a fuzzy-matching library. Everything—from the core engine to the modular plugins—is plain Rust, making the whole system endlessly customizable.

https://github.com/user-attachments/assets/f440ca87-7be9-49e6-a446-b6215a954ce4

---

### 🔧 Where you can take it

Pytalon can be modified and adapted to any field you want:

- **Make it an LLM.** Do the LLM engineering, and it becomes an LLM model, in the same family as DeepSeek, Claude, ChatGPT, GLM, and others.
- **Put an AI model inside it.** Plug one in and Pytalon works with it.
- **Turn it into a Plugin House.** Pytalon uses all the plugins, MCP, tools, and connectors, and executes them too.
- **Make it a harness.** It becomes that as well.

In short: **the engine is the product, and the domain is yours to choose.** 🛠️

### 🧩 The idea in one glance

| Pytalon | In this project |
| --- | --- |
| **Core** | A customizable assistant engine |
| **Current plugin** | Python teaching, built on that engine |
| **Building blocks** | Conversation rules, configurable knowledge, behavior handling, and memory |
| **For engineers** | A native Rust foundation to shape into your own assistant project |

### ⚙️ Built with Rust, built to be customized

Pytalon is a native Rust program with a deliberately small set of crates: `rustpython` (the embedded Python runtime the practice plugin uses), `rustyline` (line editing, completion and history), `serde_json`, `chrono`, `regex`, `crc32fast` and `indexmap`. There is no interpreter to install and no package manager step.

The engine is made from explicit rules, curated patterns, and compile-time data tables. The text-similarity helper is a hand-ported equivalent of Python's `difflib.SequenceMatcher`, so matching and scoring behave exactly as they did in 2.3.01.

The implementation is local and console-based. Its modules and configuration are where you go to understand and reshape how the assistant behaves.

## 🌟 What Pytalon includes

| Feature | What it does |
| --- | --- |
| 🧠 **Rule-based conversation** | Detects configured intents such as greetings, requests, pauses, and clarifications |
| 🧰 **Custom response engine** | Uses curated language patterns, configurable rules, and native matching |
| 🗂️ **Configurable knowledge** | Keeps phrases, patterns, behavior settings, and application data in data modules under `src/static_database/` |
| 💾 **Local memory** | Saves selected profile and progress data on your computer |
| 🎛️ **Behavior adaptation** | Uses derived counters to adjust some openings and prompts |
| 🧪 **Interactive practice runner** | Runs submitted code in an embedded Python runtime, captures output, supplies canned input, and applies a line-step limit |
| 🧱 **Modular structure** | Separates the app flow, assistant body, configuration data, memory, and plugins |
| 📦 **No external runtime** | Ships as one native binary; the embedded Python runtime is compiled in |

## 🧩 Current plugin: Python teaching

The current app shows Pytalon in action through a conversational Python-learning experience. It greets you, responds to supported requests, guides the session, offers code practice, and gives you local progress summaries.

Teaching is **one plugin built with Pytalon**, not its whole identity. The lesson content lives in its own module, so you can explore it, swap it, or replace it entirely.

## 🚀 Quick start

### Requirements

- **Rust 1.85 or newer** — check with `cargo --version`
- A terminal or command prompt
- Nothing else. Python does not need to be installed: the runtime used by code practice is compiled into Pytalon.

### Download and run

```bash
git clone https://github.com/Vexqyn/pytalon-assistant.git
cd pytalon-assistant
cargo build --release
./target/release/pytalon
```

On Windows, run `target\release\pytalon.exe`.

The first build takes a while because the embedded Python runtime is compiled from source; later builds are incremental. That's it. No environment setup and no `pip install`. 🦀

## 💬 See it in action

Start a session and talk to Pytalon in plain language:

```text
Pytalon, version 2.3.01, category: Native Rust Development Phase.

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

### 📂 Project structure

```text
.
├── Cargo.toml                   # Package manifest and pinned dependencies
├── src/
│   ├── main.rs                  # Entry point and session loop
│   ├── console.rs               # Terminal input, prompts, colours, history
│   ├── sandbox.rs               # Practice runner: embedded Python and safety checks
│   ├── app/
│   │   ├── mod.rs               # Session wiring
│   │   ├── intro.rs             # Opening conversation and topic selection
│   │   ├── session.rs           # Session loop and plugin dispatch
│   │   ├── interactive.rs       # Interactive task flow and scoring
│   │   ├── topics.rs            # Topic menus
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
├── tests/parity/                # Recorded 2.3.01 sessions and the Rust replay test
└── Pytalon_Memory/              # Runtime data folder (store/ is gitignored)
```

## 🔐 Local data and privacy

Pytalon makes no network calls. Selected profile and progress data are stored as local JSON under `Pytalon_Memory/store/`, and Git ignores that folder.

The session context also has in-memory conversation-history methods. Session history and the saved profile/progress files are separate, so check the source and your local files to see what is held during a session and what is saved on your computer.

## 🛠️ Project status

Pytalon 2.3.01 is the current version line: the native Rust development build of the assistant engine, plugin host, memory store, and Python-teaching plugin. Its behaviour is checked against 45 recorded 2.3.01 sessions, replayed byte for byte by `cargo test`.

## 🤝 Contributing

Want to help shape Pytalon? Contributions, issue reports, and clear feedback are all welcome! 🌱

- Read the [Contribution Guide](CONTRIBUTING.md) before opening a pull request.
- Follow the [Code of Conduct](CODE_OF_CONDUCT.md).
- For security concerns, follow the [Security Policy](SECURITY.md).
- For larger changes, open an issue first so we can talk through the direction.

Pytalon keeps its dependency list deliberately small. If you propose a new crate, please explain why in your issue or pull request.

## 📜 License

Pytalon is released under the [MIT License](LICENSE). Please read the license file for its full terms and attribution requirements.

## ⭐ Support Pytalon

If Pytalon interests you, visit the [repository](https://github.com/Vexqyn/pytalon-assistant), explore the source, and share your feedback. Every thoughtful report helps the project grow. 💚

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
